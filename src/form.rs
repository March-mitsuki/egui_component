//! Forms can own drafts in egui's temporary storage or borrow application data.
//!
//! ```
//! use egui_component::form::Form;
//! fn editor(ui: &mut egui::Ui) {
//!     let result = Form::new("name_form").show::<String, _>(ui, |form, ui, name| {
//!         form.field(ui, "name", name,
//!             |ui, value, _invalid| ui.text_edit_singleline(value),
//!             |value| if value.trim().is_empty() {
//!                 Err("Name is required".into())
//!             } else { Ok(()) });
//!         form.submit_button(ui, "Save");
//!         form.reset_button(ui, "Reset");
//!     });
//!     if result.submitted {
//!         let validated_name = result.data;
//!         // Commit the validated draft here.
//!     }
//! }
//! ```
//!
//! `show` manages both draft and interaction state, resetting the draft to
//! `Default` on reset. `show_with_data` borrows application data without type
//! bounds; `show_with_state` also borrows interaction state. Borrowed drafts
//! must be restored by the caller when `reset_requested` is true.
//!
//! Use stable instance and field keys. Cached values live within one egui
//! Context and are not saved across restarts. Use `remove::<D>` to end a managed
//! editing session. This replaces the global `FORM_CONTEXT` registry.

use std::collections::{HashMap, HashSet};
use std::fmt::Display;
use std::str::FromStr;

use egui::{Id, Response, Ui};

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

/// A form instance, scoped to the parent UI's ID.
pub struct Form {
    id_salt: egui::IdSalt,
    submit_on_enter: bool,
}

impl Form {
    pub fn new(id_salt: impl egui::AsIdSalt) -> Self {
        Self {
            id_salt: egui::IdSalt::new(id_salt),
            submit_on_enter: true,
        }
    }

    /// Request submission when Enter ends editing in a registered single-line
    /// field; the field keeps focus afterwards. Enabled by default. Multiline inputs keep Enter for newlines, and
    /// Enter used to confirm an IME composition does not submit.
    pub fn submit_on_enter(mut self, submit_on_enter: bool) -> Self {
        self.submit_on_enter = submit_on_enter;
        self
    }

    pub fn id(&self, ui: &Ui) -> Id {
        ui.make_persistent_id(self.id_salt)
    }

    /// Request submission of the form with this [`id`](Self::id) from anywhere,
    /// such as a button outside its content; the next `show` or `show_with_data`
    /// handles it. Forms shown with `show_with_state` use
    /// [`FormState::request_submit`] instead.
    pub fn request_submit_id(ctx: &egui::Context, id: Id) {
        ctx.data_mut(|d| d.get_temp_mut_or_default::<FormState>(id).request_submit());
        ctx.request_repaint();
    }

    /// Request a reset of the form with this [`id`](Self::id) from anywhere; see
    /// [`request_submit_id`](Self::request_submit_id).
    pub fn request_reset_id(ctx: &egui::Context, id: Id) {
        ctx.data_mut(|d| d.get_temp_mut_or_default::<FormState>(id).request_reset());
        ctx.request_repaint();
    }

    /// Forget cached interaction state. Does not modify any draft.
    pub fn remove_state(&self, ui: &Ui) {
        let id = self.id(ui);
        ui.data_mut(|d| d.remove::<FormState>(id));
    }

