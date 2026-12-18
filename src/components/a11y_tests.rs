//! Cross-component accessibility and focus checks (WAI-ARIA APG / WCAG).
use egui::accesskit::{Node, NodeId, Role, Toggled};
use egui::{Event, Key, Modifiers, RawInput};

use super::{button, icon_button, menu_button, navigation, select, switch};
use crate::{icon::ICONS, theme::UiTheme};

fn theme() -> crate::theme::Theme {
    UiTheme::from_json_bytes(include_bytes!("../../examples/theme.json"))
        .unwrap()
        .light
}

fn key(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

fn nodes(ctx: &egui::Context, run: impl FnMut(&mut egui::Ui)) -> Vec<Node> {
    let mut output = ctx.run_ui(RawInput::default(), run);
    output.textures_delta.clear();
    let update = output
        .platform_output
        .accesskit_update
        .expect("accesskit enabled");
    update.nodes.into_iter().map(|(_, node)| node).collect()
}

#[test]
fn controls_expose_roles_names_and_states() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = theme();
    let mut on = true;
    let nodes = nodes(&ctx, |ui| {
        button::render(
            ui,
            "Save",
            button::Style::new_solid_md(&theme),
            Default::default(),
        );
        icon_button::render(
            ui,
            ICONS.close.clone(),
            "Close",
            icon_button::Style::new_ghost_sm(&theme),
        );
        switch::render(ui, &mut on, switch::Style::new(&theme), Default::default());
        select::render(
            ui,
            egui::Id::unique("fruit"),
            "Apple",
            select::Style::new(&theme, None, select::SelectSize::Md),
            Default::default(),
            |_| {},
        );
    });
    let find = |role: Role| nodes.iter().find(|n| n.role() == role);
    let labeled = |label: &str| {
        nodes
            .iter()
            .find(|n| n.role() == Role::Button && n.label() == Some(label))
            .is_some()
    };
    assert!(labeled("Save"), "button text is its name");
    assert!(labeled("Close"), "icon-only button has an accessible name");
    assert_eq!(
        find(Role::Switch).and_then(Node::toggled),
        Some(Toggled::True)
    );
    let combo = find(Role::ComboBox).expect("select trigger is a combobox");
    assert_eq!(combo.value(), Some("Apple"));
    assert_eq!(combo.is_expanded(), Some(false));
}

#[test]
fn navigation_items_are_links_marked_current() {
    use egui::accesskit::AriaCurrent;
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = theme();
    let nodes = nodes(&ctx, |ui| {
        navigation::group(ui, "Sections", |ui| {
            let style = navigation::Style::new(&theme);
            let options =
                navigation::Options::default().current_kind(navigation::Current::Location);
            navigation::render(ui, "Intro", true, style.clone(), options);
            navigation::render(ui, "Usage", false, style, options);
        });
    });
    let link = |label: &str| {
        nodes
            .iter()
            .find(|n| n.role() == Role::Link && n.label() == Some(label))
            .expect("navigation item is a link")
    };
    assert_eq!(link("Intro").aria_current(), Some(AriaCurrent::Location));
    assert_eq!(link("Usage").aria_current(), None);
    assert_eq!(link("Intro").toggled(), None, "not a toggle button");
    assert!(
        nodes
            .iter()
            .any(|n| n.role() == Role::Navigation && n.label() == Some("Sections")),
        "group is a named navigation landmark"
    );
}

#[test]
fn loading_button_keeps_focus_and_ignores_activation() {
    let ctx = egui::Context::default();
    let theme = theme();
    let run = |events: Vec<Event>, state: button::ButtonState, focus: bool| {
        let mut out = None;
        ctx.run_ui(
            RawInput {
                events,
                ..Default::default()
            },
            |ui| {
                let r = button::render(
                    ui,
                    "Save",
                    button::Style::new_solid_md(&theme),
                    button::Options::default().state(state),
                );
                if focus {
                    r.request_focus();
                }
                out = Some((r.clicked(), r.has_focus()));
            },
        )
        .textures_delta
        .clear();
        out.unwrap()
    };
    run(vec![], button::ButtonState::None, true);
    assert_eq!(
        run(vec![], button::ButtonState::Loading, false),
        (false, true)
    );
    assert_eq!(
        run(vec![key(Key::Enter)], button::ButtonState::Loading, false),
        (false, true),
        "Enter on a loading button does nothing"
    );
    assert!(
        !run(vec![], button::ButtonState::Disable, false).1,
        "disabled buttons are not focusable"
    );
}

