//! Reaching every control from the keyboard: Tab and Shift+Tab (bound by
//! the window root) walk the buttons, pills and rows in reading order, a
//! ring shows which one has focus (only while the keyboard is in use),
//! Enter or Space presses it, and screen readers hear what it is.

use gpui_kit::prelude::*;
use gpui_kit::{App, BoxShadow, Hsla, MouseButton, Role, SharedString, point, px};

use crate::theme::Palette;

/// The focus ring: two pixels of accent just inside the control's edge,
/// drawn as an inset shadow so nothing moves when it appears.
pub fn ring(color: Hsla) -> Vec<BoxShadow> {
    vec![BoxShadow { color, offset: point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: px(2.), inset: true }]
}

/// A ring outside the control, for ones filled edge to edge (avatars),
/// where an inset ring would be painted over.
pub fn outer_ring(color: Hsla) -> Vec<BoxShadow> {
    vec![BoxShadow { color, offset: point(px(0.), px(0.)), blur_radius: px(0.), spread_radius: px(2.), inset: false }]
}

pub trait Reach: StatefulInteractiveElement + Sized {
    /// A button the keyboard reaches, named `label` for screen readers.
    fn reach(self, label: impl Into<SharedString>, p: &Palette) -> Self {
        self.reach_as(Role::Button, label, p)
    }

    /// Like [`Reach::reach`], for a control that isn't a plain button (a
    /// link, a tab, a switch). A click leaves the focus where it was, as
    /// before these controls took focus: otherwise clicking one would
    /// take the reading keys (j, k, …) away from the page.
    fn reach_as(self, role: Role, label: impl Into<SharedString>, p: &Palette) -> Self {
        let color = p.ember;
        self.tab_index(0)
            .role(role)
            .aria_label(label)
            .focus_visible(move |style| style.shadow(ring(color)))
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
    }

    /// Enter or Space on a control that acts on mouse-down (title bar
    /// buttons, which must not start a window drag).
    fn on_key_press(self, run: impl Fn(&mut App) + 'static) -> Self {
        self.on_click(move |event, _, cx| {
            if event.is_keyboard() {
                run(cx);
            }
        })
    }
}

impl<E: StatefulInteractiveElement> Reach for E {}
