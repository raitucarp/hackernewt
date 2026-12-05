//! Style-specific DiceBear options: which eyes, hair or mouths may appear,
//! their colours, and how often optional parts show. Every collection
//! publishes its options as a JSON schema
//! (`https://api.dicebear.com/9.x/{style}/schema.json`); [`parse_schema`]
//! turns that into [`OptionDef`]s an editor can draw, and the user's choices
//! are kept per style as [`StyleOptions`].

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::form_urlencoded::Serializer;

/// One chosen value, written to the URL as DiceBear expects.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OptValue {
    Flag(bool),
    Number(i64),
    /// Variant names or hex colours; DiceBear picks one per seed.
    List(Vec<String>),
}

/// A style's chosen options, by schema key (`eyes`, `hairColor`, …).
pub type StyleOptions = BTreeMap<String, OptValue>;

#[derive(Debug, Clone, PartialEq)]
pub enum OptionKind {
    /// Parts to choose from; empty choice means "any".
    Variants(Vec<String>),
    /// Hex colours; the list is the style's default palette.
    Colors(Vec<String>),
    /// Percent chance an optional part appears, with its default.
    Probability(i64),
    Flag(bool),
    Number {
        min: i64,
        max: i64,
        default: i64,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct OptionDef {
    pub key: String,
    pub kind: OptionKind,
}

/// Options every style shares; the avatar spec edits these already.
const SHARED: &[&str] =
    &["seed", "flip", "rotate", "scale", "radius", "size", "backgroundColor", "backgroundType", "backgroundRotation", "translateX", "translateY", "clip", "randomizeIds"];

pub fn schema_url(style: &str) -> String {
    format!("https://api.dicebear.com/9.x/{style}/schema.json")
}

fn strings(values: Option<&Value>) -> Vec<String> {
    let mut out: Vec<String> = values.and_then(Value::as_array).into_iter().flatten().filter_map(|v| v.as_str().map(String::from)).collect();
    out.sort_by_key(|s| natural_key(s));
    out
}

/// `variant9` sorts before `variant10`.
fn natural_key(s: &str) -> (String, u64) {
    let split = s.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    (s[..split].to_string(), s[split..].parse().unwrap_or(0))
}

/// The style-specific options in a DiceBear schema, sorted by key.
pub fn parse_schema(json: &str) -> Vec<OptionDef> {
    let Ok(schema) = serde_json::from_str::<Value>(json) else { return Vec::new() };
    let Some(props) = schema.get("properties").and_then(Value::as_object) else { return Vec::new() };
    let mut defs: Vec<OptionDef> = props
        .iter()
        .filter(|(key, _)| !SHARED.contains(&key.as_str()))
        .filter_map(|(key, prop)| {
            let int = |name: &str| prop.get(name).and_then(Value::as_i64);
            let kind = match prop.get("type").and_then(Value::as_str)? {
                "array" => {
                    let items = prop.get("items");
                    if items.and_then(|i| i.get("enum")).is_some() {
                        let variants = strings(items.and_then(|i| i.get("enum")));
                        (variants.len() > 1).then_some(OptionKind::Variants(variants))?
                    } else if items.and_then(|i| i.get("pattern")).is_some() {
                        OptionKind::Colors(strings(prop.get("default")))
                    } else {
                        return None;
                    }
                }
                "integer" if key.ends_with("Probability") => OptionKind::Probability(int("default").unwrap_or(100)),
                "integer" => OptionKind::Number { min: int("minimum")?, max: int("maximum")?, default: int("default").unwrap_or(0) },
                "boolean" => OptionKind::Flag(prop.get("default").and_then(Value::as_bool).unwrap_or(false)),
                _ => return None,
            };
            Some(OptionDef { key: key.clone(), kind })
        })
        .collect();
    defs.sort_by(|a, b| a.key.cmp(&b.key));
    defs
}

/// Append chosen options to a DiceBear query. Empty lists mean "default".
pub fn append(q: &mut Serializer<String>, options: &StyleOptions) {
    for (key, value) in options {
        if SHARED.contains(&key.as_str()) {
            continue;
        }
        match value {
            OptValue::List(list) if !list.is_empty() => q.append_pair(key, &list.join(",")),
            OptValue::List(_) => continue,
            OptValue::Number(n) => q.append_pair(key, &n.to_string()),
            OptValue::Flag(b) => q.append_pair(key, if *b { "true" } else { "false" }),
        };
    }
}

/// "hairColor" → "Hair color".
pub fn label(key: &str) -> String {
    let mut out = String::new();
    for (ix, c) in key.chars().enumerate() {
        if c.is_ascii_uppercase() {
            out.push(' ');
            out.push(c.to_ascii_lowercase());
        } else if ix == 0 {
            out.push(c.to_ascii_uppercase());
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCHEMA: &str = r#"{"properties":{
        "seed":{"type":"string"},
        "eyes":{"type":"array","items":{"type":"string","enum":["variant10","variant2","variant1"]}},
        "base":{"type":"array","items":{"type":"string","enum":["default"]}},
        "hairColor":{"type":"array","items":{"type":"string","pattern":"^[a-f0-9]{6}$"},"default":["ac6511"]},
        "glassesProbability":{"type":"integer","minimum":0,"maximum":100,"default":10},
        "flip":{"type":"boolean"}}}"#;

    #[test]
    fn schema_keeps_style_options_only() {
        let defs = parse_schema(SCHEMA);
        let keys: Vec<&str> = defs.iter().map(|d| d.key.as_str()).collect();
        assert_eq!(keys, ["eyes", "glassesProbability", "hairColor"]);
        assert_eq!(defs[0].kind, OptionKind::Variants(vec!["variant1".into(), "variant2".into(), "variant10".into()]));
        assert_eq!(defs[1].kind, OptionKind::Probability(10));
        assert_eq!(defs[2].kind, OptionKind::Colors(vec!["ac6511".into()]));
    }

    #[test]
    fn options_join_lists_and_skip_shared() {
        let mut opts = StyleOptions::new();
        opts.insert("eyes".into(), OptValue::List(vec!["variant01".into(), "variant02".into()]));
        opts.insert("mouth".into(), OptValue::List(vec![]));
        opts.insert("glassesProbability".into(), OptValue::Number(100));
        opts.insert("seed".into(), OptValue::List(vec!["evil".into()]));
        let mut q = Serializer::new(String::new());
        append(&mut q, &opts);
        assert_eq!(q.finish(), "eyes=variant01%2Cvariant02&glassesProbability=100");
    }

    #[test]
    fn labels_read_naturally() {
        assert_eq!(label("hairColor"), "Hair color");
        assert_eq!(label("eyes"), "Eyes");
    }
}