#[test]
fn select_popup_is_keyboard_operable() {
    let ctx = egui::Context::default();
    let theme = theme();
    let popup = egui::Id::unique("keyboard_select");
    let options = ["A", "B", "C"];
    let mut value = "B";
    // Returns (open, focused: "trigger" | option | "none").
    let run = |events: Vec<Event>, focus_trigger: bool, value: &mut &'static str| {
        let mut names = std::collections::HashMap::new();
        ctx.run_ui(
            RawInput {
                events,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 600.0),
                )),
                ..Default::default()
            },
            |ui| {
                let style = select::Style::new(&theme, None, select::SelectSize::Md);
                let current = *value;
                let trigger = select::render(
                    ui,
                    popup,
                    current,
                    style.clone(),
                    Default::default(),
                    |ui| {
                        for option in options {
                            let r =
                                select::render_item(ui, option, option == current, &style, &theme);
                            if r.clicked() {
                                *value = option;
                            }
                            names.insert(r.id, option);
                        }
                    },
                );
                if focus_trigger {
                    trigger.request_focus();
                }
                names.insert(trigger.id, "trigger");
            },
        )
        .textures_delta
        .clear();
        let focused = ctx.memory(|m| m.focused());
        (
            egui::Popup::is_id_open(&ctx, popup),
            focused.map_or("none", |id| names.get(&id).copied().unwrap_or("other")),
        )
    };
    let press = |k: Key, value: &mut &'static str| {
        run(vec![key(k)], false, value);
        run(vec![], false, value);
        run(vec![], false, value)
    };
    run(vec![], true, &mut value);
    run(vec![], false, &mut value);
    assert_eq!(
        press(Key::Enter, &mut value),
        (true, "B"),
        "opens on the selected option"
    );
    assert_eq!(press(Key::ArrowDown, &mut value), (true, "C"));
    assert_eq!(press(Key::ArrowDown, &mut value), (true, "A"), "wraps");
    assert_eq!(press(Key::End, &mut value), (true, "C"));
    assert_eq!(press(Key::Home, &mut value), (true, "A"));
    assert_eq!(
        press(Key::Enter, &mut value),
        (false, "trigger"),
        "selects and closes"
    );
    assert_eq!(value, "A");
    assert_eq!(
        press(Key::ArrowDown, &mut value),
        (true, "A"),
        "ArrowDown opens"
    );
    assert_eq!(press(Key::Escape, &mut value), (false, "trigger"));
    press(Key::Space, &mut value);
    assert_eq!(
        press(Key::Tab, &mut value),
        (false, "trigger"),
        "Tab closes to the trigger"
    );
}

