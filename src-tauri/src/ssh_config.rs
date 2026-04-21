use crate::models::{SSHConfigDirective, SSHConfigEntry};
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub fn home_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
}

pub fn config_files() -> Vec<PathBuf> {
    let home = home_dir();
    let mut files = Vec::new();
    let main = home.join(".ssh/config");
    if main.exists() {
        files.push(main);
    }
    let config_d = home.join(".ssh/config.d");
    if let Ok(entries) = fs::read_dir(&config_d) {
        let mut list: Vec<PathBuf> = entries
            .flatten()
            .filter(|e| {
                e.file_name()
                    .to_str()
                    .map(|s| !s.starts_with('.'))
                    .unwrap_or(false)
            })
            .map(|e| e.path())
            .collect();
        list.sort();
        files.extend(list);
    }
    files
}

pub fn parse_all() -> Vec<SSHConfigEntry> {
    let mut entries = Vec::new();
    for file in config_files() {
        if let Ok(content) = fs::read_to_string(&file) {
            entries.extend(parse_content(&content, &file));
        }
    }
    entries
}

pub fn parse_content(content: &str, source_file: &Path) -> Vec<SSHConfigEntry> {
    let mut entries = Vec::new();
    let mut current_host: Option<String> = None;
    let mut current_commented = false;
    let mut current_directives: Vec<SSHConfigDirective> = Vec::new();
    let mut comment_buffer: Vec<String> = Vec::new();

    let source_str = source_file.to_string_lossy().into_owned();

    macro_rules! flush {
        () => {
            if let Some(host) = current_host.take() {
                if host != "*" {
                    entries.push(SSHConfigEntry {
                        id: Uuid::new_v4(),
                        host,
                        directives: std::mem::take(&mut current_directives),
                        source_file: source_str.clone(),
                        comment: comment_buffer.join("\n"),
                        commented: current_commented,
                    });
                }
            }
            comment_buffer.clear();
            current_commented = false;
        };
    }

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if current_host.is_none() {
                comment_buffer.clear();
            }
            continue;
        }

        if let Some(uncommented) = trimmed.strip_prefix('#') {
            let uncommented = uncommented.trim_start_matches(|c: char| c == '#' || c.is_whitespace());
            let parts: Vec<&str> = uncommented.splitn(2, char::is_whitespace).map(|p| p.trim()).collect();

            if parts.len() == 2 && parts[0].eq_ignore_ascii_case("host") {
                flush!();
                current_host = Some(parts[1].to_string());
                current_commented = true;
                continue;
            }

            if current_host.is_some() && current_commented && parts.len() == 2 {
                let key = parts[0];
                if !key.eq_ignore_ascii_case("include") && !key.eq_ignore_ascii_case("match") {
                    current_directives.push(SSHConfigDirective {
                        id: Uuid::new_v4(),
                        key: key.to_string(),
                        value: parts[1].to_string(),
                    });
                }
                continue;
            }

            if current_host.is_none() {
                comment_buffer.push(trimmed.to_string());
            }
            continue;
        }

        if current_commented && current_host.is_some() {
            flush!();
        }

        let parts: Vec<&str> = trimmed.splitn(2, char::is_whitespace).map(|p| p.trim()).collect();
        if parts.len() != 2 {
            continue;
        }

        let key = parts[0];
        let value = parts[1];

        if key.eq_ignore_ascii_case("host") {
            flush!();
            current_host = Some(value.to_string());
        } else if key.eq_ignore_ascii_case("include") || key.eq_ignore_ascii_case("match") {
            continue;
        } else if current_host.is_some() {
            current_directives.push(SSHConfigDirective {
                id: Uuid::new_v4(),
                key: key.to_string(),
                value: value.to_string(),
            });
        }
    }
    flush!();

    entries
}

pub fn serialize(entries: &[SSHConfigEntry]) -> String {
    let mut lines: Vec<String> = Vec::new();
    for (i, entry) in entries.iter().enumerate() {
        if i > 0 {
            lines.push(String::new());
        }
        if !entry.comment.is_empty() {
            lines.push(entry.comment.clone());
        }
        let prefix = if entry.commented { "# " } else { "" };
        lines.push(format!("{}Host {}", prefix, entry.host));
        for d in &entry.directives {
            lines.push(format!("{}    {} {}", prefix, d.key, d.value));
        }
    }
    lines.push(String::new());
    lines.join("\n")
}

pub fn save_entries_to_file(all_entries: &[SSHConfigEntry], file: &Path) {
    let file_str = file.to_string_lossy();
    let file_entries: Vec<SSHConfigEntry> = all_entries
        .iter()
        .filter(|e| e.source_file == file_str)
        .cloned()
        .collect();

    let home = home_dir();
    let main = home.join(".ssh/config");

    let content = if file == main {
        let header = preserve_header(file);
        format!("{}{}", header, serialize(&file_entries))
    } else {
        serialize(&file_entries)
    };

    let _ = fs::write(file, content);
}

fn preserve_header(path: &Path) -> String {
    let Ok(existing) = fs::read_to_string(path) else {
        return String::new();
    };
    let mut header: Vec<String> = Vec::new();
    for line in existing.lines() {
        if line.trim().to_lowercase().starts_with("host ") {
            break;
        }
        header.push(line.to_string());
    }
    if !header.is_empty() && header.last().map(|l| !l.is_empty()).unwrap_or(false) {
        header.push(String::new());
    }
    header.join("\n")
}
