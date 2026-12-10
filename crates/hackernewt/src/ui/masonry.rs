//! Pinterest-style masonry: each tile drops into the currently shortest
//! column. Heights start as estimates and are replaced by the real ones once
//! a tile is painted (see [`Heights`]), so columns stay level: no column
//! runs out early and leaves a hole under it.
//!
//! Columns never get narrower than [`MIN_COLUMN`]: a narrow window shows
//! fewer of them instead (see [`fit`]).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, App, Context, Div, canvas, div, px};
use hn_api::ItemId;

/// Narrowest a column may get before the masonry drops one.
pub const MIN_COLUMN: f32 = 280.;
/// Pixels per unit of an estimated height (about one line of text).
const UNIT: f32 = 21.;

/// How many of the `wanted` columns fit in `width` (0 = not measured yet).
pub fn fit(wanted: usize, width: f32, gap: f32) -> usize {
    let wanted = wanted.max(1);
    if width <= 0. {
        return wanted;
    }
    let fits = ((width + gap) / (MIN_COLUMN + gap)).floor() as usize;
    wanted.min(fits).max(1)
}

/// What a tile shows, so its measured height can be found again.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Key {
    /// A post, or a reply chain under its first post.
    Item(ItemId),
    /// The link preview of a story.
    Preview(ItemId),
    /// A placeholder for an item still loading.
    Pending(ItemId),
    /// A profile card, by a hash of the name (see [`Key::user`]).
    User(u64),
}

impl Key {
    pub fn user(name: &str) -> Self {
        use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
        Key::User(BuildHasherDefault::<DefaultHasher>::default().hash_one(name))
    }
}

pub struct Tile {
    pub key: Key,
    /// Rough height in lines, used until the tile has been measured.
    pub estimate: usize,
    pub element: AnyElement,
}

impl Tile {
    pub fn new(key: Key, estimate: usize, element: impl IntoElement) -> Self {
        Self { key, estimate, element: element.into_any_element() }
    }
}

/// Measured tile heights for one view. When a tile turns out taller or
/// shorter than thought, the view lays its masonry out again (once per frame).
#[derive(Clone)]
pub struct Heights {
    seen: Rc<RefCell<HashMap<Key, f32>>>,
    queued: Rc<Cell<bool>>,
    changed: Rc<dyn Fn(&mut App)>,
}

