//! Drawing a banner's pattern: stripes, dots, rings, waves, peaks or
//! crosses, placed by a small generator seeded from the name.

use gpui_kit::{BorderStyle, Bounds, Hsla, PathBuilder, Pixels, Point, Window, point, px, quad};

use super::{Look, Pattern};

/// Small xorshift for where the pattern's shapes go.
struct Rng(u64);

impl Rng {
    fn unit(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % 10_000) as f32 / 10_000.
    }

    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }
}

fn fill(points: &[Point<Pixels>], ink: Hsla, window: &mut Window) {
    let mut path = PathBuilder::fill();
    path.add_polygon(points, true);
    if let Ok(path) = path.build() {
        window.paint_path(path, ink);
    }
}

fn circle(center: Point<Pixels>, r: f32, ink: Hsla, ring: bool, window: &mut Window) {
    let bounds = Bounds::new(point(center.x - px(r), center.y - px(r)), gpui_kit::size(px(2. * r), px(2. * r)));
    let (bg, border, width) = if ring {
        (gpui_kit::transparent_black(), ink, 1.5)
    } else {
        (ink, gpui_kit::transparent_black(), 0.)
    };
    window.paint_quad(quad(bounds, px(r), bg, px(width), border, BorderStyle::Solid));
}

pub(super) fn paint(look: Look, ink: Hsla, b: Bounds<Pixels>, window: &mut Window) {
    let (x0, y0) = (f32::from(b.origin.x), f32::from(b.origin.y));
    let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
    let at = |x: f32, y: f32| point(px(x0 + x), px(y0 + y));
    let mut rng = Rng(look.seed);
    match look.pattern {
        Pattern::Stripes => {
            let step = rng.range(16., 30.);
            let band = step * rng.range(0.3, 0.5);
            let mut x = -h;
            while x < w {
                fill(&[at(x, 0.), at(x + band, 0.), at(x + band + h, h), at(x + h, h)], ink, window);
                x += step;
            }
        }
        Pattern::Dots => {
            let step = rng.range(14., 22.);
            let r = rng.range(1.6, 3.);
            for (row, y) in (0..).map(|i| (i, step * 0.5 + i as f32 * step)).take_while(|(_, y)| *y < h + step) {
                let shift = if row % 2 == 0 { 0. } else { step / 2. };
                let mut x = shift;
                while x < w + step {
                    circle(at(x, y), r, ink, false, window);
                    x += step;
                }
            }
        }
        Pattern::Rings => {
            for _ in 0..3 {
                let center = at(rng.range(0., w), rng.range(0., h));
                let gap = rng.range(12., 20.);
                for ring in 1..=10 {
                    circle(center, ring as f32 * gap, ink, true, window);
                }
            }
        }
        Pattern::Waves => {
            let (gap, amp, len) = (rng.range(12., 18.), rng.range(4., 9.), rng.range(70., 130.));
            let mut y = gap / 2.;
            while y < h + amp {
                let mut path = PathBuilder::stroke(px(1.5));
                path.move_to(at(-len, y));
                let mut x = -len;
                while x < w + len {
                    path.curve_to(at(x + len / 2., y), at(x + len / 4., y - amp));
                    path.curve_to(at(x + len, y), at(x + 3. * len / 4., y + amp));
                    x += len;
                }
                if let Ok(path) = path.build() {
                    window.paint_path(path, ink);
                }
                y += gap;
            }
        }
        Pattern::Peaks => {
            // Three ranges, each lower and nearer, drawn over one another.
            for layer in 0..3 {
                let base = h * (0.35 + 0.2 * layer as f32);
                let mut points = vec![at(0., h)];
                let mut x = 0.;
                while x < w {
                    points.push(at(x, base - rng.range(0., h * 0.3)));
                    x += rng.range(40., 90.);
                }
                points.extend([at(w, base), at(w, h)]);
                fill(&points, ink, window);
            }
        }
        Pattern::Crosses => {
            let step = rng.range(20., 30.);
            let (arm, t) = (step * 0.18, 1.5);
            let mut y = step / 2.;
            while y < h + step {
                let mut x = step / 2.;
                while x < w + step {
                    window.paint_quad(gpui_kit::fill(Bounds::new(at(x - arm, y - t / 2.), gpui_kit::size(px(2. * arm), px(t))), ink));
                    window.paint_quad(gpui_kit::fill(Bounds::new(at(x - t / 2., y - arm), gpui_kit::size(px(t), px(2. * arm))), ink));
                    x += step;
                }
                y += step;
            }
        }
    }
}
