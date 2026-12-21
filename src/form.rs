//! Forms: fields that validate, with submit and reset.
//!
//! [`Form::show`] draws a form's content like [`egui::Frame::show`]. Its closure gets
//! a [`FormUi`] to register fields on; the data stays yours, captured by the closure
//! as any egui content would be. Each field is a builder, like a widget:
//!
//! ```
//! use egui_component::components::button::Button;
//! use egui_component::components::text_edit::TextEdit;
//! use egui_component::form::Form;
//!
//! fn editor(ui: &mut egui::Ui, name: &mut String) {
//!     let result = Form::new("name_form").show(ui, |form, ui| {
//!         form.field("name", name)
//!             .validate(|value| {
//!                 if value.trim().is_empty() {
//!                     Err("Name is required".into())
//!                 } else {
//!                     Ok(())
//!                 }
//!             })
//!             .show(ui, |ui, value, invalid| {
//!                 ui.add(TextEdit::singleline(value).invalid(invalid))
//!             });
//!         if ui.add(Button::new("Save")).clicked() {
//!             form.request_submit();
//!         }
//!     });
//!     if result.submitted {
//!         // Commit the validated name here.
//!     }
//!     if result.reset_requested {
//!         name.clear();
//!     }
//! }
//! ```
//!
//! Errors show once a field loses focus or a submit is attempted. Interaction state
//! (which fields were touched, whether a submit was tried) lives in egui's temporary
//! memory under the form's id, or in a [`FormState`] you own with [`Form::state`].
//! Use stable form and field keys.

use std::collections::{HashMap, HashSet};
use std::fmt::Display;
use std::str::FromStr;

use egui::{Id, Response, Ui};

use crate::components::text::{Text, TextStyle, TextVariant};
use crate::theme::Theme;

/// How a field's error message looks: small text in the theme's red.
pub(crate) fn error_style(theme: &Theme) -> TextStyle {
    TextStyle {
        font: crate::font::Font::new(theme.text_size.sm, crate::font::FontWeight::Regular),
        color: theme.colors.red.normal(),
        ..TextStyle::of(theme, TextVariant::Body)
    }
}

/// Lightweight interaction state; contains no application data or async tasks.
#[derive(Clone, Debug, Default)]
pub struct FormState {
    touched: HashSet<Id>,
    submit_attempted: bool,
    /// Fields that failed validation on the last pass, so the next pass can draw
    /// them invalid before validating again.
    failed: HashSet<Id>,
    /// Requests made outside the form's content, handled when it is next shown.
    submit_pending: bool,
    reset_pending: bool,
}

impl FormState {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Request submission from outside the form's content, such as a dialog's
    /// footer. The next `show` validates every field and reports `submitted` if
    /// all pass, as [`FormUi::request_submit`] does.
    pub fn request_submit(&mut self) {
        self.submit_pending = true;
    }

    /// Request a reset from outside the form's content; the next `show` handles it
    /// as [`FormUi::request_reset`] does.
    pub fn request_reset(&mut self) {
        self.reset_pending = true;
    }

    pub fn submit_attempted(&self) -> bool {
        self.submit_attempted
    }
}

/// A form, scoped to the parent `Ui`'s id like other egui containers.
pub struct Form<'s> {
    id_salt: egui::IdSalt,
    submit_on_enter: bool,
    state: Option<&'s mut FormState>,
}

impl<'s> Form<'s> {
    pub fn new(id_salt: impl egui::AsIdSalt) -> Self {
        Self {
            id_salt: egui::IdSalt::new(id_salt),
            submit_on_enter: true,
            state: None,
        }
    }

    /// Request submission when Enter ends editing in a registered single-line
    /// field; the field keeps focus afterwards. Enabled by default. Multiline inputs
    /// keep Enter for newlines, and Enter used to confirm an IME composition does
    /// not submit.
    pub fn submit_on_enter(mut self, submit_on_enter: bool) -> Self {
        self.submit_on_enter = submit_on_enter;
        self
    }

    /// Keep the interaction state in `state` instead of egui's temporary memory,
    /// to reset it or request a submit from your own code.
    pub fn state(mut self, state: &'s mut FormState) -> Self {
        self.state = Some(state);
        self
    }

    pub fn id(&self, ui: &Ui) -> Id {
        ui.make_persistent_id(self.id_salt)
    }

