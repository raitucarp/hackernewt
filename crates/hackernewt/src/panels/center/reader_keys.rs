//! The reading keys, wired to whichever page the center column shows:
//! j/k, Home/End, Enter, o, s, Shift+R, m, r, c, n/p and Ctrl+F, plus the vim-style
//! Ctrl+D / Ctrl+U and `/` (find in a thread, search anywhere else).

use gpui_kit::prelude::*;
use gpui_kit::{Context, Div};

use super::{CenterPanel, current};
use crate::keys::{FindInThread, NextPage, OpenLink, OpenSelected, PrevPage, SaveSelected, SelectFirst, SelectLast, SelectNext, SelectPrev, ToggleReader, ToggleReplies};
use crate::keys::{FocusSearch, HalfDown, HalfUp, OpenMenu, ReplySelected, VimSlash};

pub(super) fn wire(el: Div, cx: &mut Context<CenterPanel>) -> Div {
    el.on_action(cx.listener(|this, _: &SelectNext, _, cx| this.current.select(1, cx)))
        .on_action(cx.listener(|this, _: &SelectFirst, _, cx| this.current.select(-current::EDGE, cx)))
        .on_action(cx.listener(|this, _: &SelectLast, _, cx| this.current.select(current::EDGE, cx)))
        .on_action(cx.listener(|this, _: &SelectPrev, _, cx| this.current.select(-1, cx)))
        .on_action(cx.listener(|this, _: &OpenSelected, _, cx| this.current.open(false, cx)))
        .on_action(cx.listener(|this, _: &OpenLink, _, cx| this.current.open(true, cx)))
        .on_action(cx.listener(|this, _: &SaveSelected, window, cx| this.current.save_selected(window, cx)))
        .on_action(cx.listener(|this, _: &ReplySelected, window, cx| this.current.reply(window, cx)))
        .on_action(cx.listener(|this, _: &OpenMenu, window, cx| this.current.menu(window, cx)))
        .on_action(cx.listener(|this, _: &ToggleReader, _, cx| this.current.reader(cx)))
        .on_action(cx.listener(|this, _: &ToggleReplies, window, cx| this.current.collapse(window, cx)))
        .on_action(cx.listener(|this, _: &NextPage, _, cx| this.current.page(1, cx)))
        .on_action(cx.listener(|this, _: &PrevPage, _, cx| this.current.page(-1, cx)))
        // In split view, finding is in the thread beside the list.
        .on_action(cx.listener(|this, _: &FindInThread, window, cx| this.side.as_ref().map_or(&this.current, |(_, (side, _, _))| side).find(window, cx)))
        .on_action(cx.listener(|this, _: &HalfDown, _, cx| this.current.select(5, cx)))
        .on_action(cx.listener(|this, _: &HalfUp, _, cx| this.current.select(-5, cx)))
        .on_action(cx.listener(|this, _: &VimSlash, window, cx| {
            let thread = this.side.as_ref().map_or(&this.current, |(_, (side, _, _))| side);
            if matches!(thread, current::Current::Thread(_)) {
                thread.find(window, cx);
            } else {
                window.dispatch_action(Box::new(FocusSearch), cx);
            }
        }))
}
