//! Picture checks (R71): pixel difference against a golden picture, and the green-ground share.
//! The maths is pure over RGBA bytes; only `load` touches a file.

use std::path::Path;

/// An RGBA picture, row by row, top row first.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Part of a picture as fractions of its width and height: `[x0, y0, x1, y1]`, 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Region(pub [f32; 4]);

impl Picture {
    /// Checks that the byte count matches the size.
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Result<Self, String> {
        let want = width as usize * height as usize * 4;
        if rgba.len() != want {
            return Err(format!("picture {width}x{height} needs {want} bytes, got {}", rgba.len()));
        }
        Ok(Self { width, height, rgba })
    }

    /// The red, green and blue of one pixel.
    pub fn rgb(&self, x: u32, y: u32) -> [u8; 3] {
        let i = (y as usize * self.width as usize + x as usize) * 4;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2]]
    }
}

/// Reads a PNG (or any picture `image` can read) as RGBA.
pub fn load(path: &Path) -> Result<Picture, String> {
    let img = image::open(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?.to_rgba8();
    let (w, h) = img.dimensions();
    Picture::new(w, h, img.into_raw())
}

/// How many pixels differ, and by how much.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Diff {
    /// Pixels where some channel differs by more than the tolerance.
    pub changed: usize,
    pub total: usize,
    /// The largest difference in any channel of any pixel.
    pub max_delta: u8,
}

impl Diff {
    /// Share of pixels that changed, 0 to 1.
    pub fn fraction(&self) -> f32 {
        if self.total == 0 { 0.0 } else { self.changed as f32 / self.total as f32 }
    }
}

/// Compares two pictures. A pixel counts as changed when a channel differs by more than `tolerance`.
pub fn diff(golden: &Picture, new: &Picture, tolerance: u8) -> Result<Diff, String> {
    if golden.width != new.width || golden.height != new.height {
        return Err(format!(
            "size differs: golden {}x{}, new {}x{}",
            golden.width, golden.height, new.width, new.height
        ));
    }
    let mut out = Diff { changed: 0, total: golden.width as usize * golden.height as usize, max_delta: 0 };
    for (a, b) in golden.rgba.as_chunks::<4>().0.iter().zip(new.rgba.as_chunks::<4>().0.iter()) {
        let mut worst = 0u8;
        for c in 0..3 {
            worst = worst.max(a[c].abs_diff(b[c]));
        }
        out.max_delta = out.max_delta.max(worst);
        if worst > tolerance {
            out.changed += 1;
        }
    }
    Ok(out)
}

/// Share of sampled pixels in `region` where green is the strongest channel (grass, ground).
/// `step` samples every n-th pixel in each direction (at least 1).
pub fn green_share(pic: &Picture, region: Region, step: u32) -> f32 {
    let [fx0, fy0, fx1, fy1] = region.0;
    let x0 = (fx0.clamp(0.0, 1.0) * pic.width as f32) as u32;
    let x1 = ((fx1.clamp(0.0, 1.0) * pic.width as f32) as u32).min(pic.width);
    let y0 = (fy0.clamp(0.0, 1.0) * pic.height as f32) as u32;
    let y1 = ((fy1.clamp(0.0, 1.0) * pic.height as f32) as u32).min(pic.height);
    let step = step.max(1) as usize;
    let (mut green, mut total) = (0usize, 0usize);
    for y in (y0..y1).step_by(step) {
        for x in (x0..x1).step_by(step) {
            let [r, g, b] = pic.rgb(x, y);
            total += 1;
            if g >= r && g >= b {
                green += 1;
            }
        }
    }
    if total == 0 { 0.0 } else { green as f32 / total as f32 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(w: u32, h: u32, rgb: [u8; 3]) -> Picture {
        let rgba = (0..w * h).flat_map(|_| [rgb[0], rgb[1], rgb[2], 255]).collect();
        Picture::new(w, h, rgba).expect("sized")
    }

    #[test]
    fn new_refuses_a_wrong_byte_count() {
        assert!(Picture::new(2, 2, vec![0; 15]).is_err());
        assert!(Picture::new(2, 2, vec![0; 16]).is_ok());
    }

    #[test]
    fn identical_pictures_have_no_difference() {
        let a = solid(8, 6, [10, 200, 30]);
        let d = diff(&a, &a.clone(), 0).expect("same size");
        assert_eq!((d.changed, d.max_delta), (0, 0));
        assert_eq!(d.total, 48);
    }

    #[test]
    fn tolerance_hides_small_noise_but_not_big_changes() {
        let a = solid(10, 10, [100, 100, 100]);
        let mut b = a.clone();
        b.rgba[0] = 103; // 3 off in one pixel
        for i in 0..10 {
            b.rgba[i * 4 * 10 + 1] = 180; // one pixel per row, 80 off
        }
        let d = diff(&a, &b, 4).expect("same size");
        assert_eq!(d.changed, 10);
        assert_eq!(d.max_delta, 80);
        assert!((d.fraction() - 0.10).abs() < 1e-6);
        assert_eq!(diff(&a, &b, 100).expect("same size").changed, 0);
    }

    #[test]
    fn different_sizes_are_an_error() {
        assert!(diff(&solid(4, 4, [0; 3]), &solid(4, 5, [0; 3]), 0).is_err());
    }

    #[test]
    fn green_grass_passes_and_purple_ground_does_not() {
        let region = Region([0.0, 0.5, 1.0, 1.0]);
        assert_eq!(green_share(&solid(20, 20, [90, 160, 60]), region, 2), 1.0);
        assert_eq!(green_share(&solid(20, 20, [150, 60, 170]), region, 2), 0.0);
    }

    #[test]
    fn only_the_region_is_sampled() {
        // top half purple, bottom half green: the bottom region is all green
        let mut pic = solid(10, 10, [150, 60, 170]);
        for y in 5..10 {
            for x in 0..10 {
                let i = (y * 10 + x) * 4;
                pic.rgba[i..i + 3].copy_from_slice(&[80, 170, 70]);
            }
        }
        assert_eq!(green_share(&pic, Region([0.0, 0.5, 1.0, 1.0]), 1), 1.0);
        assert_eq!(green_share(&pic, Region([0.0, 0.0, 1.0, 0.5]), 1), 0.0);
    }
}