    /// Request submission of the form with this [`id`](Self::id) from anywhere,
    /// such as a button in a dialog's footer; the next `show` handles it. A form
    /// with its own [`state`](Self::state) uses [`FormState::request_submit`].
    pub fn request_submit(ctx: &egui::Context, id: Id) {
        ctx.data_mut(|d| d.get_temp_mut_or_default::<FormState>(id).request_submit());
        ctx.request_repaint();
    }

    /// Request a reset of the form with this [`id`](Self::id) from anywhere; see
    /// [`request_submit`](Self::request_submit).
    pub fn request_reset(ctx: &egui::Context, id: Id) {
        ctx.data_mut(|d| d.get_temp_mut_or_default::<FormState>(id).request_reset());
        ctx.request_repaint();
    }

    /// Forget the interaction state kept in egui's memory. Your data is untouched.
    pub fn remove_state(&self, ui: &Ui) {
        let id = self.id(ui);
        ui.data_mut(|d| d.remove::<FormState>(id));
    }

    /// Draws the form's content. No `Context` lock is held while `add_contents` runs.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut FormUi, &mut Ui) -> R,
    ) -> FormResponse<R> {
        let id = self.id(ui);
        let submit_on_enter = self.submit_on_enter;
        let run = |ui: &mut Ui, state: &mut FormState| {
            let mut form = FormUi::begin(id, std::mem::take(state), submit_on_enter);
            // Scope auto-generated widget ids as well as field ids.
            let inner = ui.push_id(id, |ui| add_contents(&mut form, ui)).inner;
            let (response, kept) = form.finish(ui.ctx());
            *state = kept;
            response.with_inner(inner)
        };
        match self.state {
            Some(state) => run(ui, state),
            None => {
                let mut state = ui.data(|d| d.get_temp::<FormState>(id).unwrap_or_default());
                let response = run(ui, &mut state);
                ui.data_mut(|d| d.insert_temp(id, state));
                response
            }
        }
    }
}

/// What a pass of [`Form::show`] found.
pub struct FormResponse<R> {
    /// What the content closure returned.
    pub inner: R,
    /// At least one registered field reported a change during this pass.
    pub changed: bool,
    /// All fields registered during this pass passed validation.
    pub valid: bool,
    /// A submit was requested and every field passed: commit the data.
    pub submitted: bool,
    pub submit_requested: bool,
    /// A reset was requested: the interaction state is cleared; reset your data.
    pub reset_requested: bool,
    /// Current validation errors, including those not yet displayed.
    pub errors: HashMap<Id, String>,
}

impl<R> FormResponse<R> {
    fn with_inner<T>(self, inner: T) -> FormResponse<T> {
        FormResponse {
            inner,
            changed: self.changed,
            valid: self.valid,
            submitted: self.submitted,
            submit_requested: self.submit_requested,
            reset_requested: self.reset_requested,
            errors: self.errors,
        }
    }
}

/// A form's content, passed to [`Form::show`]'s closure. It holds the interaction
/// state while the form is drawn.
pub struct FormUi {
    id: Id,
    state: FormState,
    submit_on_enter: bool,
    errors: HashMap<Id, String>,
    changed: bool,
    submit_requested: bool,
    reset_requested: bool,
}

impl FormUi {
    /// Starts a pass of the form with this id, taking any request made outside it.
    pub(crate) fn begin(id: Id, mut state: FormState, submit_on_enter: bool) -> Self {
        let submit_requested = std::mem::take(&mut state.submit_pending);
        let reset_requested = std::mem::take(&mut state.reset_pending);
        // Known before the fields draw, so their errors show on this pass.
        state.submit_attempted |= submit_requested && !reset_requested;
        Self {
            id,
            state,
            submit_on_enter,
            errors: HashMap::new(),
            changed: false,
            submit_requested,
            reset_requested,
        }
    }

    /// Ends the pass: records the failed fields, handles submit and reset, and
    /// returns the result with the state to keep.
    pub(crate) fn finish(mut self, ctx: &egui::Context) -> (FormResponse<()>, FormState) {
        let valid = self.errors.is_empty();
        self.state.failed = self.errors.keys().copied().collect();
        if self.reset_requested {
            self.state.reset();
            ctx.request_repaint();
        } else if self.submit_requested {
            self.state.submit_attempted = true;
            // Fields drawn before the submit button show errors next pass.
            ctx.request_repaint();
        }
        let response = FormResponse {
            inner: (),
            changed: self.changed,
            valid,
            submitted: self.submit_requested && valid && !self.reset_requested,
            submit_requested: self.submit_requested,
            reset_requested: self.reset_requested,
            errors: self.errors,
        };
        (response, self.state)
    }

