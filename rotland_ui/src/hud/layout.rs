//! HUD panel rectangles of the current frame, for the rotctl `ui` command (F3-HUD).
//! The draw code notes each panel it puts on screen; `ui` reads them back and reports overlaps.

use std::sync::Mutex;

use engine::egui::Rect;

/// One HUD panel: a short name and where it was drawn this frame.
#[derive(Debug, Clone, Copy)]
pub struct PanelRect {
    pub name: &'static str,
    pub rect: Rect,
}

static PANELS: Mutex<Vec<PanelRect>> = Mutex::new(Vec::new());
static SCREEN: Mutex<Option<Rect>> = Mutex::new(None);

/// Clears the list at the start of the HUD draw and stores the screen rectangle.
pub fn begin_frame(screen: Rect) {
    if let Ok(mut list) = PANELS.lock() {
        list.clear();
    }
    if let Ok(mut s) = SCREEN.lock() {
        *s = Some(screen);
    }
}

/// Notes one panel drawn this frame.
pub fn note(name: &'static str, rect: Rect) {
    if let Ok(mut list) = PANELS.lock() {
        list.push(PanelRect { name, rect });
    }
}

/// The panels noted this frame (a copy).
pub fn panels() -> Vec<PanelRect> {
    PANELS.lock().map(|l| l.clone()).unwrap_or_default()
}

/// The screen rectangle of the last HUD frame, if any frame ran.
pub fn screen() -> Option<Rect> {
    SCREEN.lock().ok().and_then(|s| *s)
}

/// Pairs of panel names whose rectangles overlap (a touching edge does not count).
pub fn overlaps(list: &[PanelRect]) -> Vec<(&'static str, &'static str)> {
    let mut out = Vec::new();
    for (i, a) in list.iter().enumerate() {
        for b in &list[i + 1..] {
            if a.rect.intersect(b.rect).is_positive() {
                out.push((a.name, b.name));
            }
        }
    }
    out
}

/// Names of panels that stick out of the screen.
pub fn off_screen(list: &[PanelRect], screen: Rect) -> Vec<&'static str> {
    list.iter()
        .filter(|p| p.rect.min.x < screen.min.x - 0.5
            || p.rect.min.y < screen.min.y - 0.5
            || p.rect.max.x > screen.max.x + 0.5
            || p.rect.max.y > screen.max.y + 0.5)
        .map(|p| p.name)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::egui::{pos2, vec2};

    #[test]
    fn overlaps_and_off_screen() {
        let r = |x: f32, y: f32| Rect::from_min_size(pos2(x, y), vec2(10.0, 10.0));
        let list = [
            PanelRect { name: "a", rect: r(0.0, 0.0) },
            PanelRect { name: "b", rect: r(5.0, 5.0) },
            PanelRect { name: "c", rect: r(10.0, 0.0) },
            PanelRect { name: "d", rect: r(95.0, 95.0) },
        ];
        assert_eq!(overlaps(&list), vec![("a", "b"), ("b", "c")]); // a and c only touch
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 100.0));
        assert_eq!(off_screen(&list, screen), vec!["d"]);
    }
}
