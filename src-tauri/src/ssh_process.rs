use crate::credentials;
use crate::models::{AuthMethod, ConnectionState, SSHTunnelConfig};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StateUpdate {
    pub id: Uuid,
    pub state: ConnectionState,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogUpdate {
    pub id: Uuid,
    pub chunk: String,
}

struct Inner {
    states: HashMap<Uuid, ConnectionState>,
    logs: HashMap<Uuid, String>,
    manual_disconnects: HashSet<Uuid>,
    configs: HashMap<Uuid, SSHTunnelConfig>,
    pids: HashMap<Uuid, u32>,
    adopted: HashSet<Uuid>,
}

pub struct SSHProcessManager {
    inner: Mutex<Inner>,
    app: AppHandle,
}

impl SSHProcessManager {
    pub fn new(app: AppHandle) -> Self {
        Self {
            inner: Mutex::new(Inner {
                states: HashMap::new(),
                logs: HashMap::new(),
                manual_disconnects: HashSet::new(),
                configs: HashMap::new(),
                pids: HashMap::new(),
                adopted: HashSet::new(),
            }),
            app,
        }
    }

    /// Detect already-running ssh processes that match saved configs and take
    /// ownership of them so the UI reflects reality instead of treating their
    /// bound ports as external conflicts.
    pub fn adopt_existing(self: &Arc<Self>, configs: &[SSHTunnelConfig]) {
        for config in configs {
            let match_needle = format!("{}@{}", config.username, config.host);
            if match_needle == "@" {
                continue;
            }
            for entry in &config.tunnels {
                if entry.local_port == 0 {
                    continue;
                }
                let Some(owner) = crate::port_owner::find_owner_raw(entry.local_port) else {
                    continue;
                };
                if !owner.name.to_lowercase().contains("ssh") {
                    continue;
                }
                let cmdline = crate::port_owner::process_cmdline(owner.pid).unwrap_or_default();
                if !cmdline.contains(&match_needle) {
                    continue;
                }
                {
                    let mut inner = self.inner.lock().unwrap();
                    inner.configs.insert(config.id, config.clone());
                    inner.pids.insert(config.id, owner.pid);
                    inner.adopted.insert(config.id);
                }
                self.set_state(config.id, ConnectionState::Connected);
                break;
            }
        }
        self.clone().start_health_check();
    }

    fn start_health_check(self: Arc<Self>) {
        tauri::async_runtime::spawn(async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                let adopted: Vec<(Uuid, u32)> = {
                    let inner = self.inner.lock().unwrap();
                    inner
                        .adopted
                        .iter()
                        .filter_map(|id| inner.pids.get(id).copied().map(|p| (*id, p)))
                        .collect()
                };
                for (id, pid) in adopted {
                    if !is_pid_alive(pid) {
                        {
                            let mut inner = self.inner.lock().unwrap();
                            inner.pids.remove(&id);
                            inner.adopted.remove(&id);
                        }
                        self.set_state(id, ConnectionState::Disconnected);
                        self.schedule_reconnect(id);
                    }
                }
            }
        });
    }

    pub async fn reconnect_all(self: Arc<Self>, configs: Vec<SSHTunnelConfig>) {
        let active: Vec<SSHTunnelConfig> = configs
            .into_iter()
            .filter(|c| self.state(c.id).is_active())
            .collect();
        self.clone().disconnect_all().await;
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        for config in active {
            let _ = self.clone().connect(config).await;
        }
    }

    pub fn state(&self, id: Uuid) -> ConnectionState {
        self.inner
            .lock()
            .unwrap()
            .states
            .get(&id)
            .cloned()
            .unwrap_or(ConnectionState::Disconnected)
    }

    pub fn all_states(&self) -> HashMap<Uuid, ConnectionState> {
        self.inner.lock().unwrap().states.clone()
    }

    pub fn log(&self, id: Uuid) -> String {
        self.inner.lock().unwrap().logs.get(&id).cloned().unwrap_or_default()
    }

    fn set_state(&self, id: Uuid, state: ConnectionState) {
        self.inner.lock().unwrap().states.insert(id, state.clone());
        let _ = self.app.emit("state-changed", StateUpdate { id, state });
        crate::tray::update(&self.app);
    }

    fn append_log(&self, id: Uuid, chunk: String) {
        {
            let mut inner = self.inner.lock().unwrap();
            inner.logs.entry(id).or_default().push_str(&chunk);
        }
        let _ = self.app.emit("log-appended", LogUpdate { id, chunk });
    }

    pub fn check_port_conflicts(&self, config: &SSHTunnelConfig) -> Vec<u16> {
        config
            .tunnels
            .iter()
            .filter_map(|e| {
                if e.local_port == 0 {
                    return None;
                }
                if is_port_in_use(e.local_port) {
                    Some(e.local_port)
                } else {
                    None
                }
            })
            .collect()
    }

    pub async fn connect(self: Arc<Self>, config: SSHTunnelConfig) -> Result<(), String> {
        let id = config.id;
        if self.state(id).is_active() {
            return Ok(());
        }

        {
            let mut inner = self.inner.lock().unwrap();
            inner.configs.insert(id, config.clone());
            inner.manual_disconnects.remove(&id);
            inner.logs.insert(id, String::new());
        }
        self.set_state(id, ConnectionState::Connecting);

        let args = build_arguments(&config);
        let ssh_path = ssh_binary();

        let mut cmd = Command::new(&ssh_path);
        cmd.args(&args);
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());
        cmd.stdin(Stdio::null());
        cmd.kill_on_drop(true);

        #[cfg(unix)]
        if config.auth_method == AuthMethod::Password {
            if let Some(password) = credentials::get_password(id) {
                if let Ok(path) = create_askpass(&password, id) {
                    cmd.env("SSH_ASKPASS", &path);
                    cmd.env("SSH_ASKPASS_REQUIRE", "force");
                    cmd.env("DISPLAY", ":0");
                }
            }
        }

        let mut child = cmd.spawn().map_err(|e| {
            self.set_state(id, ConnectionState::Error(e.to_string()));
            e.to_string()
        })?;

        let pid = child.id().ok_or("failed to get pid")?;
        self.inner.lock().unwrap().pids.insert(id, pid);

        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        if let Some(stdout) = stdout {
            let me = self.clone();
            tokio::spawn(async move {
                let mut reader = BufReader::new(stdout).lines();
                while let Ok(Some(line)) = reader.next_line().await {
                    me.append_log(id, format!("{}\n", line));
                }
            });
        }
        if let Some(stderr) = stderr {
            let me = self.clone();
            tokio::spawn(async move {
                let mut reader = BufReader::new(stderr).lines();
                while let Ok(Some(line)) = reader.next_line().await {
                    me.append_log(id, format!("{}\n", line));
                }
            });
        }

        // 3-second connection detection
        {
            let me = self.clone();
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                if me.inner.lock().unwrap().pids.contains_key(&id)
                    && matches!(me.state(id), ConnectionState::Connecting)
                {
                    me.set_state(id, ConnectionState::Connected);
                }
            });
        }

        // Wait for process to exit. Child is owned by this task — disconnect sends
        // signals by PID instead of taking the Child, so the wait never blocks.
        {
            let me = self.clone();
            tokio::spawn(async move {
                let status = child.wait().await;
                let _ = cleanup_askpass(id);
                me.inner.lock().unwrap().pids.remove(&id);

                let manual = me.inner.lock().unwrap().manual_disconnects.contains(&id);
                match status {
                    Ok(s) if s.success() => me.set_state(id, ConnectionState::Disconnected),
                    Ok(s) => {
                        if matches!(me.state(id), ConnectionState::Connecting) {
                            me.set_state(
                                id,
                                ConnectionState::Error(format!(
                                    "Connection failed (exit {})",
                                    s.code().unwrap_or(-1)
                                )),
                            );
                        } else {
                            me.set_state(id, ConnectionState::Disconnected);
                            if !manual {
                                me.schedule_reconnect(id);
                            }
                        }
                    }
                    Err(e) => me.set_state(id, ConnectionState::Error(e.to_string())),
                }
                me.inner.lock().unwrap().manual_disconnects.remove(&id);
            });
        }

        Ok(())
    }

    fn schedule_reconnect(self: &Arc<Self>, id: Uuid) {
        let config = self.inner.lock().unwrap().configs.get(&id).cloned();
        if let Some(config) = config {
            if !config.auto_reconnect {
                return;
            }
            let me = self.clone();
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(3)).await;
                let _ = me.connect(config).await;
            });
        }
    }

    pub async fn disconnect(self: Arc<Self>, id: Uuid) {
        let pid = {
            let mut inner = self.inner.lock().unwrap();
            inner.manual_disconnects.insert(id);
            inner.pids.get(&id).copied()
        };
        match pid {
            Some(pid) => {
                kill_pid(pid);
                // Adopted processes don't have a wait-task to transition state;
                // do it synchronously here.
                let was_adopted = {
                    let mut inner = self.inner.lock().unwrap();
                    let adopted = inner.adopted.remove(&id);
                    if adopted {
                        inner.pids.remove(&id);
                    }
                    adopted
                };
                if was_adopted {
                    self.set_state(id, ConnectionState::Disconnected);
                }
            }
            None => {
                self.set_state(id, ConnectionState::Disconnected);
            }
        }
    }

    pub async fn disconnect_all(self: Arc<Self>) {
        let ids: Vec<Uuid> = self.inner.lock().unwrap().pids.keys().copied().collect();
        for id in ids {
            self.clone().disconnect(id).await;
        }
    }
}