#[test]
fn menu_button_popup_is_keyboard_operable() {
    let ctx = egui::Context::default();
    let theme = theme();
    let popup = egui::Id::unique("keyboard_menu");
    let mut activated = vec![];
    let run = |events: Vec<Event>, focus_trigger: bool, activated: &mut Vec<&'static str>| {
        let mut names = std::collections::HashMap::new();
        ctx.run_ui(
            RawInput {
                events,
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(800.0, 600.0),
                )),
                ..Default::default()
            },
            |ui| {
                let mut trigger_id = egui::Id::NULL;
                menu_button::render(
                    ui,
                    popup,
                    |ui| {
                        let r = button::render(
                            ui,
                            "Actions",
                            button::Style::new_outline_md(&theme),
                            Default::default(),
                        );
                        if focus_trigger {
                            r.request_focus();
                        }
                        trigger_id = r.id;
                        r
                    },
                    |ui| {
                        for item in ["New", "Archive"] {
                            let r = button::render(
                                ui,
                                item,
                                button::Style::new_ghost_sm(&theme),
                                Default::default(),
                            );
                            if r.clicked() {
                                activated.push(item);
                            }
                            names.insert(r.id, item);
                        }
                    },
                    menu_button::Style::new(&theme),
                    Default::default(),
                );
                names.insert(trigger_id, "trigger");
            },
        )
        .textures_delta
        .clear();
        let focused = ctx.memory(|m| m.focused());
        (
            egui::Popup::is_id_open(&ctx, popup),
            focused.map_or("none", |id| names.get(&id).copied().unwrap_or("other")),
        )
    };
    let press = |k: Key, activated: &mut Vec<&'static str>| {
        run(vec![key(k)], false, activated);
        run(vec![], false, activated);
        run(vec![], false, activated)
    };
    run(vec![], true, &mut activated);
    run(vec![], false, &mut activated);
    assert_eq!(
        press(Key::Enter, &mut activated),
        (true, "New"),
        "focuses the first item"
    );
    assert_eq!(press(Key::ArrowDown, &mut activated), (true, "Archive"));
    assert_eq!(
        press(Key::Enter, &mut activated),
        (false, "trigger"),
        "activates and closes"
    );
    assert_eq!(activated, ["Archive"]);
}

/// Like [`nodes`], keeping AccessKit node ids for relation checks.
fn tree(
    ctx: &egui::Context,
    events: Vec<Event>,
    run: impl FnMut(&mut egui::Ui),
) -> Vec<(NodeId, Node)> {
    let mut output = ctx.run_ui(
        RawInput {
            events,
            ..Default::default()
        },
        run,
    );
    output.textures_delta.clear();
    output
        .platform_output
        .accesskit_update
        .expect("accesskit enabled")
        .nodes
}

fn find(tree: &[(NodeId, Node)], f: impl Fn(&Node) -> bool) -> &(NodeId, Node) {
    tree.iter().find(|(_, n)| f(n)).expect("node exists")
}

/// The one dialog node of a dialog or drawer. A second one, such as egui's own
/// node for the `Modal` area around ours, would be a dialog of its own to
/// screen readers.
fn only_dialog(tree: &[(NodeId, Node)]) -> &Node {
    let dialogs: Vec<_> = tree
        .iter()
        .filter(|(_, n)| n.role() == Role::Dialog)
        .collect();
    assert_eq!(dialogs.len(), 1, "one dialog node: {dialogs:?}");
    &dialogs[0].1
}

fn text_node(tree: &[(NodeId, Node)], text: &str) -> NodeId {
    find(tree, |n| n.role() == Role::Label && n.value() == Some(text)).0
}

#[test]
fn field_label_names_its_control_and_form_errors_describe_it() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = theme();
    let mut email = String::new();
    let mut run = |ui: &mut egui::Ui| {
        crate::form::Form::new("signup").show_with_data(ui, &mut email, |form, ui, email| {
            form.field(
                ui,
                "email",
                email,
                |ui, value, _| {
                    super::field::render(
                        ui,
                        "Email",
                        |ui| {
                            super::text_edit::render(
                                ui,
                                value,
                                super::text_edit::Style::new_outline_md(&theme),
                                Default::default(),
                            )
                        },
                        super::field::Style::new(&theme),
                    )
                    .inner
                },
                |value| {
                    if value.is_empty() {
                        Err("Email is required".into())
                    } else {
                        Ok(())
                    }
                },
            );
            form.request_submit();
        });
    };
    tree(&ctx, vec![], &mut run);
    let nodes = tree(&ctx, vec![], &mut run);
    let input = &find(&nodes, |n| n.role() == Role::TextInput).1;
    assert!(input.labelled_by().contains(&text_node(&nodes, "Email")));
    assert_eq!(input.invalid(), Some(egui::accesskit::Invalid::True));
    let error = input.described_by()[0];
    assert!(
        nodes
            .iter()
            .any(|(id, n)| *id == error && n.role() != Role::TextInput),
        "the error message is a separate node"
    );
}