    /// Forget a managed draft of type `D` and its cached interaction state.
    pub fn remove<D: 'static>(&self, ui: &Ui) {
        let id = self.id(ui);
        ui.data_mut(|d| {
            d.remove::<ManagedDraft<D>>(id);
            d.remove::<FormState>(id);
        });
    }

    /// Manage a draft and interaction state in egui, keyed by form ID and type.
    /// Returns a snapshot in `data`; reset restores `D::default()` automatically.
    /// No Context lock is held while running `content`.
    pub fn show<D, R>(
        self,
        ui: &mut Ui,
        content: impl FnOnce(&mut FormUi, &mut Ui, &mut D) -> R,
    ) -> FormResponse<R, D>
    where
        D: Default + Clone + Send + Sync + 'static,
    {
        let id = self.id(ui);
        let mut data = ui
            .data(|d| d.get_temp::<ManagedDraft<D>>(id))
            .map(|draft| draft.0)
            .unwrap_or_default();
        let result = self.show_with_data(ui, &mut data, content);
        if result.reset_requested {
            data = D::default();
        }
        ui.data_mut(|d| d.insert_temp(id, ManagedDraft(data.clone())));
        result.with_data(data)
    }

    /// Borrow a draft without requiring `Default`, `Clone`, or `Send + Sync`.
    /// Only lightweight interaction state is cloned from/to egui's temporary map.
    pub fn show_with_data<D, R>(
        self,
        ui: &mut Ui,
        data: &mut D,
        content: impl FnOnce(&mut FormUi, &mut Ui, &mut D) -> R,
    ) -> FormResponse<R> {
        let id = self.id(ui);
        let mut state = ui.data(|d| d.get_temp::<FormState>(id).unwrap_or_default());
        let result = self.show_with_state(ui, data, &mut state, content);
        ui.data_mut(|d| d.insert_temp(id, state));
        result
    }

    /// Use application-owned interaction state instead of the egui cache.
    pub fn show_with_state<D, R>(
        self,
        ui: &mut Ui,
        data: &mut D,
        state: &mut FormState,
        content: impl FnOnce(&mut FormUi, &mut Ui, &mut D) -> R,
    ) -> FormResponse<R> {
        let mut form = FormUi::begin(self.id(ui), std::mem::take(state), self.submit_on_enter);
        // Scope auto-generated widget IDs as well as field-state IDs.
        let inner = ui.push_id(form.id, |ui| content(&mut form, ui, data)).inner;
        let (response, form_state) = form.finish(ui.ctx());
        *state = form_state;
        response.with_inner(inner)
    }
}

// Wrapper prevents a managed `D = FormState` from colliding with interaction state.
#[derive(Clone)]
struct ManagedDraft<D>(D);

pub struct FormResponse<R, D = ()> {
    /// Snapshot of a managed draft after rendering/reset; `()` for borrowed drafts.
    pub data: D,
    pub inner: R,
    /// At least one registered field reported a change during this pass.
    pub changed: bool,
    /// All fields registered during this pass passed validation.
    pub valid: bool,
    pub submitted: bool,
    pub submit_requested: bool,
    /// Managed drafts reset automatically; borrowed drafts must be reset by the caller.
    pub reset_requested: bool,
    /// Current validation errors, including those not yet displayed.
    pub errors: HashMap<Id, String>,
}

impl<R, D> FormResponse<R, D> {
    fn with_data<T>(self, data: T) -> FormResponse<R, T> {
        FormResponse {
            data,
            inner: self.inner,
            changed: self.changed,
            valid: self.valid,
            submitted: self.submitted,
            submit_requested: self.submit_requested,
            reset_requested: self.reset_requested,
            errors: self.errors,
        }
    }

