//! Where the items of a grid are, in cells, and how they make room for one another. No
//! `Ui` is needed here.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The cells an item covers: its top left cell, and its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Placement {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}
impl Placement {
    /// `w` and `h` are at least 1.
    pub fn new(x: u32, y: u32, w: u32, h: u32) -> Self {
        Self {
            x,
            y,
            w: w.max(1),
            h: h.max(1),
        }
    }
    /// The first column right of it.
    pub fn right(&self) -> u32 {
        self.x.saturating_add(self.w)
    }
    /// The first row below it.
    pub fn bottom(&self) -> u32 {
        self.y.saturating_add(self.h)
    }
    /// Whether the two share a cell.
    pub fn overlaps(&self, other: &Self) -> bool {
        self.shares_columns(other) && self.y < other.bottom() && other.y < self.bottom()
    }
    fn shares_columns(&self, other: &Self) -> bool {
        self.x < other.right() && other.x < self.right()
    }
    /// Narrowed and moved left as far as needed to fit `columns`.
    pub(crate) fn fit(self, columns: u32) -> Self {
        let w = self.w.clamp(1, columns);
        Self {
            x: self.x.min(columns - w),
            w,
            h: self.h.max(1),
            ..self
        }
    }
}

/// How items use the room above them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Compact {
    /// Items rise until they meet the one above.
    #[default]
    Vertical,
    /// Items stay where they are put.
    None,
}

/// Where each item is, by its key. The application owns it, and saves it as it likes: it
/// is `serde`-ready, and [`to_json`](Self::to_json) and [`from_json`](Self::from_json)
/// turn it into text and back.
///
/// It may hold items that are not drawn: they take no room, and are back in their place
/// once drawn again. Nor need it fit the grid's columns: a grid shows items narrower
/// rather than changing it, until the user moves something.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Layout {
    items: BTreeMap<String, Placement>,
}
impl Layout {
    pub fn new() -> Self {
        Self::default()
    }
    /// With `key` at `placement`.
    pub fn with(mut self, key: impl Into<String>, placement: Placement) -> Self {
        self.set(key, placement);
        self
    }
    pub fn get(&self, key: &str) -> Option<Placement> {
        self.items.get(key).copied()
    }
    pub fn set(&mut self, key: impl Into<String>, placement: Placement) {
        self.items.insert(key.into(), placement);
    }
    /// Forgets an item, as when it is deleted for good.
    pub fn remove(&mut self, key: &str) -> Option<Placement> {
        self.items.remove(key)
    }
    /// The items, by key.
    pub fn iter(&self) -> impl Iterator<Item = (&str, Placement)> {
        self.items.iter().map(|(key, p)| (key.as_str(), *p))
    }
    pub fn len(&self) -> usize {
        self.items.len()
    }
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    /// Stretches every item sideways from a grid of `from` columns to one of `to`, so the
    /// whole keeps its proportions.
    pub fn rescale(&mut self, from: u32, to: u32) {
        let (from, to) = (from.max(1), to.max(1));
        let scale = |x: u32| {
            ((u64::from(x) * u64::from(to) + u64::from(from) / 2) / u64::from(from)) as u32
        };
        for p in self.items.values_mut() {
            let (left, right) = (scale(p.x), scale(p.right()));
            *p = Placement::new(left, p.y, right.saturating_sub(left), p.h).fit(to);
        }
    }
    /// As JSON: an object of `{"x", "y", "w", "h"}` by key.
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a map of numbers is valid JSON")
    }
    pub fn from_json(json: &str) -> serde_json::Result<Self> {
        serde_json::from_str(json)
    }
}

/// Items being laid out, by key.
pub(crate) type Placed = BTreeMap<String, Placement>;

/// The item the user holds, and where.
pub(crate) struct Held<'a> {
    pub(crate) key: &'a str,
    pub(crate) at: Placement,
    /// It is being moved, not resized: an item it is dragged down over goes above it.
    pub(crate) moved: bool,
}

