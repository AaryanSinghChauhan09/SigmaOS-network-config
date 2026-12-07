use sigmaos_network_config::{
    DnsServer, HostEntry, InterfaceType, NetworkConfigManager, NetworkInterface,
};
use std::path::PathBuf;
use std::process;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands:");
        eprintln!("  add-interface <name> <type> - Add network interface");
        eprintln!("  remove-interface <name> - Remove network interface");
        eprintln!("  list-interfaces - List all interfaces");
        eprintln!("  list-interfaces-by-type <type> - List interfaces by type");
        eprintln!("  set-default-interface <name> - Set default interface");
        eprintln!("  set-ip <name> <ip> - Set interface IP address");
        eprintln!("  set-gateway <name> <gateway> - Set interface gateway");
        eprintln!("  add-dns <name> <dns> - Add DNS server to interface");
        eprintln!("  remove-dns <name> <dns> - Remove DNS server from interface");
        eprintln!("  add-host <ip> <hostname> - Add host entry");
        eprintln!("  remove-host <hostname> - Remove host entry");
        eprintln!("  list-hosts - List all hosts");
        eprintln!("  add-dns-server <address> <priority> - Add DNS server");
        eprintln!("  remove-dns-server <id> - Remove DNS server");
        eprintln!("  list-dns-servers - List all DNS servers");
        eprintln!("  detect - Detect network interfaces");
        process::exit(1);
    }

    let state_path = dirs::state_dir()
        .map(|p| p.join("sigmaos/network.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/network.json"));

    let mut manager = match NetworkConfigManager::new(state_path) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("Failed to initialize network config manager: {}", e);
            process::exit(1);
        }
    };

    let result = match args[1].as_str() {
        "add-interface" => {
            if args.len() < 4 {
                eprintln!("Usage: {} add-interface <name> <type>", args[0]);
                process::exit(1);
            }
            let name = &args[2];
            let interface_type = match args[3].as_str() {
                "ethernet" => InterfaceType::Ethernet,
                "wifi" => InterfaceType::WiFi,
                "bluetooth" => InterfaceType::Bluetooth,
                "vpn" => InterfaceType::VPN,
                "loopback" => InterfaceType::Loopback,
                "bridge" => InterfaceType::Bridge,
                "virtual" => InterfaceType::Virtual,
                _ => {
                    eprintln!("Invalid interface type. Use: ethernet, wifi, bluetooth, vpn, loopback, bridge, virtual");
                    process::exit(1);
                }
            };
            let interface = NetworkInterface::new(name.clone(), interface_type);
            manager.add_interface(interface)?;
            manager.save()?;
            println!("Interface added successfully");
            Ok(())
        }
        "remove-interface" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove-interface <name>", args[0]);
                process::exit(1);
            }
            let removed = manager.remove_interface(&args[2])?;
            if removed {
                manager.save()?;
                println!("Interface removed successfully");
            } else {
                eprintln!("Interface not found");
                process::exit(1);
            }
            Ok(())
        }
        "list-interfaces" => {
            let interfaces = manager.list_interfaces();
            println!("Network Interfaces:");
            for interface in interfaces {
                println!(
                    "  {}: {:?} ({:?}) - {:?}",
                    interface.name,
                    interface.interface_type,
                    interface.status,
                    if interface.is_default { "default" } else { "" }
                );
            }
            Ok(())
        }
        "list-interfaces-by-type" => {
            if args.len() < 3 {
                eprintln!("Usage: {} list-interfaces-by-type <type>", args[0]);
                process::exit(1);
            }
            let interface_type = match args[2].as_str() {
                "ethernet" => InterfaceType::Ethernet,
                "wifi" => InterfaceType::WiFi,
                "bluetooth" => InterfaceType::Bluetooth,
                "vpn" => InterfaceType::VPN,
                "loopback" => InterfaceType::Loopback,
                "bridge" => InterfaceType::Bridge,
                "virtual" => InterfaceType::Virtual,
                _ => {
                    eprintln!("Invalid interface type");
                    process::exit(1);
                }
            };
            let interfaces = manager.list_interfaces_by_type(&interface_type);
            println!("Interfaces of type {:?}:", interface_type);
            for interface in interfaces {
                println!(
                    "  {}: {:?} ({:?})",
                    interface.name, interface.interface_type, interface.status
                );
            }
            Ok(())
        }
        "set-default-interface" => {
            if args.len() < 3 {
                eprintln!("Usage: {} set-default-interface <name>", args[0]);
                process::exit(1);
            }
            manager.set_default_interface(&args[2])?;
            manager.save()?;
            println!("Default interface set successfully");
            Ok(())
        }
        "set-ip" => {
            if args.len() < 4 {
                eprintln!("Usage: {} set-ip <name> <ip>", args[0]);
                process::exit(1);
            }
            if let Some(interface) = manager.get_interface_mut(&args[2]) {
                interface.set_ip_address(args[3].clone());
                manager.save()?;
                println!("IP address set successfully");
            } else {
                eprintln!("Interface not found");
                process::exit(1);
            }
            Ok(())
        }
        "set-gateway" => {
            if args.len() < 4 {
                eprintln!("Usage: {} set-gateway <name> <gateway>", args[0]);
                process::exit(1);
            }
            if let Some(interface) = manager.get_interface_mut(&args[2]) {
                interface.set_gateway(args[3].clone());
                manager.save()?;
                println!("Gateway set successfully");
            } else {
                eprintln!("Interface not found");
                process::exit(1);
            }
            Ok(())
        }
        "add-dns" => {
            if args.len() < 4 {
                eprintln!("Usage: {} add-dns <name> <dns>", args[0]);
                process::exit(1);
            }
            if let Some(interface) = manager.get_interface_mut(&args[2]) {
                interface.add_dns_server(args[3].clone());
                manager.save()?;
                println!("DNS server added successfully");
            } else {
                eprintln!("Interface not found");
                process::exit(1);
            }
            Ok(())
        }
        "remove-dns" => {
            if args.len() < 4 {
                eprintln!("Usage: {} remove-dns <name> <dns>", args[0]);
                process::exit(1);
            }
            if let Some(interface) = manager.get_interface_mut(&args[2]) {
                interface.remove_dns_server(&args[3]);
                manager.save()?;
                println!("DNS server removed successfully");
            } else {
                eprintln!("Interface not found");
                process::exit(1);
            }
            Ok(())
        }
        "add-host" => {
            if args.len() < 4 {
                eprintln!("Usage: {} add-host <ip> <hostname>", args[0]);
                process::exit(1);
            }
            let host = HostEntry::new(args[2].clone(), args[3].clone());
            manager.add_host(host)?;
            manager.save()?;
            println!("Host added successfully");
            Ok(())
        }
        "remove-host" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove-host <hostname>", args[0]);
                process::exit(1);
            }
            let removed = manager.remove_host(&args[2])?;
            if removed {
                manager.save()?;
                println!("Host removed successfully");
            } else {
                eprintln!("Host not found");
                process::exit(1);
            }
            Ok(())
        }
        "list-hosts" => {
            let hosts = manager.list_hosts();
            println!("Host Entries:");
            for host in hosts {
                println!(
                    "  {}: {} (aliases: {})",
                    host.ip,
                    host.hostname,
                    host.aliases.join(", ")
                );
            }
            Ok(())
        }
        "add-dns-server" => {
            if args.len() < 4 {
                eprintln!("Usage: {} add-dns-server <address> <priority>", args[0]);
                process::exit(1);
            }
            let priority: u32 = args[3].parse().unwrap_or(1);
            let dns = DnsServer::new(args[2].clone(), priority);
            manager.add_dns_server(dns)?;
            manager.save()?;
            println!("DNS server added successfully");
            Ok(())
        }
        "remove-dns-server" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove-dns-server <id>", args[0]);
                process::exit(1);
            }
            let removed = manager.remove_dns_server(&args[2])?;
            if removed {
                manager.save()?;
                println!("DNS server removed successfully");
            } else {
                eprintln!("DNS server not found");
                process::exit(1);
            }
            Ok(())
        }
        "list-dns-servers" => {
            let dns_servers = manager.list_dns_servers();
            println!("DNS Servers:");
            for dns in dns_servers {
                println!(
                    "  {}: {} (priority: {}, enabled: {})",
                    dns.id, dns.address, dns.priority, dns.is_enabled
                );
            }
            Ok(())
        }
        "detect" => {
            let interfaces = manager.detect_interfaces()?;
            println!("Detected interfaces:");
            for interface in interfaces {
                println!("  {}: {:?}", interface.name, interface.interface_type);
            }
            Ok(())
        }
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    };

    result
}
