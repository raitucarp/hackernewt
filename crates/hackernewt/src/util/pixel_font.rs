//! A 3×5 pixel font of capitals, digits and a few marks, for text drawn
//! straight into an image (the year as a PNG) with no font engine. Each
//! glyph is 15 cells, row by row, `#` lit; anything else draws as a space.

const FONT: &[(char, &str)] = &[
    ('A', ".#.#.#####.##.#"),
    ('B', "##.#.###.#.###."),
    ('C', ".###..#..#...##"),
    ('D', "##.#.##.##.###."),
    ('E', "####..##.#..###"),
    ('F', "####..##.#..#.."),
    ('G', ".###..#.##.#.##"),
    ('H', "#.##.#####.##.#"),
    ('I', "###.#..#..#.###"),
    ('J', "..#..#..##.#.#."),
    ('K', "#.##.###.#.##.#"),
    ('L', "#..#..#..#..###"),
    ('M', "#.########.##.#"),
    ('N', "##.#.##.##.##.#"),
    ('O', ".#.#.##.##.#.#."),
    ('P', "##.#.###.#..#.."),
    ('Q', ".#.#.##.###..##"),
    ('R', "##.#.###.#.##.#"),
    ('S', ".###...#...###."),
    ('T', "###.#..#..#..#."),
    ('U', "#.##.##.##.####"),
    ('V', "#.##.##.##.#.#."),
    ('W', "#.##.########.#"),
    ('X', "#.##.#.#.#.##.#"),
    ('Y', "#.##.#.#..#..#."),
    ('Z', "###..#.#.#..###"),
    ('0', "####.##.##.####"),
    ('1', ".#.##..#..#.###"),
    ('2', "##...#.#.#..###"),
    ('3', "##...#.#...###."),
    ('4', "#.##.####..#..#"),
    ('5', "####..##...###."),
    ('6', ".###..####.####"),
    ('7', "###..#.#..#..#."),
    ('8', "####.#####.####"),
    ('9', "####.####..###."),
    ('·', ".......#......."),
    (',', "..........#.#.."),
    ('-', "......###......"),
    (':', "....#.....#...."),
    ('.', ".............#."),
    ('/', "..#..#.#.#..#.."),
];

/// The lit cells of `c`, five rows of three, top first.
pub fn glyph(c: char) -> [[bool; 3]; 5] {
    let cells = FONT.iter().find(|(k, _)| *k == c.to_ascii_uppercase()).map_or("", |(_, g)| *g).as_bytes();
    std::array::from_fn(|row| std::array::from_fn(|col| cells.get(row * 3 + col) == Some(&b'#')))
}

/// How wide `text` draws with cells `px` square: four cells a letter,
/// less the gap after the last.
pub fn width(text: &str, px: u32) -> u32 {
    (text.chars().count() as u32 * 4).saturating_sub(1) * px
}

/// Call `fill(x, y, size)` for every lit cell of `text` at `x`, `y`.
pub fn draw(text: &str, x: u32, y: u32, px: u32, mut fill: impl FnMut(u32, u32, u32)) {
    for (n, c) in text.chars().enumerate() {
        let left = x + n as u32 * 4 * px;
        for (row, cells) in glyph(c).iter().enumerate() {
            for (col, lit) in cells.iter().enumerate() {
                if *lit {
                    fill(left + col as u32 * px, y + row as u32 * px, px);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_glyph_is_fifteen_cells() {
        assert!(super::FONT.iter().all(|(_, g)| g.len() == 15), "{:?}", super::FONT.iter().find(|(_, g)| g.len() != 15));
        assert_eq!(super::glyph('t'), super::glyph('T'));
        assert_eq!(super::glyph('?'), [[false; 3]; 5]);
        assert_eq!(super::width("AB", 2), 14);
    }
}
