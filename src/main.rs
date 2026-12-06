use sigmaos_timezone_manager::zoneinfo;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const DEFAULT_ZONEINFO: &str = "/usr/share/zoneinfo";

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/timezone.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/timezone.json"))
}
fn load() -> sigmaos_timezone_manager::TimezoneConfig {
    let path = state_path();
    if path.exists() {
        sigmaos_timezone_manager::TimezoneConfig::from_json(
            &fs::read_to_string(&path).unwrap_or_default(),
        )
        .unwrap_or_else(|_| sigmaos_timezone_manager::TimezoneConfig::new())
    } else {
        sigmaos_timezone_manager::TimezoneConfig::new()
    }
}
fn save(cfg: &sigmaos_timezone_manager::TimezoneConfig) -> Result<(), Box<dyn std::error::Error>> {
    let path = state_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, cfg.to_json()?)?;
    Ok(())
}

fn usage() -> ! {
    eprintln!(
        "usage: sigmaos-timezone-manager <command> [options]\n\
         commands:\n\
           add <id> <name> <region>   add a zone to the SigmaOS store\n\
           list                        list stored zones\n\
           set <zone> [--root DIR] [--zoneinfo DIR]\n\
                                      apply zone via /etc/localtime + /etc/timezone\n\
           current [--root DIR] [--zoneinfo DIR]\n\
                                      show effective zone\n\
           zones [--zoneinfo DIR]      list zones in the zoneinfo database\n\
           path                        show store path"
    );
    std::process::exit(2);
}

fn opt_value(args: &[String], flag: &str, default: &str) -> String {
    args.windows(2)
        .find(|w| w[0] == flag)
        .map(|w| w[1].clone())
        .unwrap_or_else(|| default.to_string())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    match args[0].as_str() {
        "add" => {
            if args.len() < 4 {
                return Err("usage: sigmaos-timezone-manager add <id> <name> <region>".into());
            }
            let mut cfg = load();
            cfg.add_timezone(sigmaos_timezone_manager::Timezone {
                id: args[1].clone(),
                name: args[2].clone(),
                region: args[3].clone(),
            })?;
            save(&cfg)?;
            println!("timezone '{}' added", args[1]);
        }
        "list" => {
            for tz in load().list_timezones() {
                println!("{}: {} ({})", tz.id, tz.name, tz.region);
            }
        }
        "set" => {
            if args.len() < 2 {
                return Err(
                    "usage: sigmaos-timezone-manager set <zone> [--root DIR] [--zoneinfo DIR]"
                        .into(),
                );
            }
            let root = opt_value(&args, "--root", "/");
            let zoneinfo = opt_value(&args, "--zoneinfo", DEFAULT_ZONEINFO);
            let etc = Path::new(&root).join("etc");
            let zi = Path::new(&zoneinfo);
            zoneinfo::set_timezone(zi, &args[1], &etc)?;
            let mut cfg = load();
            cfg.current = args[1].clone();
            save(&cfg)?;
            println!("current timezone set to '{}'", args[1]);
        }
        "current" => {
            let root = opt_value(&args, "--root", "/");
            let zoneinfo = opt_value(&args, "--zoneinfo", DEFAULT_ZONEINFO);
            let etc = Path::new(&root).join("etc");
            match zoneinfo::current_timezone(Path::new(&zoneinfo), &etc) {
                Some(z) => println!("{z}"),
                None => println!("unset"),
            }
        }
        "zones" => {
            use std::io::Write;
            let zoneinfo = opt_value(&args, "--zoneinfo", DEFAULT_ZONEINFO);
            let mut out = std::io::BufWriter::new(std::io::stdout().lock());
            for z in zoneinfo::list_zones(Path::new(&zoneinfo))? {
                let _ = writeln!(out, "{z}");
            }
        }
        "path" => println!("{}", state_path().display()),
        _ => usage(),
    }
    Ok(())
}
