//! SigmaOS network configuration for hosts, DNS, and network interfaces.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;

/// Errors that can occur in network configuration.
#[derive(Debug, Error)]
pub enum NetworkConfigError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Invalid network configuration: {0}")]
    InvalidConfig(String),
    #[error("Interface not found: {0}")]
    InterfaceNotFound(String),
    #[error("Host not found: {0}")]
    HostNotFound(String),
}

/// Network interface type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum InterfaceType {
    Ethernet,
    WiFi,
    Bluetooth,
    VPN,
    Loopback,
    Bridge,
    Virtual,
}

/// Network interface status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum InterfaceStatus {
    Up,
    Down,
    Unknown,
}

/// IP configuration method.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum IpConfigMethod {
    Dhcp,
    Static,
    Auto,
}

/// Network interface configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkInterface {
    pub name: String,
    pub interface_type: InterfaceType,
    pub status: InterfaceStatus,
    pub mac_address: Option<String>,
    pub ip_address: Option<String>,
    pub subnet_mask: Option<String>,
    pub gateway: Option<String>,
    pub dns_servers: Vec<String>,
    pub ip_config_method: IpConfigMethod,
    pub is_default: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl NetworkInterface {
    /// Creates a new network interface.
    pub fn new(name: String, interface_type: InterfaceType) -> Self {
        let now = Utc::now();
        Self {
            name,
            interface_type,
            status: InterfaceStatus::Down,
            mac_address: None,
            ip_address: None,
            subnet_mask: None,
            gateway: None,
            dns_servers: Vec::new(),
            ip_config_method: IpConfigMethod::Auto,
            is_default: false,
            created_at: now,
            updated_at: now,
        }
    }

    /// Sets MAC address.
    pub fn set_mac_address(&mut self, mac: String) {
        self.mac_address = Some(mac);
        self.updated_at = Utc::now();
    }

    /// Sets IP address.
    pub fn set_ip_address(&mut self, ip: String) {
        self.ip_address = Some(ip);
        self.updated_at = Utc::now();
    }

    /// Sets subnet mask.
    pub fn set_subnet_mask(&mut self, mask: String) {
        self.subnet_mask = Some(mask);
        self.updated_at = Utc::now();
    }

    /// Sets gateway.
    pub fn set_gateway(&mut self, gateway: String) {
        self.gateway = Some(gateway);
        self.updated_at = Utc::now();
    }

    /// Adds DNS server.
    pub fn add_dns_server(&mut self, dns: String) {
        if !self.dns_servers.contains(&dns) {
            self.dns_servers.push(dns);
            self.updated_at = Utc::now();
        }
    }

    /// Removes DNS server.
    pub fn remove_dns_server(&mut self, dns: &str) {
        self.dns_servers.retain(|s| s != dns);
        self.updated_at = Utc::now();
    }

    /// Sets IP configuration method.
    pub fn set_ip_config_method(&mut self, method: IpConfigMethod) {
        self.ip_config_method = method;
        self.updated_at = Utc::now();
    }

    /// Sets interface status.
    pub fn set_status(&mut self, status: InterfaceStatus) {
        self.status = status;
        self.updated_at = Utc::now();
    }

    /// Sets as default interface.
    pub fn set_default(&mut self, is_default: bool) {
        self.is_default = is_default;
        self.updated_at = Utc::now();
    }

    /// Checks if interface is up.
    pub fn is_up(&self) -> bool {
        self.status == InterfaceStatus::Up
    }

    /// Checks if interface is default.
    pub fn is_default_interface(&self) -> bool {
        self.is_default
    }
}

