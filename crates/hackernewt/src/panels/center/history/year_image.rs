//! "Save as image…" on Your year: the year's squares as a PNG to keep or
//! share, drawn in the theme's colours with the months above, a title,
//! the stories, days and longest streak, and the legend. The text uses a
//! small pixel font (see `util::pixel_font`); the Save dialog says where.

use std::path::PathBuf;

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Hsla, Rgba, Window};

use crate::state::reading_year::{self, WEEKS, Year};
use crate::theme::Palette;
use crate::util::pixel_font;

/// A square's side and the gap after it, in pixels.
const CELL: u32 = 22;
const STEP: u32 = 28;
const MARGIN: u32 = 48;
const GRID_TOP: u32 = 130;

struct Canvas {
    width: u32,
    rgba: Vec<u8>,
    bg: Rgba,
}

impl Canvas {
    fn new(width: u32, height: u32, bg: Hsla) -> Self {
        let bg = Rgba::from(bg);
        let px = [bg.r, bg.g, bg.b, 1.].map(|c| (c * 255.).round() as u8);
        Self { width, rgba: px.repeat((width * height) as usize), bg }
    }

    /// Fill a rectangle with `color`, its alpha blended over the background.
    fn rect(&mut self, x: u32, y: u32, w: u32, h: u32, color: Hsla) {
        let c = Rgba::from(color);
        let mix = |fg: f32, bg: f32| ((fg * c.a + bg * (1. - c.a)) * 255.).round() as u8;
        let px = [mix(c.r, self.bg.r), mix(c.g, self.bg.g), mix(c.b, self.bg.b), 255];
        let height = self.rgba.len() as u32 / 4 / self.width;
        for row in y..(y + h).min(height) {
            for col in x..(x + w).min(self.width) {
                let at = ((row * self.width + col) * 4) as usize;
                self.rgba[at..at + 4].copy_from_slice(&px);
            }
        }
    }

    fn text(&mut self, text: &str, x: u32, y: u32, px: u32, color: Hsla) {
        pixel_font::draw(text, x, y, px, |x, y, s| self.rect(x, y, s, s, color));
    }
}

/// The year as PNG bytes.
pub fn png(year: &Year, p: &Palette) -> Result<Vec<u8>, png::EncodingError> {
    let width = MARGIN * 2 + WEEKS as u32 * STEP - (STEP - CELL);
    let height = GRID_TOP + 7 * STEP + 90;
    let mut canvas = Canvas::new(width, height, p.surface);
    canvas.text("MY YEAR ON HACKER NEWS", MARGIN, MARGIN, 4, p.text);
    let said = format!("{} STORIES ON {} DAYS · LONGEST STREAK {} DAYS", year.stories, year.days_read, year.longest);
    canvas.text(&said, MARGIN, MARGIN + 34, 3, p.muted);
    for week in 0..WEEKS {
        let x = MARGIN + week as u32 * STEP;
        let (first, before) = (year.date(week, 0), week.checked_sub(1).and_then(|w| year.date(w, 0)));
        if let Some(day) = first.filter(|d| before.is_none_or(|b| b.month() != d.month())) {
            canvas.text(&day.strftime("%b").to_string(), x, GRID_TOP - 20, 2, p.subtle);
        }
        for (day, n) in year.weeks[week].iter().enumerate() {
            let Some(n) = n else { continue };
            canvas.rect(x, GRID_TOP + day as u32 * STEP, CELL, CELL, super::calendar::shade(reading_year::level(*n), p));
        }
    }
    let legend = GRID_TOP + 7 * STEP + 24;
    canvas.text("LESS", MARGIN, legend + 4, 3, p.subtle);
    for level in 0..=4u8 {
        canvas.rect(MARGIN + 60 + u32::from(level) * STEP, legend, CELL, CELL, super::calendar::shade(level, p));
    }
    canvas.text("MORE", MARGIN + 60 + 5 * STEP + 6, legend + 4, 3, p.subtle);
    let brand = "HACKERNEWT";
    canvas.text(brand, width - MARGIN - pixel_font::width(brand, 3), legend + 4, 3, p.ember);
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header()?.write_image_data(&canvas.rgba)?;
    }
    Ok(out)
}

/// Draw this year now and ask where to save it.
pub(super) fn save(window: &mut Window, cx: &mut App) {
    let bytes = png(&super::calendar::year(cx), Palette::get(cx));
    let day = crate::util::time::day(hn_cache::now());
    let home = std::env::home_dir().unwrap_or_default();
    let dir: PathBuf = Some(home.join("Pictures")).filter(|d| d.is_dir()).unwrap_or(home);
    let picked = cx.prompt_for_new_path(&dir, Some(&format!("My year on Hacker News {day}.png")));
    let handle = window.window_handle();
    cx.spawn(async move |cx| {
        let Ok(Ok(Some(path))) = picked.await else { return };
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let said = match bytes.map_err(|e| e.to_string()).and_then(|b| std::fs::write(&path, b).map_err(|e| e.to_string())) {
            Ok(()) => format!("Saved your year as {name}"),
            Err(err) => format!("Could not save {name}: {err}"),
        };
        let _ = handle.update(cx, |_, window, cx| window.push_notification(said, cx));
    })
    .detach();
}

#[cfg(test)]
mod tests {
    #[test]
    fn makes_a_png_of_the_whole_grid() {
        let year = crate::state::reading_year::of(&[1_796_904_000, 1_796_990_400], 1_797_076_800, &jiff::tz::TimeZone::UTC, false);
        let bytes = super::png(&year, &crate::theme::Palette::dark()).expect("png");
        let info = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().expect("decodes").info().clone();
        assert_eq!((info.width, info.height), (super::MARGIN * 2 + 53 * super::STEP - 6, super::GRID_TOP + 7 * super::STEP + 90));
    }
}