impl Heights {
    /// `changed` runs on the view (then it repaints) after a height changed,
    /// e.g. to re-measure the list row holding the masonry.
    pub fn new<V: 'static>(cx: &Context<V>, changed: fn(&mut V, &mut Context<V>)) -> Self {
        let view = cx.weak_entity();
        let changed = Rc::new(move |cx: &mut App| {
            let _ = view.update(cx, |view, cx| {
                changed(view, cx);
                cx.notify();
            });
        });
        Self { seen: Rc::default(), queued: Rc::default(), changed }
    }

    /// The tile's measured height, or its estimate until it is drawn.
    fn of(&self, key: Key, estimate: usize) -> f32 {
        self.seen.borrow().get(&key).copied().unwrap_or(estimate.max(1) as f32 * UNIT)
    }

    /// `element` with an invisible probe that records its painted height.
    fn watch(&self, key: Key, element: AnyElement) -> AnyElement {
        let (seen, queued, changed) = (self.seen.clone(), self.queued.clone(), self.changed.clone());
        let probe = canvas(
            move |bounds, _, cx| {
                let height = f32::from(bounds.size.height);
                let before = seen.borrow_mut().insert(key, height);
                if before.is_none_or(|b| (b - height).abs() >= 1.) && !queued.replace(true) {
                    let (queued, changed) = (queued.clone(), changed.clone());
                    cx.defer(move |cx| {
                        queued.set(false);
                        changed(cx);
                    });
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full();
        div().relative().w_full().child(element).child(probe).into_any_element()
    }
}

/// Which column each tile goes in: the shortest so far, in reading order.
/// With `level`, the last few tiles are placed tallest first instead, so
/// the columns end as close to flush as the tiles allow; at most half are
/// reordered, so the first row always reads in order (say, newest first).
fn place(columns: usize, gap: f32, heights: &[f32], level: bool) -> Vec<usize> {
    let mut filled = vec![0f32; columns.max(1)];
    let mut slots = vec![0; heights.len()];
    let tail = if level { (heights.len() / 2).min(2 * filled.len()) } else { 0 };
    let head = heights.len() - tail;
    let mut order: Vec<usize> = (0..head).collect();
    let mut rest: Vec<usize> = (head..heights.len()).collect();
    rest.sort_by(|a, b| heights[*b].total_cmp(&heights[*a]));
    order.extend(rest);
    for ix in order {
        let shortest = (0..filled.len()).min_by(|a, b| filled[*a].total_cmp(&filled[*b])).unwrap_or(0);
        filled[shortest] += heights[ix] + gap;
        slots[ix] = shortest;
    }
    slots
}

/// Lay `tiles` out in `columns` columns, `gap` apart both ways. Pass
/// `complete` once no more tiles will be appended, to level the ends.
pub fn masonry(columns: usize, gap: f32, heights: &Heights, tiles: Vec<Tile>, complete: bool) -> Div {
    let columns = columns.max(1);
    let sizes: Vec<f32> = tiles.iter().map(|tile| heights.of(tile.key, tile.estimate)).collect();
    let slots = place(columns, gap, &sizes, complete);
    let mut cols: Vec<Vec<AnyElement>> = (0..columns).map(|_| Vec::new()).collect();
    for (tile, slot) in tiles.into_iter().zip(slots) {
        cols[slot].push(heights.watch(tile.key, tile.element));
    }
    div()
        .flex()
        .items_start()
        .gap(px(gap))
        .children(cols.into_iter().filter(|col| !col.is_empty()).map(|col| div().flex_1().min_w_0().flex().flex_col().gap(px(gap)).children(col)))
}

/// How far down its column the tile at `ix` of `tiles` (key, estimate)
/// starts, laid out as [`masonry`] lays them out.
pub fn top(columns: usize, gap: f32, heights: &Heights, tiles: &[(Key, usize)], complete: bool, ix: usize) -> f32 {
    let sizes: Vec<f32> = tiles.iter().map(|&(key, estimate)| heights.of(key, estimate)).collect();
    let slots = place(columns.max(1), gap, &sizes, complete);
    (0..ix.min(sizes.len())).filter(|&j| slots.get(ix) == Some(&slots[j])).map(|j| sizes[j] + gap).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn narrow_widths_drop_columns() {
        assert_eq!(fit(3, 0., 10.), 3);
        assert_eq!(fit(3, 1000., 10.), 3);
        assert_eq!(fit(3, 600., 10.), 2);
        assert_eq!(fit(3, 200., 10.), 1);
        assert_eq!(fit(2, 2000., 10.), 2);
    }

    #[test]
    fn tiles_go_to_the_shortest_column() {
        // A tall first tile keeps column 0 busy while the rest fill column 1.
        assert_eq!(place(2, 10., &[300., 100., 100., 50.], false), vec![0, 1, 1, 1]);
        assert_eq!(place(3, 0., &[10., 10., 10., 10.], false), vec![0, 1, 2, 0]);
        assert_eq!(place(1, 10., &[5., 5.], true), vec![0, 0]);
        // Leveling a short list still leaves its first row in order.
        assert_eq!(place(3, 0., &[10., 50., 20., 30., 40., 60.], true)[..3], [0, 1, 2]);
    }

    #[test]
    fn leveling_evens_out_the_ends() {
        // In order the 300 lands on top of a 200 (ends 500 vs 200); placed
        // tallest first the ends are 400 vs 300.
        let heights = [100., 200., 100., 300.];
        let spread = |slots: Vec<usize>| {
            let mut ends = [0f32; 2];
            slots.iter().zip(heights).for_each(|(s, h)| ends[*s] += h);
            (ends[0] - ends[1]).abs()
        };
        assert!(spread(place(2, 0., &heights, true)) <= spread(place(2, 0., &heights, false)));
        assert_eq!(spread(place(2, 0., &heights, true)), 100.);
    }
}