#[test]
fn dialog_and_drawer_are_modal_dialogs_named_by_their_header() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = theme();
    let mut run = |ui: &mut egui::Ui| {
        super::dialog::render(
            ui.ctx(),
            "delete",
            true,
            |slots| {
                slots.header(|ui| {
                    super::modal::render_header(ui, &theme, "Delete file", Default::default());
                })
            },
            super::dialog::Style::new(&theme),
            Default::default(),
        );
    };
    tree(&ctx, vec![], &mut run);
    let nodes = tree(&ctx, vec![], &mut run);
    let dialog = only_dialog(&nodes);
    assert!(dialog.is_modal());
    assert!(
        dialog
            .labelled_by()
            .contains(&text_node(&nodes, "Delete file"))
    );

    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut run = |ui: &mut egui::Ui| {
        super::drawer::render(
            ui.ctx(),
            "settings",
            true,
            |drawer| {
                drawer.header(|ui| {
                    super::modal::render_header(ui, &theme, "Settings", Default::default());
                })
            },
            super::drawer::Style::new(&theme),
            Default::default(),
        );
    };
    tree(&ctx, vec![], &mut run);
    let nodes = tree(&ctx, vec![], &mut run);
    let drawer = only_dialog(&nodes);
    assert!(drawer.is_modal());
    assert!(
        drawer
            .labelled_by()
            .contains(&text_node(&nodes, "Settings"))
    );
}

#[test]
fn dialog_and_drawer_without_a_standard_header_are_named_by_aria_label() {
    let theme = theme();
    let custom_header = |slots: &mut super::modal::Slots<'_>| {
        slots.header(|ui| {
            ui.label("Custom header");
        })
    };
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut run = |ui: &mut egui::Ui| {
        super::dialog::render(
            ui.ctx(),
            "custom",
            true,
            custom_header,
            super::dialog::Style::new(&theme),
            super::dialog::Options::default().aria_label("Rename file"),
        );
    };
    tree(&ctx, vec![], &mut run);
    let nodes = tree(&ctx, vec![], &mut run);
    let dialog = only_dialog(&nodes);
    assert_eq!(dialog.label(), Some("Rename file"));

    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut run = |ui: &mut egui::Ui| {
        super::drawer::render(
            ui.ctx(),
            "custom",
            true,
            custom_header,
            super::drawer::Style::new(&theme),
            super::drawer::Options::default().aria_label("Filters"),
        );
    };
    tree(&ctx, vec![], &mut run);
    let nodes = tree(&ctx, vec![], &mut run);
    let drawer = only_dialog(&nodes);
    assert_eq!(drawer.label(), Some("Filters"));
}

/// The tree after focusing the first control with Tab and pressing Enter.
fn opened(run: &mut dyn FnMut(&mut egui::Ui)) -> Vec<(NodeId, Node)> {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    tree(&ctx, vec![], &mut *run);
    tree(&ctx, vec![key(Key::Tab)], &mut *run);
    tree(&ctx, vec![key(Key::Enter)], &mut *run);
    tree(&ctx, vec![], &mut *run);
    tree(&ctx, vec![], &mut *run)
}

fn count(tree: &[(NodeId, Node)], role: Role) -> usize {
    tree.iter().filter(|(_, n)| n.role() == role).count()
}

