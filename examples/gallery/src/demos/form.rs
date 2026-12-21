use super::{Draw, with_state};
use eframe::egui;
use egui_component::{
    components::{
        button::{Button, ButtonStyle},
        field::{Field, FieldDirection, FieldStyle},
        text_edit::{TextEdit, TextEditStyle},
    },
    form::Form,
    theme::ButtonVariant,
    toast::{Toast, ToastKind},
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui) {
    ui.set_width(320.0);
    let vertical = FieldStyle {
        direction: FieldDirection::Vertical,
        ..FieldStyle::builder().build(ui)
    };
    let full_width = TextEditStyle {
        width: Some(ui.available_width()),
        ..TextEditStyle::builder().build(ui)
    };
    with_state(ui, (String::new(), String::new()), |ui, (name, email)| {
        let result = Form::new("signup").show(ui, |form, ui| {
            form.field("name", name)
                .validate(|name| {
                    if name.trim().is_empty() {
                        Err("Enter your name".into())
                    } else {
                        Ok(())
                    }
                })
                .show(ui, |ui, name, invalid| {
                    Field::new("Name")
                        .style(vertical.clone())
                        .show(ui, |ui| {
                            ui.add(TextEdit::singleline(name).style(full_width.clone()).invalid(invalid))
                        })
                        .inner
                });
            form.field("email", email)
                .validate(|email| {
                    if email.contains('@') {
                        Ok(())
                    } else {
                        Err("Enter an email address".into())
                    }
                })
                .show(ui, |ui, email, invalid| {
                    Field::new("Email")
                        .style(vertical.clone())
                        .show(ui, |ui| {
                            let input = TextEdit::singleline(email)
                                .style(full_width.clone())
                                .hint_text("you@example.com")
                                .invalid(invalid);
                            ui.add(input)
                        })
                        .inner
                });
            ui.horizontal(|ui| {
                if ui.add(Button::new("Sign up")).clicked() {
                    form.request_submit();
                }
                let outline = ButtonStyle::builder().variant(ButtonVariant::Outline).build(ui);
                if ui.add(Button::new("Reset").style(outline)).clicked() {
                    form.request_reset();
                }
            });
        });
        if result.submitted {
            Toast::new(ToastKind::Success, format!("Welcome, {name}")).show(ui.ctx());
        }
        if result.reset_requested {
            name.clear();
            email.clear();
        }
    });
}
