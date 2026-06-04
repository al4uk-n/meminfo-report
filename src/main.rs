use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use meminfo_core::meminfo::MemInfo;
use meminfo_core::pressure_status;

const DEFAULT_WARN: f64 = 90.0;
const DEFAULT_CRIT: f64 = 95.0;
const DEFAULT_PATH: &str = "/proc/meminfo";

struct Options {
    warn: f64,
    crit: f64,
    path: PathBuf,
    quiet: bool,
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(code) => ExitCode::from(code as u8),
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(4)
        }
    }
}

fn run(args: &[String]) -> Result<i32, String> {
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        print_usage();
        return Ok(0);
    }
    let options = parse_args(args)?;
    let info = MemInfo::from_path(&options.path)?;
    let used = info.used_percent();
    let status = pressure_status(used, options.warn, options.crit);
    if !options.quiet {
        println!(
            "memory used: {:.1}% (warn {:.0}%, crit {:.0}%)",
            used, options.warn, options.crit
        );
        println!(
            "total: {} kB, available: {} kB, used: {} kB",
            info.total_kb(),
            info.available_kb(),
            info.used_kb()
        );
    }
    Ok(status)
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut warn = DEFAULT_WARN;
    let mut crit = DEFAULT_CRIT;
    let mut path = PathBuf::from(DEFAULT_PATH);
    let mut quiet = false;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--warn" => {
                index += 1;
                warn = parse_percent(args.get(index), "--warn")?;
            }
            "--crit" => {
                index += 1;
                crit = parse_percent(args.get(index), "--crit")?;
            }
            "--meminfo" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| "--meminfo requires a path".to_string())?;
                path = PathBuf::from(value.as_str());
            }
            "--quiet" => quiet = true,
            other if other.starts_with('-') => {
                return Err(format!("unknown option '{other}'"));
            }
            other => return Err(format!("unexpected argument '{other}'")),
        }
        index += 1;
    }
    if warn > crit {
        return Err("--warn must not exceed --crit".to_string());
    }
    Ok(Options {
        warn,
        crit,
        path,
        quiet,
    })
}

fn parse_percent(value: Option<&String>, flag: &str) -> Result<f64, String> {
    let raw = value.ok_or_else(|| format!("{flag} requires a value"))?;
    let parsed: f64 = raw
        .parse()
        .map_err(|_| format!("{flag} expects a number, got '{raw}'"))?;
    if !(0.0..=100.0).contains(&parsed) {
        return Err(format!("{flag} must be between 0 and 100"));
    }
    Ok(parsed)
}

fn print_usage() {
    println!("meminfo - report memory pressure from /proc/meminfo");
    println!();
    println!("Usage:");
    println!("  meminfo [--warn PERCENT] [--crit PERCENT] [--meminfo PATH] [--quiet]");
    println!();
    println!("Options:");
    println!("  --warn PERCENT    warning threshold, default 90");
    println!("  --crit PERCENT    critical threshold, default 95");
    println!("  --meminfo PATH    alternate meminfo file, default /proc/meminfo");
    println!("  --quiet           print nothing, use exit code only");
    println!("  -h, --help        show this help");
    println!();
    println!("Exit codes:");
    println!("  0 below warning");
    println!("  1 warning threshold reached");
    println!("  2 critical threshold reached");
    println!("  3 input read or parse error");
    println!("  4 usage error");
}
