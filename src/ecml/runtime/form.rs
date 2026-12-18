//! `<form>` and the fields that validate in it, on the Rust `form` module: the state is
//! the draft, and `FormState` lives in egui memory under the form's identity.
use super::eval::{Access, Runtime};
use super::render::render;
use crate::ecml::template::{Kind, Node, Ref};
use crate::{
    components::text,
    form::{Form, FormState, FormUi},
    theme::Theme,
};

/// The memory id of a form's `FormState`, from the identity it is drawn under.
pub(super) fn state_id(base: egui::Id, key: egui::Id) -> egui::Id {
    base.with(key).with("ecml_form")
}

/// Draws a form's children top-down, like a block. `@submit` is queued once every field
/// it drew passes, and `@reset` on a reset; both only on the frame's first pass.
pub(super) fn render_form<S: 'static>(
    node: &Node,
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
) -> Option<egui::Response> {
    let Kind::Form {
        key,
        submit_on_enter,
        submit,
        reset,
        children,
    } = &node.kind
    else {
        unreachable!()
    };
    let id = state_id(rt.instance, *key);
    let state = ui.data(|d| d.get_temp::<FormState>(id).unwrap_or_default());
    let submit_on_enter = rt.boolean(access, submit_on_enter);
    rt.forms
        .push((id, FormUi::begin(id, state, submit_on_enter)));
    let inner = ui.vertical(|ui| {
        for child in children {
            render(child, ui, theme, rt, access);
        }
    });
    let (_, form) = rt.forms.pop().expect("pushed above");
    let (result, state) = form.finish(ui.ctx());
    // Only the first pass, which runs handlers, keeps what it did: a later pass would
    // otherwise take a request whose `@submit` could no longer run.
    if rt.first {
        ui.data_mut(|d| d.insert_temp(id, state));
        if let (true, Some(submit)) = (result.submitted, submit) {
            rt.handle(access, *submit);
        }
        if let (true, Some(reset)) = (result.reset_requested, reset) {
            rt.handle(access, *reset);
        }
    }
    Some(inner.response)
}

/// `$submit` or `$reset` for the form with this memory id: the form being drawn takes
/// it on this pass, any other on its next show.
pub(super) fn request<S>(rt: &mut Runtime<'_, S>, reset: bool, id: egui::Id) {
    match rt.forms.iter_mut().find(|(form, _)| *form == id) {
        Some((_, form)) if reset => form.request_reset(),
        Some((_, form)) => form.request_submit(),
        None if reset => Form::request_reset_id(&rt.ctx, id),
        None => Form::request_submit_id(&rt.ctx, id),
    }
}

/// A field with `validate` inside a form: the form validates it after drawing, shows
/// its error below it, and draws its control invalid while the error shows. Returns
/// the field's response, or `None` to draw it as a plain field (outside a form, as in a
/// Rust widget's slot drawn by a field's own control).
pub(super) fn render_field<S: 'static>(
    ui: &mut egui::Ui,
    theme: &Theme,
    rt: &mut Runtime<'_, S>,
    access: &mut Access<'_, S>,
    field_key: egui::Id,
    validate: Ref,
    draw: impl FnOnce(
        &mut egui::Ui,
        &mut Runtime<'_, S>,
        &mut Access<'_, S>,
    ) -> egui::InnerResponse<egui::Response>,
) -> Option<egui::Response> {
    // The form is taken off the stack while its field draws, so the field can reach
    // the runtime; a field inside this field's control sees no form.
    let (form_id, mut form) = rt.forms.pop()?;
    let error_style = text::TextStyle {
        size: theme.text_size.sm,
        color: theme.colors.red.normal(),
        ..text::TextStyle::of(theme, text::TextVariant::Body)
    };
    let mut whole = None;
    let column = ui.vertical(|ui| {
        let mut both = (&mut *rt, &mut *access);
        form.field_with_error(
            ui,
            field_key,
            &mut both,
            |ui, (rt, access), invalid| {
                rt.invalid = invalid;
                let response = draw(ui, rt, access);
                rt.invalid = false;
                whole = Some(response.response);
                response.inner
            },
            |(rt, access)| rt.check(access, validate),
            |ui, error| {
                ui.add(text::Text::new(error).style(error_style.clone()));
            },
        );
    });
    rt.forms.push((form_id, form));
    // The field itself, as without a form; the error below is not part of it.
    Some(whole.unwrap_or(column.response))
}