#[test]
fn popups_are_one_node_with_the_role_of_their_content() {
    use super::{calendar, color_picker, date_picker};
    use egui::accesskit::HasPopup;
    let theme = theme();

    let mut value = "B";
    let nodes = opened(&mut |ui| {
        let style = select::Style::new(&theme, None, select::SelectSize::Md);
        select::render(
            ui,
            egui::Id::unique("fruit"),
            value,
            style.clone(),
            Default::default(),
            |ui| {
                for option in ["A", "B", "C"] {
                    let selected = option == value;
                    if select::render_item(ui, option, selected, &style, &theme).clicked() {
                        value = option;
                    }
                }
            },
        );
    });
    assert_eq!(
        count(&nodes, Role::Menu),
        0,
        "a select's options are no menu"
    );
    assert_eq!(count(&nodes, Role::ListBox), 1);
    assert_eq!(count(&nodes, Role::ListBoxOption), 3);

    let mut color = egui::Color32::RED;
    let nodes = opened(&mut |ui| {
        color_picker::render(
            ui,
            egui::Id::unique("accent"),
            &mut color,
            color_picker::Style::new(&theme),
            Default::default(),
        );
    });
    assert_eq!(count(&nodes, Role::Menu), 0, "the editor is no menu");
    only_dialog(&nodes);
    let well = &find(&nodes, |n| n.role() == Role::ColorWell).1;
    assert_eq!(well.has_popup(), Some(HasPopup::Dialog));

    let today = calendar::Date::from_calendar_date(2026, calendar::Month::November, 17).unwrap();
    let mut picked = calendar::Selection::Single(None);
    let mut picker = date_picker::State::new(calendar::YearMonth::from_date(today));
    let nodes = opened(&mut |ui| {
        date_picker::render(
            ui,
            egui::Id::unique("due"),
            &mut picked,
            &mut picker,
            date_picker::Style::new(&theme),
            Default::default(),
        );
    });
    let dialog = only_dialog(&nodes);
    assert!(!dialog.is_modal());
}

#[test]
fn tooltip_describes_its_target() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = theme();
    let mut run = |ui: &mut egui::Ui| {
        let target = button::render(
            ui,
            "Save",
            button::Style::new_solid_md(&theme),
            Default::default(),
        );
        super::tooltip::render(
            &target,
            |ui| {
                ui.label("Saves the draft");
            },
            &super::tooltip::Style::new(&theme),
            Default::default(),
        );
    };
    tree(&ctx, vec![], &mut run);
    tree(&ctx, vec![key(Key::Tab)], &mut run);
    let nodes = tree(&ctx, vec![], &mut run);
    let target = &find(&nodes, |n| {
        n.role() == Role::Button && n.label() == Some("Save")
    })
    .1;
    let description = target.described_by();
    assert_eq!(description.len(), 1, "described by the open tooltip");
}

#[test]
fn disclosure_popup_and_value_states_are_exposed() {
    use super::{accordion, calendar, date_picker, slider};
    use egui::accesskit::{AriaCurrent, HasPopup};
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = theme();
    let today = calendar::Date::from_calendar_date(2026, calendar::Month::November, 17).unwrap();
    let mut selection = calendar::Selection::Single(Some(today));
    let mut state = calendar::State::new(calendar::YearMonth::from_date(today));
    let mut picked = calendar::Selection::Single(None);
    let mut picker = date_picker::State::new(calendar::YearMonth::from_date(today));
    let mut value = 3.0;
    let nodes = nodes(&ctx, |ui| {
        accordion::render(
            ui,
            egui::Id::unique("faq"),
            "Shipping",
            None,
            |_| {},
            accordion::Style::new(&theme),
            Default::default(),
        );
        date_picker::render(
            ui,
            egui::Id::unique("due"),
            &mut picked,
            &mut picker,
            date_picker::Style::new(&theme),
            Default::default(),
        );
        calendar::render(
            ui,
            egui::Id::unique("cal"),
            &mut selection,
            &mut state,
            calendar::Style::new(&theme),
            calendar::Options {
                today: Some(today),
                ..Default::default()
            },
        );
        slider::render(
            ui,
            &mut value,
            0.0..=10.0,
            slider::Style::new(&theme),
            slider::Options::default().step(1.0),
        );
    });
    let accordion = nodes
        .iter()
        .find(|n| n.role() == Role::DisclosureTriangle)
        .unwrap();
    assert_eq!(accordion.is_expanded(), Some(false));
    let combo = nodes.iter().find(|n| n.role() == Role::ComboBox).unwrap();
    assert_eq!(combo.has_popup(), Some(HasPopup::Dialog));
    let day = nodes
        .iter()
        .find(|n| n.aria_current() == Some(AriaCurrent::Date))
        .expect("today is marked");
    assert_eq!(day.is_selected(), Some(true));
    let slider = nodes.iter().find(|n| n.role() == Role::Slider).unwrap();
    assert_eq!(
        (
            slider.min_numeric_value(),
            slider.max_numeric_value(),
            slider.numeric_value_step()
        ),
        (Some(0.0), Some(10.0), Some(1.0))
    );
}

