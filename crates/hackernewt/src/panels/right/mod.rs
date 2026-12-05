//! Right column: "Profile Updates", one row of recently changed profiles,
//! above the live activity feed.

mod live_feed;
mod profiles;

use gpui_kit::component::resizable::{resizable_panel, v_resizable};
use gpui_kit::prelude::*;
use gpui_kit::{Context, Entity, Render, Window, div, px};

use live_feed::LiveFeed;
use profiles::ProfilesStrip;

pub struct RightPanel {
    profiles: Entity<ProfilesStrip>,
    feed: Entity<LiveFeed>,
}

impl RightPanel {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self { profiles: cx.new(ProfilesStrip::new), feed: cx.new(LiveFeed::new) }
    }
}

impl Render for RightPanel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        v_resizable("right-split")
            .child(resizable_panel().size(px(profiles::HEIGHT)).size_range(px(profiles::HEIGHT)..px(160.)).child(self.profiles.clone()))
            .child(resizable_panel().child(div().size_full().pt(px(8.)).child(self.feed.clone())))
    }
}
