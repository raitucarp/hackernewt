//! PostCard's settings, one method each.

use super::{Density, PostCard};

impl PostCard {
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    pub fn reply_to(mut self, author: Option<String>) -> Self {
        self.reply_to = author;
        self
    }

    /// No bottom hairline (the caller draws its own separator).
    pub fn no_divider(mut self) -> Self {
        self.divider = false;
        self
    }

    /// Never clamp the body: the card grows to fit its text.
    pub fn full_text(mut self) -> Self {
        self.full = true;
        self
    }

    /// Draw a thread line under the avatar, down to the next post in a chain.
    pub fn connector(mut self, on: bool) -> Self {
        self.connector = on;
        self
    }

    /// Sits right under a post with a connector: tighter top edge.
    pub fn follows(mut self, on: bool) -> Self {
        self.follows = on;
        self
    }

    /// Keyboard selection: tinted background and an accent edge.
    pub fn selected(mut self, on: bool) -> Self {
        self.selected = on;
        self
    }

    /// Leave the link preview out (the caller shows it elsewhere).
    pub fn no_preview(mut self) -> Self {
        self.preview = false;
        self
    }

    /// Mark it **New** (a post you haven't seen from someone you follow).
    pub fn fresh(mut self, on: bool) -> Self {
        self.fresh = on;
        self
    }

    /// Posted before your last visit: folds to a line while "Hide read" is on.
    pub fn seen(mut self, on: bool) -> Self {
        self.seen = on;
        self
    }

    /// Draw as a standalone rounded card instead of a flat feed row.
    pub fn framed(mut self) -> Self {
        self.framed = true;
        self
    }

    /// Its author posted the story this thread is about: an **OP** tag.
    pub fn op(mut self, on: bool) -> Self {
        self.op = on;
        self
    }
}