    fn with_inner<T>(self, inner: T) -> FormResponse<T, D> {
        FormResponse {
            data: self.data,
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

/// A form's content, passed to `show`'s closure. It holds the interaction state
/// while the form is drawn.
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
            // Fields rendered before the submit button show errors next pass.
            ctx.request_repaint();
        }
        let response = FormResponse {
            data: (),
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

    pub fn field_id(&self, key: impl egui::AsIdSalt) -> Id {
        self.id.with(key)
    }

    /// Render a field, then validate its updated value. Validation runs each pass;
    /// messages appear after focus loss or a submit attempt. `render` receives
    /// whether the field shows its error, to draw the control invalid, for example
    /// with `text_edit::Options::is_invalid`. Pressing Enter in a
    /// single-line input requests submission unless disabled with
    /// [`Form::submit_on_enter`]. Keys must be unique
    /// within a form. Hidden/unregistered fields do not participate in validation.
    pub fn field<V>(
        &mut self,
        ui: &mut Ui,
        key: impl egui::AsIdSalt,
        value: &mut V,
        render: impl FnOnce(&mut Ui, &mut V, bool) -> Response,
        validate: impl FnOnce(&V) -> Result<(), String>,
    ) -> Response {
        self.field_with_error(ui, key, value, render, validate, |ui, error| {
            ui.colored_label(ui.visuals().error_fg_color, error);
        })
    }

    /// Like `field`, with caller-provided error rendering for custom components.
    pub fn field_with_error<V>(
        &mut self,
        ui: &mut Ui,
        key: impl egui::AsIdSalt,
        value: &mut V,
        render: impl FnOnce(&mut Ui, &mut V, bool) -> Response,
        validate: impl FnOnce(&V) -> Result<(), String>,
        render_error: impl FnOnce(&mut Ui, &str),
    ) -> Response {
        let id = self.field_id(key);
        // Validation needs the value `render` writes, so the control is drawn from
        // the last pass's result; a repaint below settles any change.
        let invalid = self.shows_error(id, self.state.failed.contains(&id));
        let response = ui.push_id(id, |ui| render(ui, value, invalid)).inner;
        self.changed |= response.changed();
        if response.lost_focus() {
            self.state.touched.insert(id);
            // A single-line TextEdit surrenders focus on Enter; this is egui's
            // documented idiom for "editing finished with Enter".
            if self.submit_on_enter && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                self.request_submit();
                // Keep focus in the input after submitting, like an HTML form.
                response.request_focus();
            }
        }
        let result = validate(value);
        if self.shows_error(id, result.is_err()) != invalid {
            ui.ctx().request_repaint();
        }
        if let Err(error) = result {
            if self.shows_error(id, true) {
                let message = ui.scope(|ui| render_error(ui, &error)).response.id;
                // Like `aria-invalid` with `aria-describedby`: screen readers
                // announce the error together with the field.
                ui.ctx().accesskit_node_builder(response.id, |node| {
                    node.set_invalid(egui::accesskit::Invalid::True);
                    node.push_described_by(message.accesskit_id());
                });
            }
            self.errors.insert(id, error);
        }
        response
    }

    /// Whether a field that `failed` validation displays its error.
    fn shows_error(&self, id: Id, failed: bool) -> bool {
        failed && (self.state.submit_attempted || self.state.touched.contains(&id))
    }

    /// Register a submit action from any styled button or keyboard shortcut.
    pub fn request_submit(&mut self) {
        self.submit_requested = true;
    }

    pub fn submit_button(&mut self, ui: &mut Ui, label: impl Into<egui::WidgetText>) -> Response {
        let response = ui.button(label);
        if response.clicked() {
            self.request_submit();
        }
        response
    }

    /// Clear interaction state and ask the caller to reset its draft.
    pub fn request_reset(&mut self) {
        self.reset_requested = true;
    }

    pub fn reset_button(&mut self, ui: &mut Ui, label: impl Into<egui::WidgetText>) -> Response {
        let response = ui.button(label);
        if response.clicked() {
            self.request_reset();
        }
        response
    }
}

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

    #[test]
    fn managed_draft_survives_frames_resets_and_can_be_removed() {
        let ctx = egui::Context::default();
        for stage in 0..4 {
            ctx.run_ui(Default::default(), |ui| {
                let result = Form::new("managed").show::<String, _>(ui, |form, _, draft| {
                    match stage {
                        0 => {
                            assert!(draft.is_empty());
                            draft.push_str("Alice");
                        }
                        1 => {
                            assert_eq!(draft, "Alice");
                            form.request_submit();
                        }
                        2 => {
                            assert_eq!(draft, "Alice");
                            form.request_reset();
                        }
                        _ => assert!(draft.is_empty()),
                    }
                    123
                });
                assert_eq!(result.inner, 123);
                assert_eq!(result.data, if stage < 2 { "Alice" } else { "" });
                assert_eq!(result.submitted, stage == 1);
                assert_eq!(result.reset_requested, stage == 2);
                let other = Form::new("other").show::<String, _>(ui, |_, _, draft| {
                    assert!(draft.is_empty());
                });
                assert!(other.data.is_empty());
                if stage == 3 {
                    let id = Form::new("managed").id(ui);
                    Form::new("managed").remove::<String>(ui);
                    assert!(
                        ui.data(|d| d.get_temp::<ManagedDraft<String>>(id))
                            .is_none()
                    );
                    assert!(ui.data(|d| d.get_temp::<FormState>(id)).is_none());
                }
            })
            .textures_delta
            .clear();
        }
    }

