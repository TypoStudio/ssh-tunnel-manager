use crate::models::{AuthMethod, SSHTunnelConfig, TunnelEntry, TunnelType};
use uuid::Uuid;

pub fn encode(config: &SSHTunnelConfig) -> String {
    let name = urlencoding::encode(&config.name);
    let mut lines = vec![format!(
        "sshtunnel://{}@{}:{}/{}",
        config.username, config.host, config.port, name
    )];
    for entry in &config.tunnels {
        match entry.kind {
            TunnelType::Local => lines.push(format!(
                "L:{}:{}:{}",
                entry.local_port, entry.remote_host, entry.remote_port
            )),
            TunnelType::Remote => lines.push(format!(
                "R:{}:{}:{}",
                entry.local_port, entry.remote_host, entry.remote_port
            )),
            TunnelType::Dynamic => lines.push(format!("D:{}", entry.local_port)),
        }
    }
    lines.join("\n")
}

pub fn build_cli(config: &SSHTunnelConfig) -> String {
    let mut args = vec!["ssh".to_string(), "-N".to_string()];
    if config.port != 22 {
        args.push("-p".into());
        args.push(config.port.to_string());
    }
    match config.auth_method {
        AuthMethod::IdentityFile => {
            if !config.identity_file.is_empty() {
                args.push("-i".into());
                args.push(config.identity_file.clone());
            }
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
        args.push(config.additional_args.clone());
    }
    args.push(format!("{}@{}", config.username, config.host));
    args.join(" ")
}

pub fn decode(input: &str) -> Option<SSHTunnelConfig> {
    let raw = input.trim();
    if !raw.starts_with("sshtunnel://") {
        return None;
    }
    let lines: Vec<&str> = raw
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .collect();
    let header = lines.first()?;
    let uri = &header["sshtunnel://".len()..];

    let at_idx = uri.find('@')?;
    let user = &uri[..at_idx];
    let after_at = &uri[at_idx + 1..];

    let (host_part, name) = if let Some(slash_idx) = after_at.find('/') {
        let name = urlencoding::decode(&after_at[slash_idx + 1..])
            .map(|c| c.into_owned())
            .unwrap_or_default();
        (&after_at[..slash_idx], name)
    } else {
        (after_at, String::new())
    };

    let mut host_iter = host_part.splitn(2, ':');
    let host = host_iter.next()?.to_string();
    let port: u16 = host_iter
        .next()
        .and_then(|p| p.parse().ok())
        .unwrap_or(22);

    let mut tunnels = Vec::new();
    for line in lines.iter().skip(1) {
        if let Some(entry) = parse_tunnel_line(line) {
            tunnels.push(entry);
        }
    }

    Some(SSHTunnelConfig {
        id: Uuid::new_v4(),
        name,
        host,
        port,
        username: user.to_string(),
        tunnels,
        ..Default::default()
    })
}

fn parse_tunnel_line(line: &str) -> Option<TunnelEntry> {
    let parts: Vec<&str> = line.splitn(4, ':').collect();
    if parts.len() < 2 {
        return None;
    }
    let type_str = parts[0].to_uppercase();
    let mut entry = TunnelEntry {
        id: Uuid::new_v4(),
        kind: TunnelType::Local,
        local_port: 0,
        remote_host: "localhost".into(),
        remote_port: 0,
        bind_address: String::new(),
    };
    match type_str.as_str() {
        "L" | "R" => {
            if parts.len() != 4 {
                return None;
            }
            entry.kind = if type_str == "L" { TunnelType::Local } else { TunnelType::Remote };
            entry.local_port = parts[1].parse().ok()?;
            entry.remote_host = parts[2].to_string();
            entry.remote_port = parts[3].parse().ok()?;
        }
        "D" => {
            entry.kind = TunnelType::Dynamic;
            entry.local_port = parts[1].parse().ok()?;
        }
        _ => return None,
    }
    Some(entry)
}