/// Puts `items` in a grid of `columns` where none overlap. The held item gets its place
/// first, and those in its way go down.
pub(crate) fn arrange(
    items: &Placed,
    columns: u32,
    compact: Compact,
    held: Option<&Held<'_>>,
) -> Placed {
    let fits = |p: &Placement, placed: &[(&String, Placement)]| {
        !placed.iter().any(|(_, other)| p.overlaps(other))
    };
    let mut placed: Vec<(&String, Placement)> = vec![];
    let mut others: Vec<(&String, Placement)> = vec![];
    for (key, p) in items {
        match held.filter(|held| held.key == key) {
            Some(held) => placed.push((key, held.at.fit(columns))),
            None => others.push((key, p.fit(columns))),
        }
    }
    let held_at = placed.first().map(|(_, p)| *p);
    others.sort_by_key(|(_, p)| (p.y, p.x));
    for (key, mut p) in others {
        if let Some(at) = held_at.filter(|at| at.overlaps(&p))
            && held.is_some_and(|held| held.moved)
            && compact == Compact::Vertical
            && let Some(y) = at.y.checked_sub(p.h)
        {
            // Dragged down far enough over it: the two change places.
            let above = Placement { y, ..p };
            if fits(&above, &placed) {
                p = above;
            }
        }
        while let Some(y) = placed
            .iter()
            .filter(|(_, other)| p.overlaps(other))
            .map(|(_, other)| other.bottom())
            .max()
        {
            p.y = y;
        }
        placed.push((key, p));
    }
    if compact == Compact::Vertical {
        placed.sort_by_key(|(_, p)| (p.y, p.x));
        for i in 0..placed.len() {
            // Everything above it has risen already.
            placed[i].1.y = placed[..i]
                .iter()
                .filter(|(_, other)| other.shares_columns(&placed[i].1))
                .map(|(_, other)| other.bottom())
                .max()
                .unwrap_or(0);
        }
    }
    placed
        .into_iter()
        .map(|(key, p)| (key.clone(), p))
        .collect()
}

/// A free place for a new item of `size` after the others: next to the last ones if there
/// is room, else below.
pub(crate) fn append(items: &Placed, columns: u32, size: (u32, u32)) -> Placement {
    let new = Placement::new(0, 0, size.0, size.1).fit(columns);
    let last = items.values().map(|p| p.y).max().unwrap_or(0);
    let end = rows(items);
    (last..end)
        .flat_map(|y| (0..=columns - new.w).map(move |x| Placement { x, y, ..new }))
        .find(|p| !items.values().any(|other| p.overlaps(other)))
        .unwrap_or(Placement { y: end, ..new })
}

