//! Number formatting for counters.

/// `999`, `1.2k`, `15k`, `1.3M`.
pub fn compact(n: i64) -> String {
    let abs = n.unsigned_abs() as f64;
    let sign = if n < 0 { "-" } else { "" };
    if abs < 1_000. {
        format!("{n}")
    } else if abs < 10_000. {
        format!("{sign}{:.1}k", abs / 1_000.).replace(".0k", "k")
    } else if abs < 1_000_000. {
        format!("{sign}{}k", (abs / 1_000.) as i64)
    } else {
        format!("{sign}{:.1}M", abs / 1_000_000.).replace(".0M", "M")
    }
}

/// `"submission"` for one, `"submissions"` otherwise.
pub fn noun(n: usize, one: &'static str, many: &'static str) -> &'static str {
    if n == 1 { one } else { many }
}

/// A spreadsheet (CSV) field, quoted when it holds a comma, quote or line break.
pub fn csv_field(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_string()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn compacts() {
        assert_eq!(super::compact(950), "950");
        assert_eq!(super::compact(1_250), "1.2k");
        assert_eq!(super::compact(2_000), "2k");
        assert_eq!(super::compact(157_316), "157k");
        assert_eq!((super::noun(1, "post", "posts"), super::noun(0, "post", "posts")), ("post", "posts"));
    }
}