    /// The id of the field with this key, as in [`FormResponse::errors`].
    pub fn field_id(&self, key: impl egui::AsIdSalt) -> Id {
        self.id.with(key)
    }

    /// A field editing `value`, keyed uniquely within the form. Set how it validates
    /// and shows its error, then draw it with [`FormField::show`]. Fields that are
    /// not drawn this pass take no part in validation.
    pub fn field<'f, V>(
        &'f mut self,
        key: impl egui::AsIdSalt,
        value: &'f mut V,
    ) -> FormField<'f, V> {
        let id = self.field_id(key);
        FormField {
            form: self,
            id,
            value,
            validate: None,
            error_ui: None,
        }
    }

    /// Whether a field that `failed` validation displays its error.
    fn shows_error(&self, id: Id, failed: bool) -> bool {
        failed && (self.state.submit_attempted || self.state.touched.contains(&id))
    }

    /// Submit the form: every field validates, and `submitted` is reported if all
    /// pass. Call it from any button or keyboard shortcut.
    pub fn request_submit(&mut self) {
        self.submit_requested = true;
    }

    /// Clear interaction state and report `reset_requested`, for you to reset the data.
    pub fn request_reset(&mut self) {
        self.reset_requested = true;
    }
}

type Validate<'f, V> = Box<dyn FnOnce(&V) -> Result<(), String> + 'f>;
type ErrorUi<'f> = Box<dyn FnOnce(&mut Ui, &str) + 'f>;

/// One field of a form, from [`FormUi::field`].
#[must_use = "Draw the field with `show`"]
pub struct FormField<'f, V> {
    form: &'f mut FormUi,
    id: Id,
    value: &'f mut V,
    validate: Option<Validate<'f, V>>,
    error_ui: Option<ErrorUi<'f>>,
}

impl<'f, V> FormField<'f, V> {
    /// Checks the value after each pass; `Err` holds the message to show. Without
    /// it the field is always valid.
    pub fn validate(mut self, validate: impl FnOnce(&V) -> Result<(), String> + 'f) -> Self {
        self.validate = Some(Box::new(validate));
        self
    }

    /// Draws the error message; by default small text in the theme's red.
    pub fn error_ui(mut self, error_ui: impl FnOnce(&mut Ui, &str) + 'f) -> Self {
        self.error_ui = Some(Box::new(error_ui));
        self
    }

    /// Draws the control with `add_contents`, which gets the value and whether the
    /// field shows its error (to draw the control invalid, as with
    /// `TextEdit::invalid`), then validates. Pressing Enter in a single-line input
    /// requests submission unless the form turned that off with
    /// [`Form::submit_on_enter`].
    pub fn show(
        self,
        ui: &mut Ui,
        add_contents: impl FnOnce(&mut Ui, &mut V, bool) -> Response,
    ) -> Response {
        let Self {
            form,
            id,
            value,
            validate,
            error_ui,
        } = self;
        // Validation needs the value the control writes, so the control is drawn from
        // the last pass's result; a repaint below settles any change.
        let invalid = form.shows_error(id, form.state.failed.contains(&id));
        let response = ui.push_id(id, |ui| add_contents(ui, value, invalid)).inner;
        form.changed |= response.changed();
        if response.lost_focus() {
            form.state.touched.insert(id);
            // A single-line TextEdit gives up focus on Enter; this is egui's
            // documented idiom for "editing finished with Enter".
            if form.submit_on_enter && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                form.request_submit();
                // Keep focus in the input after submitting, like an HTML form.
                response.request_focus();
            }
        }
        let result = validate.map_or(Ok(()), |validate| validate(value));
        if form.shows_error(id, result.is_err()) != invalid {
            ui.ctx().request_repaint();
        }
        if let Err(error) = result {
            if form.shows_error(id, true) {
                let message = ui
                    .scope(|ui| match error_ui {
                        Some(error_ui) => error_ui(ui, &error),
                        None => {
                            let style = crate::theme::with_current(ui, error_style);
                            ui.add(Text::new(error.as_str()).style(style));
                        }
                    })
                    .response
                    .id;
                // Like `aria-invalid` with `aria-describedby`: screen readers
                // announce the error together with the field.
                ui.ctx().accesskit_node_builder(response.id, |node| {
                    node.set_invalid(egui::accesskit::Invalid::True);
                    node.push_described_by(message.accesskit_id());
                });
            }
            form.errors.insert(id, error);
        }
        response
    }
}

