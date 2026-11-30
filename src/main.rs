use std::env; use std::fs; use std::path::PathBuf;
fn state_path() -> PathBuf { dirs::state_dir().map(|p| p.join("sigmaos/network.json")).unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/network.json")) }
fn load() -> sigmaos_network_config::NetworkConfig {
    let path = state_path();
    if path.exists() { sigmaos_network_config::NetworkConfig::from_json(&fs::read_to_string(&path).unwrap()).unwrap_or_else(|_| sigmaos_network_config::NetworkConfig::new()) }
    else { sigmaos_network_config::NetworkConfig::new() }
}
fn save(cfg: &sigmaos_network_config::NetworkConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() { eprintln!("usage: sigmaos-network-config <command>\ncommands: add-host add-dns list-hosts list-dns remove-host remove-dns path"); return Ok(()); }
    match args[0].as_str() {
        "add-host" => {
            if args.len() < 4 { return Err("usage: sigmaos-network-config add-host <ip> <hostname> <aliases...>".into()); }
            let mut cfg = load();
            cfg.add_host(sigmaos_network_config::HostEntry { ip: args[1].clone(), hostname: args[2].clone(), aliases: args[3..].to_vec() })?;
            save(&cfg)?;
            println!("host '{}' added", args[2]);
        }
        "add-dns" => {
            if args.len() < 4 { return Err("usage: sigmaos-network-config add-dns <id> <address> <priority>".into()); }
            let mut cfg = load();
            cfg.add_dns(sigmaos_network_config::DnsServer { id: args[1].clone(), address: args[2].clone(), priority: args[3].parse()? })?;
            save(&cfg)?;
            println!("dns '{}' added", args[1]);
        }
        "list-hosts" => { for host in load().list_hosts() { println!("{}: {} ({})", host.ip, host.hostname, host.aliases.join(", ")); } }
        "list-dns" => { for dns in load().list_dns() { println!("{}: {} (priority: {})", dns.id, dns.address, dns.priority); } }
        "remove-host" => {
            if args.len() != 2 { return Err("usage: sigmaos-network-config remove-host <hostname>".into()); }
            let mut cfg = load();
            cfg.hosts.remove(&args[1]);
            save(&cfg)?;
            println!("host '{}' removed", args[1]);
        }
        "remove-dns" => {
            if args.len() != 2 { return Err("usage: sigmaos-network-config remove-dns <id>".into()); }
            let mut cfg = load();
            cfg.dns_servers.remove(&args[1]);
            save(&cfg)?;
            println!("dns '{}' removed", args[1]);
        }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