/// How many rows the items cover.
pub(crate) fn rows(items: &Placed) -> u32 {
    items.values().map(Placement::bottom).max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items(list: &[(&str, [u32; 4])]) -> Placed {
        list.iter()
            .map(|(key, [x, y, w, h])| (key.to_string(), Placement::new(*x, *y, *w, *h)))
            .collect()
    }
    fn hold(key: &str, [x, y, w, h]: [u32; 4], moved: bool) -> Held<'_> {
        Held {
            key,
            at: Placement::new(x, y, w, h),
            moved,
        }
    }

    #[test]
    fn items_rise_until_they_meet_one_above() {
        let start = items(&[
            ("a", [0, 3, 2, 2]),
            ("b", [1, 8, 2, 1]),
            ("c", [3, 5, 1, 1]),
        ]);
        let up = arrange(&start, 4, Compact::Vertical, None);
        assert_eq!(
            up,
            items(&[
                ("a", [0, 0, 2, 2]),
                ("b", [1, 2, 2, 1]),
                ("c", [3, 0, 1, 1])
            ])
        );
        assert_eq!(arrange(&start, 4, Compact::None, None), start);
    }

    #[test]
    fn a_moved_item_pushes_down_what_is_in_its_way() {
        let start = items(&[
            ("a", [0, 0, 2, 2]),
            ("b", [2, 0, 2, 2]),
            ("c", [2, 2, 2, 1]),
        ]);
        for compact in [Compact::Vertical, Compact::None] {
            let held = hold("a", [2, 0, 2, 2], true);
            assert_eq!(
                arrange(&start, 4, compact, Some(&held)),
                items(&[
                    ("a", [2, 0, 2, 2]),
                    ("b", [2, 2, 2, 2]),
                    ("c", [2, 4, 2, 1])
                ])
            );
        }
    }

    #[test]
    fn an_item_dragged_down_over_another_changes_places_with_it() {
        let start = items(&[("a", [0, 0, 4, 2]), ("b", [0, 2, 4, 2])]);
        let near = hold("a", [0, 1, 4, 2], true);
        assert_eq!(arrange(&start, 4, Compact::Vertical, Some(&near)), start);
        let over = hold("a", [0, 2, 4, 2], true);
        assert_eq!(
            arrange(&start, 4, Compact::Vertical, Some(&over)),
            items(&[("a", [0, 2, 4, 2]), ("b", [0, 0, 4, 2])])
        );
    }

    #[test]
    fn a_growing_item_never_sends_another_above_it() {
        let start = items(&[
            ("a", [0, 2, 2, 1]),
            ("b", [0, 3, 4, 1]),
            ("top", [0, 0, 1, 2]),
        ]);
        let held = hold("a", [0, 2, 2, 3], false);
        let grown = arrange(&start, 4, Compact::Vertical, Some(&held));
        assert_eq!(grown["a"], Placement::new(0, 2, 2, 3));
        assert_eq!(grown["b"], Placement::new(0, 5, 4, 1));
    }

    #[test]
    fn fewer_columns_narrow_and_stack_the_items() {
        let start = items(&[("a", [0, 0, 6, 2]), ("b", [6, 0, 6, 2])]);
        let narrow = arrange(&start, 4, Compact::Vertical, None);
        assert_eq!(narrow, items(&[("a", [0, 0, 4, 2]), ("b", [0, 2, 4, 2])]));
    }

    #[test]
    fn a_new_item_goes_after_the_last_ones() {
        assert_eq!(append(&items(&[]), 4, (2, 1)), Placement::new(0, 0, 2, 1));
        let start = items(&[("a", [0, 0, 2, 2])]);
        assert_eq!(append(&start, 4, (2, 2)), Placement::new(2, 0, 2, 2));
        assert_eq!(append(&start, 4, (3, 2)), Placement::new(0, 2, 3, 2));
        assert_eq!(append(&start, 4, (9, 1)), Placement::new(0, 2, 4, 1));
    }

    #[test]
    fn nothing_overlaps_wherever_an_item_is_held() {
        let start = items(&[
            ("a", [0, 0, 3, 2]),
            ("b", [3, 0, 3, 4]),
            ("c", [0, 2, 2, 3]),
            ("d", [2, 2, 1, 1]),
            ("e", [0, 5, 6, 1]),
        ]);
        for compact in [Compact::Vertical, Compact::None] {
            for key in start.keys() {
                for (x, y, moved) in
                    (0..6).flat_map(|x| (0..8).flat_map(move |y| [(x, y, true), (x, y, false)]))
                {
                    let p = start[key];
                    let held = hold(key, [x, y, p.w, p.h], moved);
                    let out = arrange(&start, 6, compact, Some(&held));
                    let all: Vec<_> = out.values().collect();
                    for (i, a) in all.iter().enumerate() {
                        assert!(a.right() <= 6);
                        assert!(all[i + 1..].iter().all(|b| !a.overlaps(b)), "{out:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn rescaling_keeps_the_proportions() {
        let mut layout = Layout::new()
            .with("a", Placement::new(0, 0, 6, 2))
            .with("b", Placement::new(6, 0, 3, 2))
            .with("c", Placement::new(9, 0, 3, 2));
        layout.rescale(12, 8);
        assert_eq!(layout.get("a"), Some(Placement::new(0, 0, 4, 2)));
        assert_eq!(layout.get("b"), Some(Placement::new(4, 0, 2, 2)));
        assert_eq!(layout.get("c"), Some(Placement::new(6, 0, 2, 2)));
    }

    #[test]
    fn a_layout_survives_json() {
        let layout = Layout::new().with("a", Placement::new(1, 2, 3, 4));
        assert_eq!(layout.to_json(), r#"{"a":{"x":1,"y":2,"w":3,"h":4}}"#);
        assert_eq!(Layout::from_json(&layout.to_json()).unwrap(), layout);
        assert!(Layout::from_json("nonsense").is_err());
    }
}