fn build_arguments(config: &SSHTunnelConfig) -> Vec<String> {
    let mut args: Vec<String> = vec![
        "-N".into(),
        "-v".into(),
        "-o".into(), "ExitOnForwardFailure=yes".into(),
        "-o".into(), "ServerAliveInterval=30".into(),
        "-o".into(), "ServerAliveCountMax=3".into(),
        "-o".into(), "StrictHostKeyChecking=accept-new".into(),
        "-p".into(), config.port.to_string(),
    ];
    match config.auth_method {
        AuthMethod::IdentityFile => {
            if !config.identity_file.is_empty() {
                args.push("-i".into());
                args.push(config.identity_file.clone());
            }
            args.push("-o".into());
            args.push("PasswordAuthentication=no".into());
        }
        AuthMethod::Password => {
            args.push("-o".into());
            args.push("PreferredAuthentications=password,keyboard-interactive".into());
        }
    }
    for entry in &config.tunnels {
        args.push(entry.kind.flag().to_string());
        args.push(entry.ssh_argument());
    }
    if !config.additional_args.is_empty() {
        for part in config.additional_args.split_whitespace() {
            args.push(part.to_string());
        }
    }
    args.push(format!("{}@{}", config.username, config.host));
    args
}

fn ssh_binary() -> &'static str {
    #[cfg(target_os = "windows")]
    { "ssh.exe" }
    #[cfg(not(target_os = "windows"))]
    { "/usr/bin/ssh" }
}