    #[test]
    fn requests_from_outside_the_content_are_handled_on_the_next_show() {
        let ctx = egui::Context::default();
        let mut draft = String::new();
        let mut results = vec![];
        for stage in 0..4 {
            ctx.run_ui(Default::default(), |ui| {
                let id = Form::new("outside").id(ui);
                let result =
                    Form::new("outside").show_with_data(ui, &mut draft, |form, ui, draft| {
                        form.field(
                            ui,
                            "name",
                            draft,
                            |ui, value, invalid| {
                                // The last pass's result: stage 0 failed, stage 3 shows stage 2's.
                                assert_eq!(invalid, stage >= 1);
                                ui.text_edit_singleline(value)
                            },
                            |value| {
                                if value.is_empty() {
                                    Err("required".into())
                                } else {
                                    Ok(())
                                }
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
                    0 => Form::request_submit_id(ui.ctx(), id),
                    2 => {
                        draft.push_str("Alice");
                        Form::request_submit_id(ui.ctx(), id);
                    }
                    _ => {}
                }
                if stage == 3 {
                    Form::request_reset_id(ui.ctx(), id);
                }
            })
            .textures_delta
            .clear();
        }
        ctx.run_ui(Default::default(), |ui| {
            let result = Form::new("outside").show_with_data(ui, &mut draft, |_, _, _| {});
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
    fn borrowed_data_does_not_need_managed_storage_bounds() {
        // Rc<Cell<_>> is neither Send nor Sync.
        let mut data = std::rc::Rc::new(std::cell::Cell::new(7));
        let ctx = egui::Context::default();
        ctx.run_ui(Default::default(), |ui| {
            Form::new("borrowed").show_with_data(ui, &mut data, |_, _, value| {
                value.set(8);
            });
        })
        .textures_delta
        .clear();
        assert_eq!(data.get(), 8);
    }

    #[test]
    fn cached_state_is_scoped_to_form_and_context() {
        let ctx = egui::Context::default();
        let mut draft = String::new();
        ctx.run_ui(Default::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                let a = Form::new("a").id(ui);
                let b = Form::new("b").id(ui);
                let result = Form::new("a").show_with_data(ui, &mut draft, |form, ui, draft| {
                    // Submission before field registration must still validate all fields.
                    form.request_submit();
                    form.field(
                        ui,
                        "name",
                        draft,
                        |ui, value, _| ui.text_edit_singleline(value),
                        |_| Err("required".into()),
                    );
                });
                assert!(result.submit_requested);
                assert!(!result.submitted);
                assert!(!result.valid);
                assert_eq!(result.errors.len(), 1);
                Form::new("b").show_with_data(ui, &mut draft, |_, _, _| {});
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
    fn render_learns_whether_the_field_shows_its_error() {
        let ctx = egui::Context::default();
        let mut state = FormState::default();
        // Runs one pass and returns the `invalid` that `render` received.
        let mut pass = |draft: &mut String, submit: bool| {
            let mut invalid = None;
            ctx.run_ui(Default::default(), |ui| {
                Form::new("invalid").show_with_state(ui, draft, &mut state, |form, ui, draft| {
                    form.field(
                        ui,
                        "name",
                        draft,
                        |ui, value, is_invalid| {
                            invalid = Some(is_invalid);
                            ui.text_edit_singleline(value)
                        },
                        |value| {
                            if value.is_empty() {
                                Err("required".into())
                            } else {
                                Ok(())
                            }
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
    fn explicit_state_reset_wins_over_submit_without_modifying_draft() {
        let ctx = egui::Context::default();
        let mut state = FormState::default();
        let mut draft = 42;
        ctx.run_ui(Default::default(), |ui| {
            egui::CentralPanel::default().show(ui, |ui| {
                let result = Form::new("explicit").show_with_state(
                    ui,
                    &mut draft,
                    &mut state,
                    |form, _, _| {
                        form.request_submit();
                    },
                );
                assert!(result.submitted);
                assert!(state.submit_attempted());
                let result = Form::new("explicit").show_with_state(
                    ui,
                    &mut draft,
                    &mut state,
                    |form, _, _| {
                        form.request_submit();
                        form.request_reset();
                    },
                );
                assert!(result.reset_requested);
                assert!(!result.submitted);
                assert!(!state.submit_attempted());
                assert_eq!(draft, 42);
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
                        let result = Form::new("enter")
                            .submit_on_enter(submit_on_enter)
                            .show_with_data(ui, &mut draft, |form, ui, draft| {
                                let response = form.field(
                                    ui,
                                    "name",
                                    draft,
                                    |ui, value, _| {
                                        if multiline {
                                            ui.text_edit_multiline(value)
                                        } else {
                                            ui.text_edit_singleline(value)
                                        }
                                    },
                                    |_| Ok(()),
                                );
                                if pass == 0 {
                                    response.request_focus();
                                }
                                if pass == 3 {
                                    focused_after = response.has_focus();
                                }
                            });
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
