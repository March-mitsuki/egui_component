//! Compiling parsed ECML files into the tree the runtime draws: registry names,
//! components, directives, and the type-checked attributes of each tag.
use super::{
    EnumInfo, Error, Value, ValueKind,
    parser::{Element, Prop, PropEntry, PropType},
    runtime::{Action, Binding, List, Validator},
    source::{Bundle, TypeSource, Unit},
    stack,
    style::{self, StyleNames, Ty},
    widget::{PropAccess, Widget},
};
use crate::theme::{
    self, AvatarSize, ButtonSize, ButtonVariant, SelectSize, SetColor, TextEditSize,
    TextEditVariant, TextSize, Theme,
};
use crate::{
    components::{drawer::Side, field::FieldDirection, text::TextVariant},
    font::FontWeight,
};
use egui::{Color32, Shadow};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

mod attrs;
mod compiler;
mod components;
mod containers;
mod expr;
mod literal;
#[cfg(feature = "markdown")]
mod markdown;
mod names;
mod node;
mod registry;
mod tags;
mod tree;
pub use tree::tag_attributes;

use compiler::*;
use expr::*;
pub(in crate::ecml) use literal::*;
pub(in crate::ecml) use node::*;
pub(in crate::ecml) use registry::*;
