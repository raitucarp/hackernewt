//! A local mirror of a Firebase location, kept in sync by stream events.

use serde_json::{Map, Value};

use super::event::FirebaseEvent;

/// The JSON value at the streamed location.
#[derive(Debug, Clone, Default)]
pub struct FirebaseTree {
    root: Value,
}

impl FirebaseTree {
    pub fn value(&self) -> &Value {
        &self.root
    }

    /// Apply an event. Returns `true` when the tree changed.
    pub fn apply(&mut self, event: &FirebaseEvent) -> bool {
        match event {
            FirebaseEvent::Put { path, data } => {
                *self.slot(path) = data.clone();
                true
            }
            FirebaseEvent::Patch { path, data } => {
                let Value::Object(children) = data else {
                    return false;
                };
                for (key, value) in children {
                    let child = format!("{}/{key}", path.trim_end_matches('/'));
                    *self.slot(&child) = value.clone();
                }
                true
            }
            _ => false,
        }
    }

    /// Mutable slot at a `/a/b/0` path, creating containers on the way.
    /// Arrays are addressed by index, as Firebase does.
    fn slot(&mut self, path: &str) -> &mut Value {
        let mut node = &mut self.root;
        for key in path.split('/').filter(|k| !k.is_empty()) {
            let index = key.parse::<usize>().ok();
            let fits = matches!((&*node, index), (Value::Array(_), Some(_)) | (Value::Object(_), _));
            if !fits {
                *node = Value::Object(Map::new());
            }
            node = match node {
                Value::Array(items) => {
                    let ix = index.unwrap_or_default();
                    if items.len() <= ix {
                        items.resize(ix + 1, Value::Null);
                    }
                    &mut items[ix]
                }
                Value::Object(map) => map.entry(key.to_string()).or_insert(Value::Null),
                _ => unreachable!("container ensured above"),
            };
        }
        node
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn put_then_patch_array() {
        let mut t = FirebaseTree::default();
        t.apply(&FirebaseEvent::Put { path: "/".into(), data: json!([1, 2, 3]) });
        t.apply(&FirebaseEvent::Patch { path: "/".into(), data: json!({"1": 9, "3": 4}) });
        assert_eq!(t.value(), &json!([1, 9, 3, 4]));
    }

    #[test]
    fn put_nested_path() {
        let mut t = FirebaseTree::default();
        t.apply(&FirebaseEvent::Put { path: "/".into(), data: json!({"score": 1}) });
        t.apply(&FirebaseEvent::Put { path: "/score".into(), data: json!(5) });
        assert_eq!(t.value(), &json!({"score": 5}));
    }
}