/// A number typed as text: the text stays as typed while it does not parse, so a
/// field can show the error.
#[derive(Debug, Default, Clone)]
pub struct Number<T> {
    raw: String,
    _marker: std::marker::PhantomData<T>,
}

impl<T> Number<T>
where
    T: FromStr + Display,
{
    pub fn new(value: T) -> Self {
        Self {
            raw: value.to_string(),
            _marker: std::marker::PhantomData,
        }
    }

    pub fn value(&self) -> Result<T, <T as FromStr>::Err> {
        self.raw.parse::<T>()
    }

    pub fn raw_mut(&mut self) -> &mut String {
        &mut self.raw
    }

    pub fn set_raw(&mut self, value: T) {
        self.raw = value.to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::ptr_arg)] // The type `validate` passes for a `String` field.
    fn required(value: &String) -> Result<(), String> {
        if value.is_empty() {
            Err("required".into())
        } else {
            Ok(())
        }
    }

    #[test]
    fn the_content_returns_through_inner_and_borrows_any_data() {
        // Rc<Cell<_>> is neither Send nor Sync; the form never stores the data.
        let data = std::rc::Rc::new(std::cell::Cell::new(7));
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |ui| {
            let result = Form::new("borrowed").show(ui, |_, _| {
                data.set(8);
                123
            });
            assert_eq!(result.inner, 123);
        })
        .textures_delta
        .clear();
        assert_eq!(data.get(), 8);
    }

    #[test]
    fn requests_from_outside_the_content_are_handled_on_the_next_show() {
        let ctx = egui::Context::default();
        let mut draft = String::new();
        let mut results = vec![];
        for stage in 0..4 {
            ctx.run_ui(Default::default(), |ui| {
                let id = Form::new("outside").id(ui);
                let result = Form::new("outside").show(ui, |form, ui| {
                    form.field("name", &mut draft).validate(required).show(
                        ui,
                        |ui, value, invalid| {
                            // The last pass's result: stage 0 failed, stage 3 shows stage 2's.
                            assert_eq!(invalid, stage >= 1);
                            ui.text_edit_singleline(value)
                        },
                    );
                });
                results.push((
                    result.submit_requested,
                    result.submitted,
                    result.reset_requested,
                ));
                // Like a button drawn after the form, such as in a dialog's footer.
                match stage {
                    0 => Form::request_submit(ui.ctx(), id),
                    2 => {
                        draft.push_str("Alice");
                        Form::request_submit(ui.ctx(), id);
                    }
                    _ => {}
                }
                if stage == 3 {
                    Form::request_reset(ui.ctx(), id);
                }
            })
            .textures_delta
            .clear();
        }
        ctx.run_ui(Default::default(), |ui| {
            let result = Form::new("outside").show(ui, |_, _| {});
            assert!(result.reset_requested);
            assert!(!ui.data(|d| {
                d.get_temp::<FormState>(Form::new("outside").id(ui))
                    .unwrap()
                    .submit_attempted()
            }));
        })
        .textures_delta
        .clear();
        // The empty draft fails on stage 1 and shows its error; the filled one submits.
        assert_eq!(
            results,
            [
                (false, false, false),
                (true, false, false),
                (false, false, false),
                (true, true, false)
            ]
        );
    }

    #[test]
    fn cached_state_is_scoped_to_form_and_context() {
        let ctx = egui::Context::default();
        let mut draft = String::new();
        ctx.run_ui(Default::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                let a = Form::new("a").id(ui);
                let b = Form::new("b").id(ui);
                let result = Form::new("a").show(ui, |form, ui| {
                    // Submission before field registration must still validate all fields.
                    form.request_submit();
                    form.field("name", &mut draft)
                        .validate(|_| Err("required".into()))
                        .show(ui, |ui, value, _| ui.text_edit_singleline(value));
                });
                assert!(result.submit_requested);
                assert!(!result.submitted);
                assert!(!result.valid);
                assert_eq!(result.errors.len(), 1);
                Form::new("b").show(ui, |_, _| {});
                assert!(ui.data(|d| d.get_temp::<FormState>(a).unwrap().submit_attempted()));
                assert!(!ui.data(|d| d.get_temp::<FormState>(b).unwrap().submit_attempted()));
                assert!(
                    egui::Context::default()
                        .data(|d| d.get_temp::<FormState>(a))
                        .is_none()
                );
                Form::new("a").remove_state(ui);
                assert!(ui.data(|d| d.get_temp::<FormState>(a)).is_none());
            });
        })
        .textures_delta
        .clear();
    }

    #[test]
    fn a_field_learns_whether_it_shows_its_error() {
        let ctx = egui::Context::default();
        let mut state = FormState::default();
        // Runs one pass and returns the `invalid` that the field's content received.
        let mut pass = |draft: &mut String, submit: bool| {
            let mut invalid = None;
            ctx.run_ui(Default::default(), |ui| {
                Form::new("invalid").state(&mut state).show(ui, |form, ui| {
                    form.field("name", draft).validate(required).show(
                        ui,
                        |ui, value, is_invalid| {
                            invalid = Some(is_invalid);
                            ui.text_edit_singleline(value)
                        },
                    );
                    if submit {
                        form.request_submit();
                    }
                });
            })
            .textures_delta
            .clear();
            invalid.unwrap()
        };
        let mut draft = String::new();
        assert!(!pass(&mut draft, false), "untouched, nothing shown");
        assert!(
            !pass(&mut draft, true),
            "the submit shows errors from the next pass"
        );
        assert!(pass(&mut draft, false), "with its message");
        draft.push('a');
        assert!(
            pass(&mut draft, false),
            "the last pass's result until validated"
        );
        assert!(!pass(&mut draft, false), "then fixed");
        draft.clear();
        assert!(!pass(&mut draft, false));
        assert!(pass(&mut draft, false), "fails again after submitting once");
    }

    #[test]
    fn a_custom_error_ui_draws_the_message() {
        let ctx = egui::Context::default();
        let mut draft = String::new();
        let mut shown = None;
        for _ in 0..2 {
            ctx.run_ui(Default::default(), |ui| {
                Form::new("custom").show(ui, |form, ui| {
                    form.request_submit();
                    form.field("name", &mut draft)
                        .validate(required)
                        .error_ui(|ui, error| {
                            shown = Some(error.to_owned());
                            ui.label(error);
                        })
                        .show(ui, |ui, value, _| ui.text_edit_singleline(value));
                });
            })
            .textures_delta
            .clear();
        }
        assert_eq!(shown.as_deref(), Some("required"));
    }

    #[test]
    fn own_state_reset_wins_over_submit() {
        let ctx = egui::Context::default();
        let mut state = FormState::default();
        ctx.run_ui(Default::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                let result = Form::new("explicit")
                    .state(&mut state)
                    .show(ui, |form, _| form.request_submit());
                assert!(result.submitted);
                assert!(state.submit_attempted());
                let result = Form::new("explicit").state(&mut state).show(ui, |form, _| {
                    form.request_submit();
                    form.request_reset();
                });
                assert!(result.reset_requested);
                assert!(!result.submitted);
                assert!(!state.submit_attempted());
                assert!(
                    ui.data(|d| d.get_temp::<FormState>(Form::new("explicit").id(ui)))
                        .is_none()
                );
            });
        })
        .textures_delta
        .clear();
    }

    #[test]
    fn enter_in_single_line_field_submits_unless_disabled() {
        let enter = || egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        // Returns whether the Enter pass reported `submitted`.
        let run = |multiline: bool, submit_on_enter: bool| {
            let ctx = egui::Context::default();
            let mut draft = String::from("Alice");
            let mut submitted = false;
            let mut focused_after = false;
            for pass in 0..4 {
                let events = if pass == 2 { vec![enter()] } else { vec![] };
                ctx.run_ui(
                    egui::RawInput {
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        let result = Form::new("enter").submit_on_enter(submit_on_enter).show(
                            ui,
                            |form, ui| {
                                let response =
                                    form.field("name", &mut draft).show(ui, |ui, value, _| {
                                        if multiline {
                                            ui.text_edit_multiline(value)
                                        } else {
                                            ui.text_edit_singleline(value)
                                        }
                                    });
                                if pass == 0 {
                                    response.request_focus();
                                }
                                if pass == 3 {
                                    focused_after = response.has_focus();
                                }
                            },
                        );
                        if pass == 2 {
                            submitted = result.submitted;
                        }
                    },
                )
                .textures_delta
                .clear();
            }
            (submitted, draft, focused_after)
        };
        assert_eq!(
            run(false, true),
            (true, "Alice".into(), true),
            "submits and keeps focus"
        );
        assert_eq!(
            run(false, false),
            (false, "Alice".into(), false),
            "Enter only ends editing when disabled"
        );
        let (submitted, draft, focused) = run(true, true);
        assert!(!submitted && focused);
        assert_eq!(draft, "Alice\n", "multiline keeps Enter for newlines");
    }
}
