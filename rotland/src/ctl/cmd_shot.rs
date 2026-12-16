//! `shot`: a picture of the next frame. Plain `shot` is the engine's full picture. `small` makes it
//! 960 wide, `crop x y w h` keeps one box (window pixels); both can combine. The engine writes the
//! full frame to `ctl-<name>.raw.png`, then `finish` (a later frame) writes the cut-down `ctl-<name>.png`.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use image::imageops::FilterType;

use super::commands::Ctx;

/// Width of a `small` picture in pixels.
const SMALL_WIDTH: u32 = 960;
const USAGE: &str = "usage: shot [name] [small] [crop x y w h]";

/// What `shot` asks for.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShotOpts {
    /// Picture name (letters, digits, `_`, `-`); default `shot`.
    pub name: Option<String>,
    pub small: bool,
    /// x, y, w, h in window pixels.
    pub crop: Option<[u32; 4]>,
}

/// Reads `[name] [small] [crop x y w h]`: the name first, then `small` and `crop` in any order.
pub fn parse_shot(rest: &[&str]) -> Result<ShotOpts, String> {
    let mut opts = ShotOpts::default();
    let mut i = 0;
    if let Some(first) = rest.first().filter(|f| **f != "small" && **f != "crop") {
        opts.name = Some(first.to_string());
        i = 1;
    }
    while i < rest.len() {
        match rest[i] {
            "small" => {
                opts.small = true;
                i += 1;
            }
            "crop" => {
                let nums = rest.get(i + 1..i + 5).ok_or_else(|| USAGE.to_string())?;
                let mut b = [0u32; 4];
                for (slot, s) in b.iter_mut().zip(nums) {
                    *slot = s.parse().map_err(|_| format!("bad crop number: {s}"))?;
                }
                if b[2] == 0 || b[3] == 0 {
                    return Err("crop w and h must be above 0".to_string());
                }
                opts.crop = Some(b);
                i += 5;
            }
            _ => return Err(USAGE.to_string()),
        }
    }
    Ok(opts)
}

/// The cut-down picture waiting for its raw frame.
struct Pending {
    raw: PathBuf,
    out: PathBuf,
    opts: ShotOpts,
}

static PENDING: Mutex<Option<Pending>> = Mutex::new(None);

/// Asks the engine for the next frame; the reply is the path of the final picture.
pub fn shot(ctx: &mut Ctx, opts: ShotOpts) -> String {
    let name = opts.name.clone().unwrap_or_else(|| "shot".to_string());
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return format!("ERR shot name: letters, digits, _ or - only (got {name})");
    }
    let dir = crate::app::bug_snapshot_glue::save_dir(ctx.session);
    let _ = std::fs::create_dir_all(&dir);
    let out = dir.join(format!("ctl-{name}.png"));
    let plain = !opts.small && opts.crop.is_none();
    let engine_path = if plain {
        out.clone()
    } else {
        let raw = dir.join(format!("ctl-{name}.raw.png"));
        let _ = std::fs::remove_file(&raw);
        raw
    };
    if let Ok(mut guard) = PENDING.lock() {
        *guard = (!plain).then(|| Pending { raw: engine_path.clone(), out: out.clone(), opts });
    }
    ctx.session.snapshot_picture = Some(engine_path);
    format!("OK shot {}", out.display())
}

/// Once per frame, before the commands: cuts the waiting picture once its raw frame is on disk.
pub fn finish() {
    let Ok(mut guard) = PENDING.lock() else { return };
    if !guard.as_ref().is_some_and(|p| p.raw.exists()) {
        return;
    }
    let Some(p) = guard.take() else { return };
    match cut(&p.raw, &p.out, &p.opts) {
        Ok(()) => println!("ROTLAND SHOT {}", p.out.display()),
        Err(e) => eprintln!("ROTLAND SHOT FAILED {}: {e}", p.out.display()),
    }
    let _ = std::fs::remove_file(&p.raw);
    let _ = std::fs::remove_file(p.raw.with_extension("json"));
}

/// Crops first, then shrinks to `SMALL_WIDTH` (height keeps the ratio).
fn cut(raw: &Path, out: &Path, opts: &ShotOpts) -> Result<(), String> {
    let mut img = image::open(raw).map_err(|e| e.to_string())?;
    if let Some([x, y, w, h]) = opts.crop {
        let (iw, ih) = (img.width(), img.height());
        if x >= iw || y >= ih {
            return Err(format!("crop starts outside the {iw}x{ih} picture"));
        }
        img = img.crop_imm(x, y, w.min(iw - x), h.min(ih - y));
    }
    if opts.small {
        let height = (img.height() as u64 * SMALL_WIDTH as u64 / img.width() as u64).max(1) as u32;
        img = img.resize_exact(SMALL_WIDTH, height, FilterType::Triangle);
    }
    img.save(out).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_name_small_and_crop() {
        assert_eq!(parse_shot(&[]), Ok(ShotOpts::default()));
        assert_eq!(parse_shot(&["door"]).unwrap().name.as_deref(), Some("door"));
        let s = parse_shot(&["door", "small"]).unwrap();
        assert!(s.small && s.crop.is_none());
        let c = parse_shot(&["crop", "10", "20", "300", "400"]).unwrap();
        assert_eq!(c.name, None);
        assert_eq!(c.crop, Some([10, 20, 300, 400]));
        let both = parse_shot(&["a", "crop", "1", "2", "3", "4", "small"]).unwrap();
        assert!(both.small && both.crop == Some([1, 2, 3, 4]) && both.name.as_deref() == Some("a"));
        assert!(parse_shot(&["crop", "1", "2", "3"]).is_err());
        assert!(parse_shot(&["crop", "1", "2", "x", "4"]).is_err());
        assert!(parse_shot(&["crop", "1", "2", "0", "4"]).is_err());
        assert!(parse_shot(&["door", "big"]).is_err());
    }
}
