use std::env; use std::fs; use std::path::PathBuf;
fn state_path() -> PathBuf { dirs::state_dir().map(|p| p.join("sigmaos/timezone.json")).unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/timezone.json"))) }
fn load() -> sigmaos_timezone_manager::TimezoneConfig {
    let path = state_path();
    if path.exists() { sigmaos_timezone_manager::TimezoneConfig::from_json(&fs::read_to_string(&path).unwrap_or_default()).unwrap_or_default() }
    else { sigmaos_timezone_manager::TimezoneConfig::new() }
}
fn save(cfg: &sigmaos_timezone_manager::TimezoneConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() { eprintln!("usage: sigmaos-timezone-manager <command>\ncommands: add list set path"); return Ok(()); }
    match args[0].as_str() {
        "add" => {
            if args.len() < 4 { return Err("usage: sigmaos-timezone-manager add <id> <name> <region>".into()); }
            let mut cfg = load();
            cfg.add_timezone(sigmaos_timezone_manager::Timezone { id: args[1].clone(), name: args[2].clone(), region: args[3].clone() })?;
            save(&cfg)?;
            println!("timezone '{}' added", args[1]);
        }
        "list" => { for tz in load().list_timezones() { println!("{}: {} ({})", tz.id, tz.name, tz.region); } }
        "set" => {
            if args.len() != 2 { return Err("usage: sigmaos-timezone-manager set <region>".into()); }
            let mut cfg = load();
            cfg.current = args[1].clone();
            save(&cfg)?;
            println!("current timezone set to '{}'", args[1]);
        }
        "path" => println!("{}", state_path().display()),
        _ => return Err(format!("unknown command: {}", args[0]).into()),
    }
    Ok(())
}
