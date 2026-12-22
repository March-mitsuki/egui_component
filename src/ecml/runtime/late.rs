//! Registrations that name a list's rows by path, as `#[on("todos.remove")]` does. They
//! join their list when the view loads, once every list is registered.
use super::builder::{List, RowAction, RowBinding, RowValidator};
use crate::ecml::widget::Widget;
use std::any::{TypeId, type_name};

/// A type, and its name for messages.
#[derive(Clone, Copy)]
pub(super) struct Type {
    id: TypeId,
    name: &'static str,
}
impl Type {
    pub(super) fn of<T: 'static>() -> Self {
        Self {
            id: TypeId::of::<T>(),
            name: type_name::<T>(),
        }
    }
    pub(super) fn is<T: 'static>(self) -> bool {
        self.id == TypeId::of::<T>()
    }
    /// The name without its path, unless it has type arguments.
    pub(super) fn name(self) -> &'static str {
        match self.name.rsplit_once("::") {
            Some((_, name)) if !self.name.contains(['<', '(']) => name,
            _ => self.name,
        }
    }
}
/// The types a list was registered with.
pub(super) struct RowType {
    row: Type,
    own_key: Type,
    /// The key path of handlers that change the state.
    key_path: Type,
}
impl RowType {
    pub(super) fn of<T: 'static, K: 'static, Path: 'static>() -> Self {
        Self {
            row: Type::of::<T>(),
            own_key: Type::of::<K>(),
            key_path: Type::of::<Path>(),
        }
    }
}
pub(super) enum LateItem<S> {
    /// With the row type its getter takes.
    Binding(RowBinding<S>, Type),
    /// With the key type its handler takes.
    Action(RowAction<S>, Type),
    /// With the row type it takes.
    Validator(RowValidator<S>, Type),
    /// With the row type and the key type of its `RowCx`.
    Widget(Widget<S>, Type, Type),
    /// A mark that cannot be registered where it is, and why.
    Wrong(String),
}
pub(super) struct Late<S> {
    /// The lists leading to the rows, then the name: `todos.remove`.
    pub(super) path: String,
    pub(super) item: LateItem<S>,
    /// The type whose method this is.
    pub(super) of: Type,
}
/// Moves registrations into the lists they name, those of `lists`' own rows included.
/// `row` is the type of the row holding `lists`, or `None` for the state's.
pub(super) fn attach<S>(
    lists: &mut [List<S>],
    late: Vec<Late<S>>,
    row: Option<Type>,
) -> Result<(), String> {
    for Late { path, item, of } in late {
        let mark = match &item {
            LateItem::Binding(..) => "bind",
            LateItem::Action(..) => "on",
            LateItem::Validator(..) => "validator",
            LateItem::Widget(..) => "widget",
            LateItem::Wrong(message) => return Err(message.clone()),
        };
        let at = format!("#[{mark}(\"{path}\")] on {}", of.name());
        let (to, _) = path.rsplit_once('.').expect("a path has a list");
        if row.is_some() && to.contains('.') {
            return Err(format!(
                "{at} reaches past its own lists' rows, which only the state can: put it on the type of the row holding the last list"
            ));
        }
        let list = find(lists, to).map_err(|message| format!("{at}: {message}"))?;
        let own = &list.row_type;
        let key = if row.is_some() {
            own.own_key
        } else {
            own.key_path
        };
        let (rows, keys) = match &item {
            LateItem::Binding(_, row) | LateItem::Validator(_, row) => (Some(row), None),
            LateItem::Action(_, key) => (None, Some(key)),
            LateItem::Widget(_, row, key) => (Some(row), Some(key)),
            LateItem::Wrong(_) => (None, None),
        };
        for (what, takes, given) in [("rows", rows, own.row), ("keys", keys, key)] {
            if let Some(takes) = takes
                && takes.id != given.id
            {
                return Err(format!(
                    "{at} takes {}, but the {what} of '{to}' are {}",
                    takes.name(),
                    given.name()
                ));
            }
        }
        match item {
            LateItem::Binding(binding, _) => list.bindings.push(binding),
            LateItem::Action(action, _) => list.actions.push(action),
            LateItem::Validator(validator, _) => list.validators.push(validator),
            LateItem::Widget(widget, ..) => list.widgets.push(widget),
            LateItem::Wrong(_) => {}
        }
    }
    for list in lists {
        let late = std::mem::take(&mut list.late);
        attach(&mut list.lists, late, Some(list.row_type.row))?;
    }
    Ok(())
}
/// The list at a dotted path.
fn find<'a, S>(lists: &'a mut [List<S>], path: &str) -> Result<&'a mut List<S>, String> {
    let (first, rest) = match path.split_once('.') {
        Some((first, rest)) => (first, Some(rest)),
        None => (path, None),
    };
    let names: Vec<_> = lists.iter().map(|l| format!("'{}'", l.name)).collect();
    let Some(list) = lists.iter_mut().find(|list| list.name == first) else {
        return Err(match &names[..] {
            [] => format!("there is no list '{first}', nor any other"),
            names => format!(
                "there is no list '{first}'; the lists are {}",
                names.join(", ")
            ),
        });
    };
    match rest {
        Some(rest) => find(&mut list.lists, rest),
        None => Ok(list),
    }
}
