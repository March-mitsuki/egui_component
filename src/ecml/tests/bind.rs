//! `#[derive(ecml::Bind)]`, `#[ecml::bind]` and `derived`.
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Enum)]
enum Mood {
    #[default]
    Calm,
    Busy,
}
#[derive(Default, Bind)]
#[bind(heart = crate::icon::lucide::HEART, limit = 3)]
struct Board {
    #[model]
    title: String,
    #[bind("opened")]
    opens: i32,
    #[model]
    r#type: Option<String>,
    #[model]
    mood: Mood,
    #[model(set = Self::set_hide_done)]
    hide_done: bool,
    #[list(filter = Self::shows)]
    cards: Vec<Card>,
    #[list("columns")]
    all_columns: std::collections::VecDeque<Column>,
    /// Not marked; its type could not be registered either.
    log: Vec<String>,
}
#[bind]
impl Board {
    #[bind]
    fn full(&self) -> bool {
        self.cards.len() >= 3
    }
    #[model(set = Self::set_all_done)]
    fn all_done(&self) -> bool {
        self.cards.iter().all(|c| c.done)
    }
    #[on("start")]
    fn r#move(&mut self) {
        self.log.push("start".into());
    }
    #[validator]
    fn title_given(&self) -> Result<(), String> {
        match self.title.as_str() {
            "" => Err("Give it a title".into()),
            _ => Ok(()),
        }
    }
    #[bind("cards.first")]
    fn is_first(&self, card: &Card) -> bool {
        self.cards[0].id == card.id
    }
    #[on("cards.remove")]
    fn remove(&mut self, id: &u32) {
        self.log.push(format!("remove {id}"));
        self.cards.retain(|c| c.id != *id);
    }
    #[on("columns.cards.lift")]
    fn lift(&mut self, (column, id): &(String, u32)) {
        self.log.push(format!("lift {id} from {column}"));
    }
    #[cfg(any())]
    #[bind]
    fn compiled_out(&self) -> NoSuchType {}

    fn set_hide_done(&mut self, hide: bool) {
        self.log.push(format!("hide {hide}"));
        self.hide_done = hide;
    }
    fn set_all_done(&mut self, done: bool) {
        self.cards.iter_mut().for_each(|c| c.done = done);
    }
    fn shows(&self, card: &Card) -> bool {
        !(self.hide_done && card.done)
    }
}
#[derive(Bind)]
struct Column {
    #[key]
    #[bind]
    name: String,
    #[list(filter = |column, card| !card.done || column.name == "all")]
    cards: Vec<Card>,
}
#[bind]
impl Column {
    #[bind]
    fn size(&self) -> i32 {
        self.cards.len() as i32
    }
    // The same methods as `Board`'s, one level down: `self` is the column.
    #[bind("cards.first")]
    fn is_first(&self, card: &Card) -> bool {
        self.cards[0].id == card.id
    }
    #[on("cards.remove")]
    fn remove(&mut self, id: &u32) {
        self.cards.retain(|c| c.id != *id);
    }
    #[validator("cards.named_after_column")]
    fn named_after_column(&self, card: &Card) -> Result<(), String> {
        match card.text.starts_with(&self.name) {
            true => Ok(()),
            false => Err(format!("Start with {}", self.name)),
        }
    }
}
#[derive(Bind)]
struct Card {
    #[key]
    id: u32,
    #[model]
    done: bool,
    #[bind("label")]
    text: String,
}
#[bind]
impl Card {
    #[bind]
    fn long(&self) -> bool {
        self.text.len() > 3
    }
    #[on]
    fn shout(&mut self) {
        self.text.push('!');
    }
    #[validator]
    fn short(&self) -> Result<(), String> {
        match self.long() {
            true => Err("Make it shorter".into()),
            false => Ok(()),
        }
    }
}
fn card(id: u32, text: &str, done: bool) -> Card {
    Card {
        id,
        done,
        text: text.into(),
    }
}
fn column(name: &str, cards: Vec<Card>) -> Column {
    Column {
        name: name.into(),
        cards,
    }
}
fn board() -> Builder<Board> {
    View::<Board>::builder().enum_type::<Mood>().derived()
}
fn load(source: &str) -> View<Board> {
    board()
        .error_window(false)
        .load(Source::inline("board.ecml", source))
        .unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn fields_and_methods_are_registered_under_their_names() {
    let ctx = light_ctx();
    let mut view = load(
        r#"<layout>
            <switch id="hide" e-model="hide_done" />
            <switch id="all" e-model="all_done" />
            <text_edit id="title" e-model="title" />
            <button id="start" :icon_left="heart" @click="start">Start</button>
            <text id="opened" e-if="opened == 2 && limit == 3">{{ opened }}</text>
            <text id="typed" e-if="type == none">no type</text>
            <text id="busy" e-if="mood == Mood::Busy">busy</text>
            <text id="full" e-if="full">full</text>
        </layout>"#,
    );
    let mut state = Board {
        opens: 2,
        mood: Mood::Busy,
        cards: vec![card(1, "a", false), card(2, "b", true), card(3, "c", false)],
        ..Default::default()
    };
    frame(&ctx, &mut view, &mut state, vec![], false);
    for id in ["opened", "typed", "busy", "full"] {
        assert!(view.response(id).is_some(), "{id}");
    }
    let click = |view: &mut View<Board>, state: &mut Board, id: &str| {
        let pos = view.response(id).unwrap().rect.center();
        click_at(&ctx, view, state, pos);
    };
    click(&mut view, &mut state, "hide");
    click(&mut view, &mut state, "start");
    // A field's `set` replaces the assignment.
    assert!(state.hide_done);
    assert_eq!(state.log, ["hide true", "start"]);
    click(&mut view, &mut state, "all");
    assert!(state.cards.iter().all(|c| c.done));
    click(&mut view, &mut state, "title");
    let typed = vec![Event::Text("Plan".into())];
    frame(&ctx, &mut view, &mut state, typed, false);
    assert_eq!(state.title, "Plan");
    assert!(view.last_error().is_none());
    // What is not marked, not writable or renamed is not there under its field's name.
    for source in [
        "<text>{{ log }}</text>",
        "<text>{{ opens }}</text>",
        r#"<text_edit e-model="opened" />"#,
        r#"<button @click="set_all_done">x</button>"#,
        r#"<button @click="move">x</button>"#,
    ] {
        let loaded = board().load(Source::inline("bad.ecml", source));
        assert!(loaded.is_err(), "{source}");
    }
}

#[test]
fn a_methods_self_is_the_state_the_row_or_the_parent_row() {
    let ctx = light_ctx();
    let mut view = load(
        r#"<layout>
            <layout e-for="card in cards" id="card">
                <checkbox id="done" e-model="card.done">{{ card.label }}</checkbox>
                <text id="long" e-if="card.long">long</text>
                <text id="first" e-if="card.first">first</text>
                <button id="shout" @click="card.shout">Shout</button>
                <button id="remove" @click="card.remove">Remove</button>
            </layout>
            <layout e-for="column in columns" id="column">
                <text id="name">{{ column.name }}: {{ column.size }}</text>
                <layout e-for="card in column.cards" id="inner" main_dir="left_to_right">
                    <checkbox id="inner_done" e-model="card.done">{{ card.label }}</checkbox>
                    <text id="inner_first" e-if="card.first">first</text>
                    <button id="inner_shout" @click="card.shout">Shout</button>
                    <button id="inner_remove" @click="card.remove">Remove</button>
                    <button id="lift" @click="card.lift">Lift</button>
                </layout>
            </layout>
        </layout>"#,
    );
    let mut state = Board {
        cards: vec![card(1, "a", false), card(2, "long", false)],
        all_columns: [
            column(
                "open",
                vec![card(8, "y", false), card(7, "x", true), card(1, "w", false)],
            ),
            column("all", vec![card(9, "z", true)]),
        ]
        .into(),
        ..Default::default()
    };
    frame(&ctx, &mut view, &mut state, vec![], false);
    let drawn = |view: &View<Board>, id: &str, key: u32| view.row_response(id, &key).is_some();
    assert!(drawn(&view, "long", 2) && !drawn(&view, "long", 1));
    assert!(drawn(&view, "first", 1) && !drawn(&view, "first", 2));
    assert!(view.row_response("name", &"open".to_owned()).is_some());
    // A nested filter, and a value named by path, are given the parent row.
    assert!(!drawn(&view, "inner_done", 7) && drawn(&view, "inner_done", 8));
    assert!(drawn(&view, "inner_first", 8) && !drawn(&view, "inner_first", 1));
    assert!(drawn(&view, "inner_first", 9));
    let click = |view: &mut View<Board>, state: &mut Board, id: &str, key: u32| {
        let pos = view.row_response(id, &key).unwrap().rect.center();
        click_at(&ctx, view, state, pos);
    };
    // Writes and the row's own handlers reach the row with the key, at either level: both
    // the board and a column have a card 1.
    click(&mut view, &mut state, "done", 2);
    assert!(!state.cards[0].done && state.cards[1].done);
    click(&mut view, &mut state, "shout", 1);
    click(&mut view, &mut state, "inner_shout", 1);
    click(&mut view, &mut state, "inner_shout", 1);
    assert_eq!(state.cards[0].text, "a!");
    assert_eq!(state.all_columns[0].cards[2].text, "w!!");
    // `remove` of a column's card is the column's, and of a card on the board the board's.
    click(&mut view, &mut state, "inner_remove", 1);
    assert_eq!(state.all_columns[0].cards.len(), 2);
    assert_eq!(state.cards.len(), 2);
    click(&mut view, &mut state, "lift", 9);
    click(&mut view, &mut state, "remove", 1);
    assert_eq!(state.log, ["lift 9 from all", "remove 1"]);
    assert_eq!(state.cards.len(), 1);
    // The filter reads the state.
    state.hide_done = true;
    frame(&ctx, &mut view, &mut state, vec![], false);
    assert!(!drawn(&view, "done", 2));
    assert!(view.last_error().is_none());
}

#[test]
fn a_handler_of_a_row_removed_since_it_was_drawn_does_nothing() {
    let ctx = light_ctx();
    // Queued before the buttons' clicks, in the same frame.
    let mut view = board()
        .widget("sweep", |w| {
            w.show(|ui, cx| {
                if ui.input(|i| i.pointer.any_released()) {
                    cx.update(|s| s.all_columns.clear());
                }
                ui.label("sweep")
            })
        })
        .load(Source::inline(
            "board.ecml",
            r#"<layout><x-sweep /><layout e-for="column in columns" id="column">
                <layout e-for="card in column.cards" id="card">
                    <button id="shout" @click="card.shout">Shout</button>
                    <button id="remove" @click="card.remove">Remove</button>
                    <button id="lift" @click="card.lift">Lift</button>
                </layout>
            </layout></layout>"#,
        ))
        .unwrap();
    for id in ["shout", "remove", "lift"] {
        let mut state = Board {
            all_columns: [column("all", vec![card(1, "a", false)])].into(),
            ..Default::default()
        };
        frame(&ctx, &mut view, &mut state, vec![], false);
        let pos = view.row_response(id, &1u32).unwrap().rect.center();
        click_at(&ctx, &mut view, &mut state, pos);
        assert!(state.all_columns.is_empty());
        // The state's own handler runs all the same: it is given the key, not the row.
        assert_eq!(state.log.len(), usize::from(id == "lift"), "{id}");
    }
}

#[test]
fn validators_check_the_state_the_row_and_the_row_in_its_parent() {
    let ctx = light_ctx();
    let mut view = load(
        r#"<form id="f" @submit="start">
            <field label="Title" validate="title_given"><text_edit e-model="title" /></field>
            <layout e-for="column in columns" id="column">
                <layout e-for="card in column.cards" id="card">
                    <field label="A" validate="card.short"><switch e-model="card.done" /></field>
                    <field label="B" validate="card.named_after_column"><switch e-model="card.done" /></field>
                </layout>
            </layout>
            <button id="save" @click="$submit">Save</button>
        </form>"#,
    );
    let mut submitted = |title: &str, text: &str| {
        let mut state = Board {
            title: title.into(),
            all_columns: [column("al", vec![card(1, text, false)])].into(),
            ..Default::default()
        };
        frame(&ctx, &mut view, &mut state, vec![], false);
        let save = view.response("save").unwrap().rect.center();
        click_at(&ctx, &mut view, &mut state, save);
        frame(&ctx, &mut view, &mut state, vec![], false);
        !state.log.is_empty()
    };
    assert!(submitted("Plan", "all"));
    assert!(!submitted("", "all"), "the state's");
    assert!(!submitted("Plan", "all of it"), "the row's");
    assert!(!submitted("Plan", "one"), "the row's in its parent");
}

#[test]
fn hand_written_lists_use_their_rows_marks_and_take_registrations_by_path() {
    /// A key of several fields.
    #[derive(Bind)]
    struct Seat {
        row: u8,
        number: u8,
        #[model]
        taken: bool,
    }
    impl Row for Seat {
        type Key = (u8, u8);
        fn key(&self) -> (u8, u8) {
            (self.row, self.number)
        }
    }
    #[derive(Bind)]
    struct Hall {
        all: Vec<Seat>,
    }
    #[bind]
    impl Hall {
        #[on("seats.leave")]
        fn leave(&mut self, key: &(u8, u8)) {
            self.all.retain(|seat| seat.key() != *key);
        }
    }
    let ctx = light_ctx();
    // The list may come after what names it.
    let mut view = View::<Hall>::builder()
        .derived()
        .list(
            "seats",
            |s| Box::new(s.all.iter().rev()),
            |s, key| s.all.iter_mut().find(|seat| seat.key() == *key),
            Seat::key,
            |row| row.derived(),
        )
        .load(Source::inline(
            "seats.ecml",
            r#"<layout><layout e-for="seat in seats" id="seat">
                <checkbox id="taken" e-model="seat.taken">Taken</checkbox>
                <button id="leave" @click="seat.leave">Leave</button>
            </layout></layout>"#,
        ))
        .unwrap();
    let seat = |row, number| Seat {
        row,
        number,
        taken: false,
    };
    let mut state = Hall {
        all: vec![seat(1, 1), seat(1, 2)],
    };
    frame(&ctx, &mut view, &mut state, vec![], false);
    let at = |view: &View<Hall>, id: &str, key: (u8, u8)| {
        view.row_response(id, &key).unwrap().rect.center()
    };
    // Shown in reverse, as the list's own read says.
    assert!(at(&view, "taken", (1, 2)).y < at(&view, "taken", (1, 1)).y);
    let pos = at(&view, "taken", (1, 2));
    click_at(&ctx, &mut view, &mut state, pos);
    assert!(!state.all[0].taken && state.all[1].taken);
    let pos = at(&view, "leave", (1, 1));
    click_at(&ctx, &mut view, &mut state, pos);
    assert_eq!(state.all.len(), 1);
}

#[test]
fn wrong_paths_and_repeated_names_are_errors_when_loading() {
    /// Loads a state of `cards` and `columns` with one more marked method.
    macro_rules! error {
        ($(#[$mark:meta])* fn $($method:tt)*) => {{
            #[derive(Bind)]
            struct Wrong {
                #[list]
                cards: Vec<Card>,
                #[list]
                columns: Vec<Column>,
            }
            #[bind]
            impl Wrong {
                $(#[$mark])* fn $($method)*
            }
            View::<Wrong>::builder()
                .derived()
                .load(Source::inline("x", "<text/>"))
                .err()
                .expect("an error")
                .message
        }};
    }
    assert_eq!(
        error!(
            #[on("card.remove")]
            fn f(&mut self, _: &u32) {}
        ),
        "#[on(\"card.remove\")] on Wrong: there is no list 'card'; the lists are 'cards', 'columns'"
    );
    assert_eq!(
        error!(
            #[on("columns.card.remove")]
            fn f(&mut self, _: &u32) {}
        ),
        "#[on(\"columns.card.remove\")] on Wrong: there is no list 'card'; the lists are 'cards'"
    );
    assert_eq!(
        error!(
            #[on("cards.x")]
            fn f(&mut self, _: &String) {}
        ),
        "#[on(\"cards.x\")] on Wrong takes &String, but the keys of 'cards' are u32"
    );
    // The state's handlers take the key path.
    let message = error!(
        #[on("columns.cards.x")]
        fn f(&mut self, _: &u32) {}
    );
    assert!(
        message.ends_with(
            "takes &u32, but the keys of 'columns.cards' are (alloc::string::String, u32)"
        ),
        "{message}"
    );
    assert_eq!(
        error!(
            #[bind("cards.x")]
            fn f(&self, _: &Column) -> bool {
                true
            }
        ),
        "#[bind(\"cards.x\")] on Wrong takes &Column, but the rows of 'cards' are Card"
    );
    assert_eq!(
        error!(
            #[validator("cards.x")]
            fn f(&self, _: &Column) -> Result<(), String> {
                Ok(())
            }
        ),
        "#[validator(\"cards.x\")] on Wrong takes &Column, but the rows of 'cards' are Card"
    );
    let message = error!(
        #[bind("cards.done")]
        fn f(&self, _: &Card) -> bool {
            true
        }
    );
    assert!(
        message.contains("duplicate row binding 'done' in list 'cards'"),
        "{message}"
    );
    // A row reaches the rows of its own lists only.
    #[derive(Bind)]
    struct Deep {
        #[key]
        id: u32,
        #[list]
        columns: Vec<Column>,
    }
    #[bind]
    impl Deep {
        #[on("columns.cards.x")]
        fn f(&mut self, _: &(String, u32)) {}
    }
    #[derive(Bind)]
    struct Root {
        #[list]
        deep: Vec<Deep>,
    }
    let text = || Source::inline("x", "<text/>");
    assert!(View::<Deep>::builder().derived().load(text()).is_ok());
    let error = View::<Root>::builder()
        .derived()
        .load(text())
        .err()
        .unwrap();
    assert!(
        error
            .message
            .contains("on Deep reaches past its own lists' rows"),
        "{error}"
    );
    for (builder, message) in [
        (board().bind("title", |_| 1), "duplicate binding 'title'"),
        (
            View::<Board>::builder().derived(),
            "add .enum_type::<Mood>()",
        ),
    ] {
        let error = builder.load(text()).err().expect(message);
        assert!(error.message.contains(message), "{error}");
    }
}
