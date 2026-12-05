//! Pinterest-style masonry: items flow into the currently shortest column.
//! Columns never get narrower than [`MIN_COLUMN`]: a narrow window shows
//! fewer of them instead (see [`fit`]).

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Div, div, px};

/// Narrowest a column may get before the masonry drops one.
pub const MIN_COLUMN: f32 = 280.;

/// How many of the `wanted` columns fit in `width` (0 = not measured yet).
pub fn fit(wanted: usize, width: f32, gap: f32) -> usize {
    let wanted = wanted.max(1);
    if width <= 0. {
        return wanted;
    }
    let fits = ((width + gap) / (MIN_COLUMN + gap)).floor() as usize;
    wanted.min(fits).max(1)
}

/// Lay `items` (estimated height, element) out in `columns` columns.
pub fn masonry(columns: usize, gap: f32, items: Vec<(usize, AnyElement)>) -> Div {
    let columns = columns.max(1);
    let mut heights = vec![0usize; columns];
    let mut cols: Vec<Vec<AnyElement>> = (0..columns).map(|_| Vec::new()).collect();
    for (weight, element) in items {
        let shortest = (0..columns).min_by_key(|ix| heights[*ix]).unwrap_or(0);
        heights[shortest] += weight.max(1);
        cols[shortest].push(element);
    }
    div()
        .flex()
        .items_start()
        .gap(px(gap))
        .children(cols.into_iter().filter(|col| !col.is_empty()).map(|col| div().flex_1().min_w_0().flex().flex_col().gap(px(gap)).children(col)))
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
}
