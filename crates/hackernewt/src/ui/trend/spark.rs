//! Drawing one line of a [`super::Trend`]: a soft area, the line itself
//! (dashed where it is a guess) and a dot at the latest value.

use gpui_kit::prelude::*;
use gpui_kit::{App, BorderStyle, Bounds, Hsla, PathBuilder, Pixels, Point, Window, canvas, div, point, px, quad};

use super::model::Series;
use crate::theme::gradient;

#[derive(IntoElement)]
pub struct Spark {
    series: Series,
    /// Time span drawn, left to right.
    span: (i64, i64),
    /// Up to here the line is a guess.
    guessed_until: i64,
    color: Hsla,
    width: Option<f32>,
    height: f32,
    stroke: f32,
    /// Scale from the lowest value instead of zero (for karma, which
    /// changes little against its size).
    zoomed: bool,
}

impl Spark {
    pub fn new(series: Series, span: (i64, i64), guessed_until: i64, color: Hsla) -> Self {
        Self { series, span, guessed_until, color, width: None, height: 18., stroke: 1.5, zoomed: false }
    }

    /// Fixed size; without a width it fills its parent's.
    pub fn size(mut self, width: Option<f32>, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    /// Draw the range between the lowest and highest values.
    pub fn zoomed(mut self) -> Self {
        self.zoomed = true;
        self
    }

    pub fn stroke(mut self, stroke: f32) -> Self {
        self.stroke = stroke;
        self
    }
}

impl RenderOnce for Spark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Spark { series, span, guessed_until, color, width, height, stroke, zoomed } = self;
        let paint = move |bounds: Bounds<Pixels>, _: (), window: &mut Window, _: &mut App| draw(&series, span, guessed_until, color, (stroke, zoomed), bounds, window);
        div()
            .h(px(height))
            .flex_none()
            .map(|el| match width {
                Some(w) => el.w(px(w)),
                None => el.w_full(),
            })
            .child(canvas(|_, _, _| {}, paint).size_full())
    }
}

fn line(points: &[Point<Pixels>], width: f32, dashed: bool, ink: Hsla, window: &mut Window) {
    if points.len() < 2 {
        return;
    }
    let mut path = PathBuilder::stroke(px(width));
    if dashed {
        path = path.dash_array(&[px(3.), px(3.)]);
    }
    path.move_to(points[0]);
    for p in &points[1..] {
        path.line_to(*p);
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, ink);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw(series: &Series, (t0, t1): (i64, i64), guessed_until: i64, ink: Hsla, (stroke, zoomed): (f32, bool), b: Bounds<Pixels>, window: &mut Window) {
    let pts = &series.0;
    if pts.len() < 2 || t1 <= t0 {
        return;
    }
    let (x0, y0) = (f32::from(b.origin.x), f32::from(b.origin.y));
    let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
    // Room for the dot and the stroke at the edges.
    let pad = stroke + 2.;
    let top = series.peak().max(1.);
    let low = pts.iter().map(|&(_, v)| v).fold(f32::INFINITY, f32::min);
    // From the lowest value, with a little room under it.
    let bottom = if zoomed { (low - (top - low).max(1.) * 0.15).max(0.) } else { 0. };
    let at = |t: i64, v: f32| {
        let x = (t - t0) as f32 / (t1 - t0) as f32;
        point(px(x0 + pad + x * (w - 2. * pad)), px(y0 + pad + (1. - (v - bottom) / (top - bottom).max(1.)) * (h - 2. * pad)))
    };
    let all: Vec<Point<Pixels>> = pts.iter().map(|&(t, v)| at(t, v)).collect();
    // The soft area under the line.
    let mut area = all.clone();
    area.push(point(all[all.len() - 1].x, px(y0 + h)));
    area.push(point(all[0].x, px(y0 + h)));
    let mut fill = PathBuilder::fill();
    fill.add_polygon(&area, true);
    if let Ok(fill) = fill.build() {
        window.paint_path(fill, gradient::with_alpha(ink, 0.13));
    }
    // A guessed first stretch, then the line as seen.
    let split = pts.iter().position(|&(t, _)| t >= guessed_until).unwrap_or(0);
    line(&all[..=split], stroke, true, gradient::with_alpha(ink, 0.6), window);
    line(&all[split..], stroke, false, ink, window);
    let end = all[all.len() - 1];
    let r = stroke + 1.;
    let dot = Bounds::new(point(end.x - px(r), end.y - px(r)), gpui_kit::size(px(2. * r), px(2. * r)));
    window.paint_quad(quad(dot, px(r), ink, px(0.), gpui_kit::transparent_black(), BorderStyle::Solid));
}
