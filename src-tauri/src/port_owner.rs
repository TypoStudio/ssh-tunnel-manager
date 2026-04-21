use serde::Serialize;
use std::process::Command;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PortOwner {
    pub port: u16,
    pub pid: u32,
    pub name: String,
}

#[cfg(unix)]
pub fn kill_pid(pid: u32) -> std::io::Result<()> {
    let rc = unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
    if rc == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

#[cfg(windows)]
pub fn kill_pid(pid: u32) -> std::io::Result<()> {
    let status = Command::new("taskkill")
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(std::io::Error::other(format!("taskkill exited {}", status)))
    }
}

pub fn find_owner_raw(port: u16) -> Option<PortOwner> {
    find_owner(port)
}

#[cfg(unix)]
pub fn process_cmdline(pid: u32) -> Option<String> {
    let output = Command::new("ps")
        .args(["-o", "command=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[cfg(windows)]
pub fn process_cmdline(pid: u32) -> Option<String> {
    let output = Command::new("wmic")
        .args([
            "process",
            "where",
            &format!("ProcessId={}", pid),
            "get",
            "CommandLine",
            "/FORMAT:LIST",
        ])
        .output()
        .ok()?;
    let s = String::from_utf8_lossy(&output.stdout);
    for line in s.lines() {
        if let Some(rest) = line.trim().strip_prefix("CommandLine=") {
            return Some(rest.trim().to_string());
        }
    }
    None
}

pub fn find_owners(ports: &[u16]) -> Vec<PortOwner> {
    let mut out = Vec::new();
    for &port in ports {
        if port == 0 {
            continue;
        }
        if let Some(owner) = find_owner(port) {
            out.push(owner);
        }
    }
    out
}

#[cfg(unix)]
fn find_owner(port: u16) -> Option<PortOwner> {
    // `lsof -nP -iTCP:<port> -sTCP:LISTEN -Fpc` emits records like:
    //   p12345
    //   cprocname
    let output = Command::new("lsof")
        .arg("-nP")
        .arg(format!("-iTCP:{}", port))
        .arg("-sTCP:LISTEN")
        .arg("-Fpc")
        .output()
        .ok()?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut pid: Option<u32> = None;
    let mut name: Option<String> = None;
    for line in stdout.lines() {
        if let Some(rest) = line.strip_prefix('p') {
            pid = rest.trim().parse().ok();
        } else if let Some(rest) = line.strip_prefix('c') {
            name = Some(rest.trim().to_string());
        }
        if pid.is_some() && name.is_some() {
            break;
        }
    }
    Some(PortOwner {
        port,
        pid: pid?,
        name: name.unwrap_or_else(|| "?".into()),
    })
}

#[cfg(windows)]
fn find_owner(port: u16) -> Option<PortOwner> {
    // netstat -ano -p TCP → "  TCP    0.0.0.0:PORT    0.0.0.0:0   LISTENING   PID"
    let output = Command::new("netstat").args(["-ano", "-p", "TCP"]).output().ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let needle = format!(":{}", port);
    let mut pid: Option<u32> = None;
    for line in stdout.lines() {
        let line = line.trim();
        if !line.starts_with("TCP") || !line.contains("LISTENING") {
            continue;
        }
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 5 {
            continue;
        }
        if !cols[1].ends_with(&needle) {
            continue;
        }
        pid = cols[4].parse().ok();
        break;
    }
    let pid = pid?;
    let name = tasklist_name(pid).unwrap_or_else(|| "?".into());
    Some(PortOwner { port, pid, name })
}

#[cfg(windows)]
fn tasklist_name(pid: u32) -> Option<String> {
    let output = Command::new("tasklist")
        .args(["/FI", &format!("PID eq {}", pid), "/NH", "/FO", "CSV"])
        .output()
        .ok()?;
    let line = String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()
        .map(|l| l.to_string())?;
    // CSV: "name.exe","pid","Console","1","8,364 K"
    let first = line.split(',').next()?.trim_matches('"').to_string();
    Some(first)
}
