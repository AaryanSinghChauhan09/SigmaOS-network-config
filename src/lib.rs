//! SigmaOS network configuration (hosts/resolver).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug)]
pub enum NetworkConfigError { InvalidEntry(String), }
impl fmt::Display for NetworkConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::InvalidEntry(e) => write!(f, "invalid entry: {e}"), }
    }
}
impl std::error::Error for NetworkConfigError {}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct HostEntry { pub ip: String, pub hostname: String, pub aliases: Vec<String> }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DnsServer { pub id: String, pub address: String, pub priority: u32 }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct NetworkConfig { pub hosts: BTreeMap<String, HostEntry>, pub dns_servers: BTreeMap<String, DnsServer> }

impl NetworkConfig {
    pub fn new() -> Self { Self { hosts: BTreeMap::new(), dns_servers: BTreeMap::new() } }
    pub fn add_host(&mut self, entry: HostEntry) -> Result<(), NetworkConfigError> {
        if entry.ip.is_empty() { return Err(NetworkConfigError::InvalidEntry("ip empty".into())); }
        self.hosts.insert(entry.hostname.clone(), entry);
        Ok(())
    }
    pub fn add_dns(&mut self, server: DnsServer) -> Result<(), NetworkConfigError> {
        if server.address.is_empty() { return Err(NetworkConfigError::InvalidEntry("address empty".into())); }
        self.dns_servers.insert(server.id.clone(), server);
        Ok(())
    }
    pub fn list_hosts(&self) -> Vec<&HostEntry> { self.hosts.values().collect() }
    pub fn list_dns(&self) -> Vec<&DnsServer> { self.dns_servers.values().collect() }
    pub fn to_json(&self) -> Result<String, serde_json::Error> { serde_json::to_string_pretty(self) }
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> { serde_json::from_str(s) }
}

#[cfg(test)]
mod tests { use super::*; #[test] fn test_add_host() { let mut cfg = NetworkConfig::new(); cfg.add_host(HostEntry { ip: "127.0.0.1".to_string(), hostname: "localhost".to_string(), aliases: vec![] }).unwrap(); assert_eq!(cfg.list_hosts().len(), 1); } }
