//! Two lists to sort and to move items between, and a trash.
use crate::demos::with_state;
use eframe::egui::{Id, Margin, Ui};
use egcpkg_dnd::{
    droppable::Droppable,
    sortable::{Sortable, SortableItem, move_within},
};
use egui_component::components::{
    card::{Card, CardStyle},
    text::Text,
};

const GROUP: &str = "fruit";

#[derive(Clone)]
struct State {
    lists: [Vec<String>; 2],
    trashed: usize,
}
impl Default for State {
    fn default() -> Self {
        let names = |names: &[&str]| names.iter().map(|n| n.to_string()).collect();
        Self {
            lists: [names(&["Apple", "Banana", "Cherry"]), names(&["Date"])],
            trashed: 0,
        }
    }
}
impl State {
    /// Takes `name` out of the list that holds it.
    fn take(&mut self, name: &str) -> Option<String> {
        self.lists.iter_mut().find_map(|list| {
            let at = list.iter().position(|n| n == name)?;
            Some(list.remove(at))
        })
    }
}

pub fn preview(ui: &mut Ui) {
    // Keeps the state between frames, as your app would.
    with_state(ui, State::default(), show);
}

fn show(ui: &mut Ui, state: &mut State) {
    ui.set_max_width(400.0);
    // The package only says what was dropped where: moving the data is up to you.
    let mut moved = None;
    ui.horizontal_top(|ui| {
        for (index, list) in state.lists.iter().enumerate() {
            ui.vertical(|ui| {
                ui.set_width(196.0);
                let r = Sortable::new(Id::unique(("fruit-list", index)))
                    .group(GROUP)
                    .show::<String, _>(ui, |ui| {
                        ui.set_min_height(150.0);
                        list.iter().for_each(|name| item(ui, name));
                    });
                moved = moved.take().or(r.moved.map(|m| (index, m)));
            });
        }
    });
    let trash = Droppable::new().group(GROUP).show::<String, _>(ui, |ui| {
        ui.add(Text::new(format!("Trash ({})", state.trashed)));
    });

    if let Some((to, m)) = moved {
        if let Some(from) = m.from {
            move_within(&mut state.lists[to], from, m.index);
        } else if let Some(name) = state.take(&m.payload) {
            state.lists[to].insert(m.index, name);
        }
    }
    if let Some(dropped) = trash.dropped
        && state.take(&dropped.payload).is_some()
    {
        state.trashed += 1;
    }
}

/// A card that is dragged as a whole.
fn item(ui: &mut Ui, name: &str) {
    SortableItem::new(Id::unique(("fruit", name)), name.to_owned())
        .group(GROUP)
        .show(ui, |ui| {
            let mut style = CardStyle::builder().build(ui);
            style.frame = style.frame.inner_margin(Margin::symmetric(12, 8));
            Card::new().style(style).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(Text::new(name));
            });
        });
}