/// Host entry for /etc/hosts.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostEntry {
    pub ip: String,
    pub hostname: String,
    pub aliases: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl HostEntry {
    /// Creates a new host entry.
    pub fn new(ip: String, hostname: String) -> Self {
        let now = Utc::now();
        Self {
            ip,
            hostname,
            aliases: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }

    /// Adds an alias.
    pub fn add_alias(&mut self, alias: String) {
        if !self.aliases.contains(&alias) {
            self.aliases.push(alias);
            self.updated_at = Utc::now();
        }
    }

    /// Removes an alias.
    pub fn remove_alias(&mut self, alias: &str) {
        self.aliases.retain(|a| a != alias);
        self.updated_at = Utc::now();
    }
}

/// DNS server configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnsServer {
    pub id: String,
    pub address: String,
    pub priority: u32,
    pub is_enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl DnsServer {
    /// Creates a new DNS server.
    pub fn new(address: String, priority: u32) -> Self {
        let now = Utc::now();
        Self {
            id: format!("dns-{}", now.timestamp()),
            address,
            priority,
            is_enabled: true,
            created_at: now,
            updated_at: now,
        }
    }

    /// Sets priority.
    pub fn set_priority(&mut self, priority: u32) {
        self.priority = priority;
        self.updated_at = Utc::now();
    }

    /// Enables the DNS server.
    pub fn enable(&mut self) {
        self.is_enabled = true;
        self.updated_at = Utc::now();
    }

    /// Disables the DNS server.
    pub fn disable(&mut self) {
        self.is_enabled = false;
        self.updated_at = Utc::now();
    }
}

/// Network configuration state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfigState {
    pub interfaces: HashMap<String, NetworkInterface>,
    pub hosts: HashMap<String, HostEntry>,
    pub dns_servers: HashMap<String, DnsServer>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl NetworkConfigState {
    /// Creates a new network configuration state.
    pub fn new() -> Self {
        let now = Utc::now();
        Self {
            interfaces: HashMap::new(),
            hosts: HashMap::new(),
            dns_servers: HashMap::new(),
            created_at: now,
            updated_at: now,
        }
    }
}

impl Default for NetworkConfigState {
    fn default() -> Self {
        Self::new()
    }
}

/// Network configuration manager.
pub struct NetworkConfigManager {
    pub state: NetworkConfigState,
    pub state_path: PathBuf,
}

impl NetworkConfigManager {
    /// Creates a new network configuration manager.
    pub fn new(state_path: PathBuf) -> Result<Self, NetworkConfigError> {
        let state = if state_path.exists() {
            let content = fs::read_to_string(&state_path)?;
            serde_json::from_str(&content)?
        } else {
            NetworkConfigState::new()
        };

        Ok(Self { state, state_path })
    }

    /// Saves the current state.
    pub fn save(&self) -> Result<(), NetworkConfigError> {
        if let Some(parent) = self.state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(&self.state)?;
        fs::write(&self.state_path, json)?;
        Ok(())
    }

    /// Adds a network interface.
    pub fn add_interface(&mut self, interface: NetworkInterface) -> Result<(), NetworkConfigError> {
        self.state
            .interfaces
            .insert(interface.name.clone(), interface);
        self.state.updated_at = Utc::now();
        Ok(())
    }

    /// Removes a network interface.
    pub fn remove_interface(&mut self, name: &str) -> Result<bool, NetworkConfigError> {
        let removed = self.state.interfaces.remove(name).is_some();
        if removed {
            self.state.updated_at = Utc::now();
        }
        Ok(removed)
    }

    /// Gets a network interface by name.
    pub fn get_interface(&self, name: &str) -> Option<&NetworkInterface> {
        self.state.interfaces.get(name)
    }

    /// Gets a mutable network interface by name.
    pub fn get_interface_mut(&mut self, name: &str) -> Option<&mut NetworkInterface> {
        self.state.interfaces.get_mut(name)
    }

    /// Lists all network interfaces.
    pub fn list_interfaces(&self) -> Vec<&NetworkInterface> {
        self.state.interfaces.values().collect()
    }

    /// Lists interfaces by type.
    pub fn list_interfaces_by_type(
        &self,
        interface_type: &InterfaceType,
    ) -> Vec<&NetworkInterface> {
        self.state
            .interfaces
            .values()
            .filter(|i| &i.interface_type == interface_type)
            .collect()
    }

    /// Gets the default interface.
    pub fn get_default_interface(&self) -> Option<&NetworkInterface> {
        self.state.interfaces.values().find(|i| i.is_default)
    }

    /// Sets an interface as default.
    pub fn set_default_interface(&mut self, name: &str) -> Result<(), NetworkConfigError> {
        // Clear default flag on all interfaces
        for interface in self.state.interfaces.values_mut() {
            interface.set_default(false);
        }
        // Set default on the specified interface
        if let Some(interface) = self.state.interfaces.get_mut(name) {
            interface.set_default(true);
            self.state.updated_at = Utc::now();
            Ok(())
        } else {
            Err(NetworkConfigError::InterfaceNotFound(name.to_string()))
        }
    }

    /// Adds a host entry.
    pub fn add_host(&mut self, host: HostEntry) -> Result<(), NetworkConfigError> {
        self.state.hosts.insert(host.hostname.clone(), host);
        self.state.updated_at = Utc::now();
        Ok(())
    }

    /// Removes a host entry.
    pub fn remove_host(&mut self, hostname: &str) -> Result<bool, NetworkConfigError> {
        let removed = self.state.hosts.remove(hostname).is_some();
        if removed {
            self.state.updated_at = Utc::now();
        }
        Ok(removed)
    }

    /// Gets a host entry by hostname.
    pub fn get_host(&self, hostname: &str) -> Option<&HostEntry> {
        self.state.hosts.get(hostname)
    }

    /// Lists all host entries.
    pub fn list_hosts(&self) -> Vec<&HostEntry> {
        self.state.hosts.values().collect()
    }

    /// Adds a DNS server.
    pub fn add_dns_server(&mut self, dns: DnsServer) -> Result<(), NetworkConfigError> {
        self.state.dns_servers.insert(dns.id.clone(), dns);
        self.state.updated_at = Utc::now();
        Ok(())
    }

    /// Removes a DNS server.
    pub fn remove_dns_server(&mut self, id: &str) -> Result<bool, NetworkConfigError> {
        let removed = self.state.dns_servers.remove(id).is_some();
        if removed {
            self.state.updated_at = Utc::now();
        }
        Ok(removed)
    }

    /// Gets a DNS server by ID.
    pub fn get_dns_server(&self, id: &str) -> Option<&DnsServer> {
        self.state.dns_servers.get(id)
    }

    /// Lists all DNS servers.
    pub fn list_dns_servers(&self) -> Vec<&DnsServer> {
        self.state.dns_servers.values().collect()
    }

    /// Lists enabled DNS servers.
    pub fn list_enabled_dns_servers(&self) -> Vec<&DnsServer> {
        self.state
            .dns_servers
            .values()
            .filter(|d| d.is_enabled)
            .collect()
    }

    /// Detects network interfaces from `/sys/class/net`.
    /// Returns an empty list when sysfs is unavailable.
    pub fn detect_interfaces(&mut self) -> Result<Vec<NetworkInterface>, NetworkConfigError> {
        let net_dir = std::path::Path::new("/sys/class/net");
        let entries = match std::fs::read_dir(net_dir) {
            Ok(e) => e,
            Err(_) => return Ok(Vec::new()),
        };
        let mut interfaces = Vec::new();
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.is_empty() {
                continue;
            }
            let path = entry.path();
            let interface_type = if name == "lo" {
                InterfaceType::Loopback
            } else if path.join("wireless").exists() {
                InterfaceType::WiFi
            } else if path.join("bridge").exists() {
                InterfaceType::Bridge
            } else if [
                "tun",
                "tap",
                "veth",
                "virbr",
                "vmnet",
                "wg",
                "zt",
                "tailscale",
            ]
            .iter()
            .any(|p| name.starts_with(p))
            {
                if name.starts_with("wg") || name.starts_with("zt") || name.starts_with("tailscale")
                {
                    InterfaceType::VPN
                } else {
                    InterfaceType::Virtual
                }
            } else {
                InterfaceType::Ethernet
            };
            let mut iface = NetworkInterface::new(name, interface_type);
            iface.status = match std::fs::read_to_string(path.join("operstate"))
                .unwrap_or_default()
                .trim()
            {
                "up" => InterfaceStatus::Up,
                "down" => InterfaceStatus::Down,
                _ => InterfaceStatus::Unknown,
            };
            if let Ok(mac) = std::fs::read_to_string(path.join("address")) {
                let mac = mac.trim();
                if !mac.is_empty() && mac != "00:00:00:00:00:00" {
                    iface.set_mac_address(mac.to_string());
                }
            }
            interfaces.push(iface);
        }
        interfaces.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(interfaces)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_network_interface_creation() {
        let interface = NetworkInterface::new("eth0".to_string(), InterfaceType::Ethernet);
        assert_eq!(interface.name, "eth0");
        assert_eq!(interface.interface_type, InterfaceType::Ethernet);
        assert!(!interface.is_up());
        assert!(!interface.is_default_interface());
    }

    #[test]
    fn test_network_interface_settings() {
        let mut interface = NetworkInterface::new("eth0".to_string(), InterfaceType::Ethernet);
        interface.set_ip_address("192.168.1.100".to_string());
        interface.set_gateway("192.168.1.1".to_string());
        interface.add_dns_server("8.8.8.8".to_string());
        interface.add_dns_server("1.1.1.1".to_string());

        assert_eq!(interface.ip_address, Some("192.168.1.100".to_string()));
        assert_eq!(interface.gateway, Some("192.168.1.1".to_string()));
        assert_eq!(interface.dns_servers.len(), 2);
    }

    #[test]
    fn test_host_entry_creation() {
        let mut host = HostEntry::new("192.168.1.10".to_string(), "server".to_string());
        host.add_alias("webserver".to_string());
        host.add_alias("app".to_string());

        assert_eq!(host.ip, "192.168.1.10");
        assert_eq!(host.hostname, "server");
        assert_eq!(host.aliases.len(), 2);
    }

    #[test]
    fn test_dns_server_creation() {
        let mut dns = DnsServer::new("8.8.8.8".to_string(), 1);
        dns.set_priority(2);
        dns.disable();

        assert_eq!(dns.address, "8.8.8.8");
        assert_eq!(dns.priority, 2);
        assert!(!dns.is_enabled);
    }

    #[test]
    fn test_network_config_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("network.json");
        let manager = NetworkConfigManager::new(state_path).unwrap();
        assert_eq!(manager.state.interfaces.len(), 0);
    }

    #[test]
    fn test_add_interface() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("network.json");
        let mut manager = NetworkConfigManager::new(state_path).unwrap();

        let interface = NetworkInterface::new("eth0".to_string(), InterfaceType::Ethernet);
        let interface_name = interface.name.clone();
        manager.add_interface(interface).unwrap();

        assert_eq!(manager.state.interfaces.len(), 1);
        assert!(manager.get_interface(&interface_name).is_some());
    }

    #[test]
    fn test_set_default_interface() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("network.json");
        let mut manager = NetworkConfigManager::new(state_path).unwrap();

        let interface1 = NetworkInterface::new("eth0".to_string(), InterfaceType::Ethernet);
        let interface2 = NetworkInterface::new("wlan0".to_string(), InterfaceType::WiFi);
        manager.add_interface(interface1).unwrap();
        manager.add_interface(interface2).unwrap();

        manager.set_default_interface("eth0").unwrap();
        assert!(manager
            .get_interface("eth0")
            .unwrap()
            .is_default_interface());
        assert!(!manager
            .get_interface("wlan0")
            .unwrap()
            .is_default_interface());
    }

    #[test]
    fn test_add_host() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("network.json");
        let mut manager = NetworkConfigManager::new(state_path).unwrap();

        let host = HostEntry::new("192.168.1.10".to_string(), "server".to_string());
        let hostname = host.hostname.clone();
        manager.add_host(host).unwrap();

        assert_eq!(manager.state.hosts.len(), 1);
        assert!(manager.get_host(&hostname).is_some());
    }

    #[test]
    fn test_add_dns_server() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("network.json");
        let mut manager = NetworkConfigManager::new(state_path).unwrap();

        let dns = DnsServer::new("8.8.8.8".to_string(), 1);
        let dns_id = dns.id.clone();
        manager.add_dns_server(dns).unwrap();

        assert_eq!(manager.state.dns_servers.len(), 1);
        assert!(manager.get_dns_server(&dns_id).is_some());
    }

    #[test]
    fn test_detect_interfaces() {
        let temp_dir = tempdir().unwrap();
        let state_path = temp_dir.path().join("network.json");
        let mut manager = NetworkConfigManager::new(state_path).unwrap();

        let interfaces = manager.detect_interfaces().unwrap();
        assert!(interfaces.iter().all(|i| !i.name.is_empty()));
    }
}
