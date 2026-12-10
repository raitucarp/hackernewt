//! A word diff: what changed between two versions of a comment, as runs
//! of words kept, taken out and put in (longest common subsequence over
//! words, the spaces kept with the word before them).

/// One run of the diff.
#[derive(Debug, Clone, PartialEq)]
pub enum Piece {
    Same(String),
    Removed(String),
    Added(String),
}

/// Past this many words a side, the whole text counts as replaced.
const MOST: usize = 4000;

/// `text` as words, each with the spaces after it.
fn tokens(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut in_space = false;
    for (i, c) in text.char_indices() {
        if c.is_whitespace() {
            in_space = true;
        } else if in_space {
            out.push(&text[start..i]);
            (start, in_space) = (i, false);
        }
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

fn push(out: &mut Vec<Piece>, piece: Piece) {
    match (out.last_mut(), piece) {
        (Some(Piece::Same(a)), Piece::Same(b)) | (Some(Piece::Removed(a)), Piece::Removed(b)) | (Some(Piece::Added(a)), Piece::Added(b)) => a.push_str(&b),
        (_, piece) => out.push(piece),
    }
}

/// How `before` became `after`, word by word.
pub fn words(before: &str, after: &str) -> Vec<Piece> {
    let (a, b) = (tokens(before), tokens(after));
    if a.len() > MOST || b.len() > MOST {
        return vec![Piece::Removed(before.to_string()), Piece::Added(after.to_string())];
    }
    // lcs[i][j]: the longest common run of a[i..] and b[j..]; compared
    // trimmed, so a word that only gained a space or newline is the same.
    let mut lcs = vec![vec![0u16; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            lcs[i][j] = if a[i].trim_end() == b[j].trim_end() {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }
    let (mut out, mut i, mut j) = (Vec::new(), 0, 0);
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i].trim_end() == b[j].trim_end() {
            push(&mut out, Piece::Same(b[j].to_string()));
            (i, j) = (i + 1, j + 1);
        } else if i < a.len() && (j == b.len() || lcs[i + 1][j] >= lcs[i][j + 1]) {
            // Taken out before put in, so a changed word reads old → new.
            push(&mut out, Piece::Removed(a[i].to_string()));
            i += 1;
        } else {
            push(&mut out, Piece::Added(b[j].to_string()));
            j += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use Piece::*;

    #[test]
    fn words_taken_out_and_put_in() {
        let diff = words("The cache was slow and big.", "The cache was fast and small.");
        assert_eq!(diff, [Same("The cache was ".into()), Removed("slow ".into()), Added("fast ".into()), Same("and ".into()), Removed("big.".into()), Added("small.".into())]);
    }

    #[test]
    fn same_text_is_one_run() {
        assert_eq!(words("a b c", "a b c"), [Same("a b c".into())]);
    }

    #[test]
    fn an_added_line_at_the_end() {
        assert_eq!(words("Thanks!", "Thanks!\n\nEdit: fixed the link."), [Same("Thanks!\n\n".into()), Added("Edit: fixed the link.".into())]);
    }
}