#[test]
fn arrow_keys_on_a_slider_do_not_move_focus() {
    use super::slider;
    let ctx = egui::Context::default();
    let theme = theme();
    let (mut a, mut b) = (5.0, 5.0);
    let mut first = None;
    let mut run = |events: Vec<Event>, focus: bool| {
        let mut output = ctx.run_ui(
            RawInput {
                events,
                ..Default::default()
            },
            |ui| {
                ui.horizontal(|ui| {
                    let r = slider::render(
                        ui,
                        &mut a,
                        0.0..=10.0,
                        slider::Style::new(&theme),
                        slider::Options::default().step(1.0),
                    );
                    slider::render(
                        ui,
                        &mut b,
                        0.0..=10.0,
                        slider::Style::new(&theme),
                        slider::Options::default().step(1.0),
                    );
                    if focus {
                        r.request_focus();
                    }
                    first = Some(r.id);
                });
            },
        );
        output.textures_delta.clear();
    };
    run(vec![], true);
    run(vec![], false);
    run(vec![key(Key::ArrowRight)], false);
    run(vec![key(Key::ArrowRight)], false);
    run(vec![], false);
    assert_eq!((a, b), (7.0, 5.0));
    assert_eq!(ctx.memory(|m| m.focused()), first);
}

#[test]
fn icon_aria_label_picks_button_image_or_decorative() {
    use super::icon;
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = theme();
    let nodes = nodes(&ctx, |ui| {
        let style = || icon::Style::new(&theme);
        let named = |label| icon::Options::default().aria_label(label);
        icon::render(ui, ICONS.close.clone(), style(), named("Status"));
        let handle = named("Reorder").sense(egui::Sense::drag());
        icon::render(ui, ICONS.close.clone(), style(), handle);
        icon::render(ui, ICONS.close.clone(), style(), Default::default());
    });
    let role_of = |label| {
        nodes
            .iter()
            .find(|n| n.label() == Some(label))
            .map(|n| n.role())
    };
    assert_eq!(role_of("Status"), Some(Role::Image));
    assert_eq!(role_of("Reorder"), Some(Role::Button));
    assert!(
        !nodes
            .iter()
            .any(|n| n.role() == Role::Image && n.label().is_none()),
        "unlabeled hover-only icons stay out of the tree"
    );
}

#[test]
fn aria_label_replaces_the_visible_name() {
    use super::checkbox;
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = theme();
    let (mut done, mut on) = (false, true);
    let nodes = nodes(&ctx, |ui| {
        let ghost = || button::Style::new_ghost_sm(&theme);
        let delete = button::Options::default().aria_label("Delete Buy milk");
        button::render(ui, "Delete", ghost(), delete);
        button::render(ui, "Edit", ghost(), Default::default());
        let named = |label| checkbox::Options::default().aria_label(label);
        checkbox::render(
            ui,
            &mut done,
            checkbox::Style::new(&theme),
            named("Buy milk"),
        );
        let all = named("Mark all as complete").label("All");
        checkbox::render(ui, &mut done, checkbox::Style::new(&theme), all);
        let dark = switch::Options::default().aria_label("Dark mode");
        switch::render(ui, &mut on, switch::Style::new(&theme), dark);
    });
    // AccessKit's update lists nodes in no fixed order.
    let name_of = |role: Role| -> std::collections::BTreeSet<_> {
        nodes
            .iter()
            .filter(|n| n.role() == role)
            .map(|n| n.label().unwrap_or_default().to_owned())
            .collect()
    };
    assert_eq!(
        name_of(Role::Button),
        ["Delete Buy milk".into(), "Edit".into()].into()
    );
    assert_eq!(
        name_of(Role::CheckBox),
        ["Buy milk".into(), "Mark all as complete".into()].into()
    );
    assert_eq!(name_of(Role::Switch), ["Dark mode".into()].into());
}

