use sigmaos_settings_manager::{Setting, SettingSchema, SettingValue, SettingsManager};
use std::path::PathBuf;
use std::process;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/settings-manager.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/settings-manager.json"))
}

fn parse_value(s: &str, typ: &str) -> SettingValue {
    match typ {
        "string" => SettingValue::String(s.to_string()),
        "int" => SettingValue::Int(s.parse().unwrap_or(0)),
        "float" => SettingValue::Float(s.parse().unwrap_or(0.0)),
        "bool" => SettingValue::Bool(s == "true" || s == "1"),
        "array" => SettingValue::Array(s.split(',').map(|x| x.trim().to_string()).collect()),
        _ => SettingValue::String(s.to_string()),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands:");
        eprintln!("  register <key> <group> <type> <value>");
        eprintln!("  remove <key>");
        eprintln!("  list");
        eprintln!("  get <key>");
        eprintln!("  set <key> <value>");
        eprintln!("  reset <key>");
        eprintln!("  group <group>             List by group");
        eprintln!("  groups                    List groups");
        eprintln!("  readonly <key> [true|false]");
        eprintln!("  path                      Show state path");
        process::exit(1);
    }

    let mut mgr = SettingsManager::new(state_path())?;

    match args[1].as_str() {
        "register" => {
            if args.len() < 6 {
                eprintln!("Usage: {} register <key> <group> <type> <value>", args[0]);
                process::exit(1);
            }
            let schema = SettingSchema {
                value_type: args[4].clone(),
                required: true,
                default: None,
                allowed_values: None,
                min: None,
                max: None,
                description: String::new(),
            };
            let value = parse_value(&args[5], &args[4]);
            let setting = Setting::new(args[2].clone(), args[3].clone(), value, schema)?;
            mgr.register(setting)?;
            mgr.save()?;
            println!("Setting registered");
        }
        "remove" => {
            if args.len() < 3 {
                eprintln!("Usage: {} remove <key>", args[0]);
                process::exit(1);
            }
            mgr.remove(&args[2])?;
            mgr.save()?;
            println!("Setting removed");
        }
        "list" => {
            for s in mgr.list() {
                println!(
                    "{} {} = {:?} [{}]",
                    s.key,
                    s.group,
                    s.value,
                    if s.read_only { "readonly" } else { "rw" }
                );
            }
        }
        "get" => {
            if args.len() < 3 {
                eprintln!("Usage: {} get <key>", args[0]);
                process::exit(1);
            }
            match mgr.get(&args[2]) {
                Some(s) => println!("{}", serde_json::to_string_pretty(s)?),
                None => {
                    eprintln!("Key not found");
                    process::exit(1);
                }
            }
        }
        "set" => {
            if args.len() < 4 {
                eprintln!("Usage: {} set <key> <value>", args[0]);
                process::exit(1);
            }
            let s = mgr.get(&args[2]).ok_or("Key not found")?;
            let value = parse_value(&args[3], &s.schema.value_type);
            mgr.set(&args[2], value)?;
            mgr.save()?;
            println!("Setting updated");
        }
        "reset" => {
            if args.len() < 3 {
                eprintln!("Usage: {} reset <key>", args[0]);
                process::exit(1);
            }
            mgr.reset(&args[2])?;
            mgr.save()?;
            println!("Setting reset to default");
        }
        "group" => {
            if args.len() < 3 {
                eprintln!("Usage: {} group <group>", args[0]);
                process::exit(1);
            }
            for s in mgr.by_group(&args[2]) {
                println!("{} = {:?}", s.key, s.value);
            }
        }
        "groups" => {
            for g in mgr.groups() {
                println!("{}", g);
            }
        }
        "readonly" => {
            if args.len() < 3 {
                eprintln!("Usage: {} readonly <key> [true|false]", args[0]);
                process::exit(1);
            }
            let ro = args.get(3).map(|s| s == "true").unwrap_or(true);
            mgr.set_read_only(&args[2], ro)?;
            mgr.save()?;
            println!("Setting {}", if ro { "read-only" } else { "writable" });
        }
        "path" => println!("{}", state_path().display()),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    }
    Ok(())
}
