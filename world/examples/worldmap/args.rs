//! Command-line arguments for the world map example.

use std::path::PathBuf;

const DEFAULT_SEED: i32 = 42; // new: DECISIONS 2026-11-25
const DEFAULT_SIZE_M: f32 = 12_000.0; // new: DECISIONS 2026-11-25
const DEFAULT_PX: usize = 1200; // new: DECISIONS 2026-11-25
const DEFAULT_OUT: &str = "/tmp/worldmap.png";

pub(crate) struct Args {
    pub(crate) seed: i32,
    pub(crate) size_m: f32,
    pub(crate) px: usize,
    pub(crate) out: PathBuf,
}

pub(crate) fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        seed: DEFAULT_SEED,
        size_m: DEFAULT_SIZE_M,
        px: DEFAULT_PX,
        out: PathBuf::from(DEFAULT_OUT),
    };
    let mut raw = std::env::args().skip(1);
    while let Some(arg) = raw.next() {
        if let Some(v) = arg.strip_prefix("--seed=") {
            args.seed = v.parse().map_err(|_| format!("invalid --seed: {v}"))?;
        } else if arg == "--seed" {
            let v = raw.next().ok_or("--seed requires a value")?;
            args.seed = v.parse().map_err(|_| format!("invalid --seed: {v}"))?;
        } else if let Some(v) = arg.strip_prefix("--size=") {
            args.size_m = v.parse().map_err(|_| format!("invalid --size: {v}"))?;
        } else if arg == "--size" {
            let v = raw.next().ok_or("--size requires a value")?;
            args.size_m = v.parse().map_err(|_| format!("invalid --size: {v}"))?;
        } else if let Some(v) = arg.strip_prefix("--px=") {
            args.px = v.parse().map_err(|_| format!("invalid --px: {v}"))?;
        } else if arg == "--px" {
            let v = raw.next().ok_or("--px requires a value")?;
            args.px = v.parse().map_err(|_| format!("invalid --px: {v}"))?;
        } else if let Some(v) = arg.strip_prefix("--out=") {
            args.out = PathBuf::from(v);
        } else if arg == "--out" {
            let v = raw.next().ok_or("--out requires a value")?;
            args.out = PathBuf::from(v);
        } else if arg == "-h" || arg == "--help" {
            println!(
                "Usage: worldmap [--seed=42] [--size=12000] [--px=1200] [--out=/tmp/worldmap.png]"
            );
            std::process::exit(0);
        } else {
            return Err(format!("unknown argument: {arg}"));
        }
    }
    if args.px == 0 || !args.size_m.is_finite() || args.size_m <= 0.0 {
        return Err("--px and --size must be positive".to_string());
    }
    Ok(args)
}
