use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TunnelType {
    Local,
    Remote,
    Dynamic,
}

impl TunnelType {
    pub fn flag(&self) -> &'static str {
        match self {
            TunnelType::Local => "-L",
            TunnelType::Remote => "-R",
            TunnelType::Dynamic => "-D",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TunnelEntry {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub kind: TunnelType,
    pub local_port: u16,
    pub remote_host: String,
    pub remote_port: u16,
    #[serde(default)]
    pub bind_address: String,
}

impl TunnelEntry {
    pub fn ssh_argument(&self) -> String {
        let bind = if self.bind_address.is_empty() {
            String::new()
        } else {
            format!("{}:", self.bind_address)
        };
        match self.kind {
            TunnelType::Local | TunnelType::Remote => {
                format!("{}{}:{}:{}", bind, self.local_port, self.remote_host, self.remote_port)
            }
            TunnelType::Dynamic => format!("{}{}", bind, self.local_port),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum AuthMethod {
    IdentityFile,
    Password,
}

impl Default for AuthMethod {
    fn default() -> Self { AuthMethod::IdentityFile }
}

fn default_port() -> u16 { 22 }
fn default_true() -> bool { true }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SSHTunnelConfig {
    pub id: Uuid,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub auth_method: AuthMethod,
    #[serde(default)]
    pub identity_file: String,
    #[serde(default)]
    pub tunnels: Vec<TunnelEntry>,
    #[serde(default)]
    pub auto_connect: bool,
    #[serde(default = "default_true")]
    pub disconnect_on_quit: bool,
    #[serde(default = "default_true")]
    pub auto_reconnect: bool,
    #[serde(default)]
    pub additional_args: String,
}

impl Default for SSHTunnelConfig {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: String::new(),
            host: String::new(),
            port: 22,
            username: String::new(),
            auth_method: AuthMethod::IdentityFile,
            identity_file: String::new(),
            tunnels: Vec::new(),
            auto_connect: false,
            disconnect_on_quit: true,
            auto_reconnect: true,
            additional_args: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "state", content = "message")]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Error(String),
}

impl ConnectionState {
    pub fn is_active(&self) -> bool {
        matches!(self, ConnectionState::Connecting | ConnectionState::Connected)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SSHConfigDirective {
    pub id: Uuid,
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SSHConfigEntry {
    pub id: Uuid,
    pub host: String,
    pub directives: Vec<SSHConfigDirective>,
    pub source_file: String,
    #[serde(default)]
    pub comment: String,
    #[serde(default)]
    pub commented: bool,
}