#[test]
fn aria_label_names_inputs_without_a_visible_label() {
    use super::{slider, text_edit};
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = theme();
    let (mut volume, mut query, mut note) = (0.5, String::new(), String::new());
    let nodes = nodes(&ctx, |ui| {
        let volume_label = slider::Options::default().aria_label("Volume");
        slider::render(
            ui,
            &mut volume,
            0.0..=1.0,
            slider::Style::new(&theme),
            volume_label,
        );
        let project = select::Options::default().aria_label("Project");
        select::render(
            ui,
            egui::Id::unique("project"),
            "Apple",
            select::Style::new(&theme, None, select::SelectSize::Md),
            project,
            |_| {},
        );
        let search = text_edit::Options::default()
            .placeholder("Type to search")
            .aria_label("Search");
        text_edit::render(
            ui,
            &mut query,
            text_edit::Style::new_outline_md(&theme),
            search,
        );
        let notes = text_edit::Options::default()
            .aria_label("Notes")
            .multiline(3);
        text_edit::render(
            ui,
            &mut note,
            text_edit::Style::new_outline_md(&theme),
            notes,
        );
    });
    let named = |role: Role| -> std::collections::BTreeSet<_> {
        nodes
            .iter()
            .filter(|n| n.role() == role)
            .map(|n| n.label().unwrap_or_default().to_owned())
            .collect()
    };
    assert_eq!(named(Role::Slider), ["Volume".into()].into());
    assert_eq!(named(Role::ComboBox), ["Project".into()].into());
    let combo = nodes.iter().find(|n| n.role() == Role::ComboBox).unwrap();
    assert_eq!(
        combo.value(),
        Some("Apple"),
        "the selection stays the value"
    );
    assert_eq!(
        named(Role::TextInput)
            .union(&named(Role::MultilineTextInput))
            .cloned()
            .collect::<Vec<_>>(),
        vec!["Notes".to_owned(), "Search".to_owned()]
    );
    let search = nodes.iter().find(|n| n.label() == Some("Search")).unwrap();
    assert_eq!(search.placeholder(), Some("Type to search"));
}

#[test]
fn is_invalid_marks_inputs_invalid() {
    use super::text_edit;
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let theme = theme();
    let (mut single, mut multi) = (String::new(), String::new());
    let nodes = nodes(&ctx, |ui| {
        let invalid = text_edit::Options::default().is_invalid(true);
        let style = text_edit::Style::new_outline_md(&theme);
        text_edit::render(ui, &mut single, style.clone(), invalid);
        text_edit::render(ui, &mut multi, style, invalid.multiline(3));
        select::render(
            ui,
            egui::Id::unique("project"),
            "",
            select::Style::new(&theme, None, select::SelectSize::Md),
            select::Options::default().is_invalid(true),
            |_| {},
        );
        // A valid input is not marked.
        text_edit::render(
            ui,
            &mut String::new(),
            text_edit::Style::new_outline_md(&theme),
            text_edit::Options::default().aria_label("Valid"),
        );
    });
    let invalid = |n: &Node| n.invalid() == Some(egui::accesskit::Invalid::True);
    for role in [Role::TextInput, Role::MultilineTextInput, Role::ComboBox] {
        assert!(
            nodes.iter().any(|n| n.role() == role && invalid(n)),
            "{role:?} is invalid"
        );
    }
    let valid = nodes.iter().find(|n| n.label() == Some("Valid")).unwrap();
    assert_eq!(valid.invalid(), None);
}
