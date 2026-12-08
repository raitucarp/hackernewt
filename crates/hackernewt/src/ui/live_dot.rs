//! A softly pulsing status dot for real-time sections.

use std::time::Duration;

use gpui_kit::prelude::*;
use gpui_kit::{Animation, AnimationExt as _, ElementId, div, pulsating_between, px};
use hn_sync::StreamStatus;

use crate::theme::{Palette, gradient};

pub fn live_dot(id: impl Into<ElementId>, status: StreamStatus, p: &Palette) -> impl IntoElement {
    let color = match status {
        StreamStatus::Live => p.live,
        StreamStatus::Connecting => p.amber,
        StreamStatus::Reconnecting(_) => p.rose,
        StreamStatus::Polling => p.lagoon,
        StreamStatus::Paused | StreamStatus::Offline => p.subtle,
    };
    div().size(px(7.)).flex_none().rounded_full().bg(color).shadow(gradient::glow(color, 0.55, 6.)).with_animation(
        id,
        Animation::new(Duration::from_millis(1600)).repeat().with_easing(pulsating_between(0.35, 1.)),
        |dot, t| dot.opacity(t),
    )
}

pub fn status_label(status: StreamStatus) -> &'static str {
    match status {
        StreamStatus::Live => "Live",
        StreamStatus::Connecting => "Connecting",
        StreamStatus::Reconnecting(_) => "Reconnecting",
        StreamStatus::Polling => "Polling",
        StreamStatus::Paused => "Paused",
        StreamStatus::Offline => "Offline",
    }
}
