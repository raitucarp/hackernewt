//! Loading placeholders shaped like posts.

use gpui_kit::component::skeleton::Skeleton;
use gpui_kit::prelude::*;
use gpui_kit::{App, Window, div, px, relative};

#[derive(IntoElement)]
pub struct PostSkeleton {
    lines: usize,
}

impl PostSkeleton {
    pub fn new(lines: usize) -> Self {
        Self { lines }
    }
}

impl RenderOnce for PostSkeleton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().flex().gap(px(12.)).px(px(16.)).py(px(14.)).child(Skeleton::new().size(px(40.)).rounded_full()).child(
            div().flex_1().flex().flex_col().gap(px(8.)).child(Skeleton::new().h(px(12.)).w(px(180.))).children((0..self.lines).map(|ix| {
                let width = if ix + 1 == self.lines { 0.6 } else { 0.95 };
                Skeleton::new().h(px(12.)).w(relative(width))
            })),
        )
    }
}
