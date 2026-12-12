//! "Save as image…" on Your year: the year's squares as a PNG to keep or
//! share, with the months above, a title, the stories, days and longest
//! streak, and the legend. Its menu picks wide or square (1080 × 1080, for
//! social posts) and the app's colours, light or dark; the choices are
//! remembered. The text uses a small pixel font (see `util::pixel_font`);
//! the Save dialog says where.

use std::path::PathBuf;

use gpui_kit::component::WindowExt as _;
use gpui_kit::{App, Hsla, Rgba, Window};

use crate::state::flags;
use crate::state::reading_year::{self, WEEKS, Year};
use crate::theme::Palette;
use crate::util::pixel_font;

/// A square's side and the gap after it, in pixels, wide.
const CELL: u32 = 22;
const STEP: u32 = 28;
const MARGIN: u32 = 48;
const GRID_TOP: u32 = 130;
/// The square image's side, and its grid's distance below the title.
const SQUARE: u32 = 1080;
const SQUARE_GRID: u32 = 260;

/// Where things go: square sizes, the grid's left edge and the title's top.
struct Layout {
    cell: u32,
    step: u32,
    left: u32,
    top: u32,
    width: u32,
    height: u32,
}

impl Layout {
    fn of(square: bool) -> Self {
        let wide = MARGIN * 2 + WEEKS as u32 * STEP - (STEP - CELL);
        if !square {
            return Self { cell: CELL, step: STEP, left: MARGIN, top: MARGIN, width: wide, height: GRID_TOP + 7 * STEP + 90 };
        }
        let (cell, step) = (15, 19);
        let grid = WEEKS as u32 * step - (step - cell);
        let tall = SQUARE_GRID + 7 * step + 46;
        Self { cell, step, left: (SQUARE - grid) / 2, top: (SQUARE - tall) / 2, width: SQUARE, height: SQUARE }
    }
}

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

/// The year as PNG bytes, wide or square.
pub fn png(year: &Year, p: &Palette, square: bool) -> Result<Vec<u8>, png::EncodingError> {
    let Layout { cell, step, left, top, width, height } = Layout::of(square);
    let grid_top = top + if square { SQUARE_GRID } else { GRID_TOP - MARGIN };
    let mut canvas = Canvas::new(width, height, p.surface);
    canvas.text("MY YEAR ON HACKER NEWS", left, top, if square { 6 } else { 4 }, p.text);
    if square {
        // Big totals, three abreast, where the wide image has one line.
        let totals = [(year.stories, "STORIES"), (year.days_read, "DAYS READ"), (year.longest, "LONGEST STREAK")];
        for (ix, (n, label)) in totals.into_iter().enumerate() {
            let x = left + ix as u32 * (width - 2 * left) / 3;
            canvas.text(&n.to_string(), x, top + 80, 12, p.ember);
            canvas.text(label, x, top + 180, 3, p.muted);
        }
    } else {
        let said = format!("{} STORIES ON {} DAYS · LONGEST STREAK {} DAYS", year.stories, year.days_read, year.longest);
        canvas.text(&said, left, top + 34, 3, p.muted);
    }
    for week in 0..WEEKS {
        let x = left + week as u32 * step;
        let (first, before) = (year.date(week, 0), week.checked_sub(1).and_then(|w| year.date(w, 0)));
        if let Some(day) = first.filter(|d| before.is_none_or(|b| b.month() != d.month())) {
            canvas.text(&day.strftime("%b").to_string(), x, grid_top - 20, 2, p.subtle);
        }
        for (day, n) in year.weeks[week].iter().enumerate() {
            let Some(n) = n else { continue };
            canvas.rect(x, grid_top + day as u32 * step, cell, cell, super::calendar::shade(reading_year::level(*n), p));
        }
    }
    let legend = grid_top + 7 * step + 24;
    canvas.text("LESS", left, legend + 4, 3, p.subtle);
    for level in 0..=4u8 {
        canvas.rect(left + 60 + u32::from(level) * step, legend, cell, cell, super::calendar::shade(level, p));
    }
    canvas.text("MORE", left + 60 + 5 * step + 6, legend + 4, 3, p.subtle);
    let brand = "HACKERNEWT";
    canvas.text(brand, width - left - pixel_font::width(brand, 3), legend + 4, 3, p.ember);
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header()?.write_image_data(&canvas.rgba)?;
    }
    Ok(out)
}

/// The colours picked: the app's, or light or dark.
fn palette(cx: &App) -> Palette {
    match (flags::get(flags::YEAR_LIGHT, false, cx), flags::get(flags::YEAR_DARK, false, cx)) {
        (true, _) => Palette::light(),
        (_, true) => Palette::dark(),
        _ => *Palette::get(cx),
    }
}

/// Draw this year now and ask where to save it.
pub(super) fn save(window: &mut Window, cx: &mut App) {
    let bytes = png(&super::calendar::year(cx), &palette(cx), flags::get(flags::YEAR_SQUARE, false, cx));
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
        let size = |square| {
            let bytes = super::png(&year, &crate::theme::Palette::dark(), square).expect("png");
            let info = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().expect("decodes").info().clone();
            (info.width, info.height)
        };
        assert_eq!(size(false), (super::MARGIN * 2 + 53 * super::STEP - 6, super::GRID_TOP + 7 * super::STEP + 90));
        assert_eq!(size(true), (super::SQUARE, super::SQUARE));
    }
}
