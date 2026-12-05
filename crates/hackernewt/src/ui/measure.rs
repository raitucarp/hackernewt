//! Views that lay out by their own width (masonry columns) learn it from an
//! invisible probe painted behind their content.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{Context, WeakEntity, canvas};

/// The last measured width, shared between a view and its probe.
#[derive(Clone, Default)]
pub struct Width(Rc<Cell<f32>>);

impl Width {
    pub fn get(&self) -> f32 {
        self.0.get()
    }

    /// Fill the parent and record its width. When it changes, `changed`
    /// runs on `view` (after the frame) and the view repaints.
    pub fn probe<V: 'static>(&self, view: WeakEntity<V>, changed: fn(&mut V, &mut Context<V>)) -> impl IntoElement {
        let cell = self.0.clone();
        canvas(
            move |bounds, _, cx| {
                let width = f32::from(bounds.size.width);
                if (cell.get() - width).abs() >= 1. {
                    cell.set(width);
                    cx.defer(move |cx| {
                        let _ = view.update(cx, |view, cx| {
                            changed(view, cx);
                            cx.notify();
                        });
                    });
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}