#[cfg(unix)]
fn kill_pid(pid: u32) {
    unsafe {
        libc::kill(pid as libc::pid_t, libc::SIGTERM);
    }
}

#[cfg(windows)]
fn kill_pid(pid: u32) {
    use std::process::Command as StdCommand;
    let _ = StdCommand::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .output();
}

#[cfg(unix)]
fn is_pid_alive(pid: u32) -> bool {
    unsafe { libc::kill(pid as libc::pid_t, 0) == 0 }
}

#[cfg(windows)]
fn is_pid_alive(pid: u32) -> bool {
    use std::process::Command as StdCommand;
    let output = StdCommand::new("tasklist")
        .args(["/FI", &format!("PID eq {}", pid), "/NH"])
        .output();
    match output {
        Ok(o) => String::from_utf8_lossy(&o.stdout).contains(&pid.to_string()),
        Err(_) => true,
    }
}

#[cfg(unix)]
fn create_askpass(password: &str, id: Uuid) -> std::io::Result<String> {
    use std::io::Write;
    use std::os::unix::fs::PermissionsExt;
    let path = std::env::temp_dir().join(format!("sshtunnel-askpass-{}.sh", id));
    let escaped = password.replace('\'', "'\\''");
    let script = format!("#!/bin/sh\necho '{}'\n", escaped);
    let mut f = std::fs::File::create(&path)?;
    f.write_all(script.as_bytes())?;
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700))?;
    Ok(path.to_string_lossy().into_owned())
}

fn cleanup_askpass(id: Uuid) -> std::io::Result<()> {
    let path = std::env::temp_dir().join(format!("sshtunnel-askpass-{}.sh", id));
    if path.exists() {
        std::fs::remove_file(path)?;
    }
    Ok(())
}

fn is_port_in_use(port: u16) -> bool {
    // Use connect() probe instead of bind(). bind() reports TIME_WAIT ports as
    // "in use" even after we have disconnected, producing false positives right
    // after a tunnel has been torn down. connect() only succeeds against an
    // active listener, which is what we actually want to flag.
    use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
    TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(150)).is_ok()
}
