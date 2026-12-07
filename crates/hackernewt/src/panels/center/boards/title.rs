//! Reading the parts out of Ask HN and Show HN titles: the question without
//! its prefix, and a launch's product name and tagline.

/// `Ask HN: How do you…?` → `How do you…?`.
pub fn question(title: &str) -> &str {
    strip(title, "Ask HN").unwrap_or(title)
}

/// `Show HN: Driftwood – a local-first notes app` → (`Driftwood`,
/// `a local-first notes app`). Without a separator the whole rest is the
/// name and there is no tagline.
pub fn launch(title: &str) -> (&str, Option<&str>) {
    let rest = strip(title, "Show HN").or_else(|| strip(title, "Launch HN")).unwrap_or(title);
    for sep in [" – ", " — ", " - ", ": ", ", "] {
        if let Some((name, tagline)) = rest.split_once(sep)
            && !name.trim().is_empty()
            && name.split_whitespace().count() <= 6
            && !tagline.trim().is_empty()
        {
            return (name.trim(), Some(tagline.trim()));
        }
    }
    (rest, None)
}

fn strip<'a>(title: &'a str, prefix: &str) -> Option<&'a str> {
    let rest = title.strip_prefix(prefix)?;
    let rest = rest.trim_start_matches([':', '–', '—', '-', ' ']);
    (!rest.is_empty()).then_some(rest)
}

/// A tagline starts with a capital, like Product Hunt's.
pub fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map(|first| first.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_questions_and_launches() {
        assert_eq!(question("Ask HN: What do you use daily?"), "What do you use daily?");
        assert_eq!(question("Something else"), "Something else");
        assert_eq!(launch("Show HN: Driftwood – a local-first notes app"), ("Driftwood", Some("a local-first notes app")));
        assert_eq!(launch("Show HN: Pebble - a tiny Rust profiler"), ("Pebble", Some("a tiny Rust profiler")));
        assert_eq!(launch("Show HN: I made a thing that does many different useful things here"), ("I made a thing that does many different useful things here", None));
        assert_eq!(launch("Launch HN: Acme (YC W25): Lab notes for robots"), ("Acme (YC W25)", Some("Lab notes for robots")));
        assert_eq!(capitalized("a notes app"), "A notes app");
    }
}
