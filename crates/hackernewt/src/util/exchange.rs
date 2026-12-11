//! The back-and-forth between two people in a thread: from a reply, up
//! through the comments the two of them wrote to each other, and down
//! through the answers that kept it going (see `ui::back_and_forth`).

use hn_api::{Item, ItemId};

/// The two people and their comments in order, oldest first, with the
/// replies still to load to see whether it goes on.
#[derive(Debug, Clone, PartialEq)]
pub struct Exchange {
    pub between: (String, String),
    pub comments: Vec<Item>,
    pub missing: Vec<ItemId>,
}

/// The exchange that comment `id` belongs to; `None` unless it answers
/// a comment by someone else.
pub fn of<'a>(id: ItemId, get: impl Fn(ItemId) -> Option<&'a Item>) -> Option<Exchange> {
    let at = get(id)?;
    let parent = get(at.parent?).filter(|p| p.parent.is_some())?;
    let (a, b) = (at.author().to_string(), parent.author().to_string());
    if a == b || a.is_empty() || b.is_empty() {
        return None;
    }
    let pair = |item: &Item| item.author() == a || item.author() == b;
    // Up, while the two keep answering each other.
    let mut up = vec![at.clone()];
    let mut cursor = at;
    while let Some(p) = cursor.parent.and_then(&get).filter(|p| p.parent.is_some() && pair(p) && p.author() != cursor.author()) {
        up.push(p.clone());
        cursor = p;
    }
    up.reverse();
    // Down, through the first answer from the other one each time.
    let (mut comments, mut missing, mut last) = (up, Vec::new(), at);
    loop {
        let other = if last.author() == a { &b } else { &a };
        let mut next = None;
        for kid in &last.kids {
            match get(*kid) {
                Some(k) if k.author() == other && !k.deleted && !k.dead => {
                    next = Some(k);
                    break;
                }
                Some(_) => {}
                None => missing.push(*kid),
            }
        }
        match next {
            Some(k) => {
                comments.push(k.clone());
                last = k;
            }
            None => break,
        }
    }
    Some(Exchange { between: (b, a), comments, missing })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn c(id: ItemId, parent: ItemId, by: &str, kids: &[ItemId]) -> Item {
        Item { id, parent: Some(parent), by: Some(by.into()), kids: kids.to_vec(), ..Item::default() }
    }

    #[test]
    fn follows_two_people_up_and_down() {
        let items: HashMap<ItemId, Item> = [
            Item { id: 1, kids: vec![2], ..Item::default() },
            c(2, 1, "ana", &[3]),
            c(3, 2, "bo", &[4]),
            c(4, 3, "ana", &[5, 6]),
            c(5, 4, "cy", &[]),
            c(6, 4, "bo", &[7, 8]),
            c(7, 6, "cy", &[]),
        ]
        .into_iter()
        .map(|i| (i.id, i))
        .collect();
        let x = of(4, |id| items.get(&id)).unwrap();
        assert_eq!(x.between, ("bo".to_string(), "ana".to_string()));
        assert_eq!(x.comments.iter().map(|i| i.id).collect::<Vec<_>>(), [2, 3, 4, 6]);
        assert_eq!(x.missing, [8]);
        assert!(of(2, |id| items.get(&id)).is_none(), "a top comment answers the story, not a person");
        assert!(of(5, |id| items.get(&id)).is_some_and(|x| x.comments.len() == 2));
    }
}
