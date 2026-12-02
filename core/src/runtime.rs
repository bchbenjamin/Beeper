//! Discovery of known local Connect endpoints, without inspecting private session files.
use crate::transport::{LocalTransport, TransportError};
use serde::{Deserialize, Serialize};
use std::{net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream}, time::Duration};
pub const DEFAULT_PORT: u16 = 23373;
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct RuntimeInfo {
    pub app: AppInfo, pub platform: PlatformInfo, pub server: ServerInfo, pub endpoints: Endpoints,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct AppInfo { pub name: String, pub version: String, pub bundle_id: String }
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct PlatformInfo { pub os: String, pub arch: String, pub release: Option<String> }
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct ServerInfo {
    pub status: String, pub base_url: String, pub port: u16, pub hostname: String,
    pub remote_access: bool, pub mcp_enabled: bool,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Endpoints {
    pub oauth: OAuthEndpoints, pub spec: String, pub mcp: String, pub ws_events: String,
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct OAuthEndpoints {
    pub authorization_endpoint: String, pub token_endpoint: String,
    pub introspection_endpoint: String, pub userinfo_endpoint: String,
    pub revocation_endpoint: String, pub registration_endpoint: String,
}
pub fn default_addresses() -> [SocketAddr; 2] {
    [(Ipv4Addr::LOCALHOST, DEFAULT_PORT).into(), (Ipv6Addr::LOCALHOST, DEFAULT_PORT).into()]
}
// TCP reachability is only a hint, not identity verification.
pub fn reachable_defaults() -> Vec<SocketAddr> {
    default_addresses().into_iter()
        .filter(|a| TcpStream::connect_timeout(a, Duration::from_millis(250)).is_ok()).collect()
}
impl LocalTransport {
    pub fn typed_runtime_info(&self) -> Result<RuntimeInfo, TransportError> {
        self.json(&crate::api::Operation::Info.target()?, None)
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RuntimeSupport { OfficialInstallerAvailable, OfficialInstallerUnavailable, Unknown }
pub fn platform_headless_support() -> RuntimeSupport {
    if cfg!(windows) { RuntimeSupport::OfficialInstallerUnavailable }
    else if cfg!(target_os = "linux") || cfg!(target_os = "macos") { RuntimeSupport::OfficialInstallerAvailable }
    else { RuntimeSupport::Unknown }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_discovery_only() {
        assert!(default_addresses().iter().all(|a| a.ip().is_loopback() && a.port() == DEFAULT_PORT));
    }
}
