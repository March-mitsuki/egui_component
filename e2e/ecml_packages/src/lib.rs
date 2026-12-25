//! A package built on another package: `<Bin>` is egcpkg_dnd's `<Droppable>` with a label
//! drawn by this package's own `<x-droppable>`, a widget name egcpkg_dnd and the test
//! application also register, to show that each package sees only its own widgets.
//! `<TextField>` is an input that the caller's validator checks inside a form, passed as an
//! `Option<Validator>` prop.
use egui::{Response, Ui};
use egui_component::ecml::{self, Cx, Package};

pub fn package<S: 'static>() -> Package<S> {
    E2e::package()
}

struct E2e;
#[ecml::widgets(dir = "ecml", depends = egcpkg_dnd::package(), enum_type = Tone)]
impl E2e {
    // Named after egcpkg_dnd's widget. A bound of its own does as well as `impl Any`.
    #[widget("droppable")]
    fn label<S: 'static>(ui: &mut Ui, _: &mut Cx<S>, label: String, tone: Tone) -> Response {
        ui.label(match tone {
            Tone::Plain => format!("e2e {label}"),
            Tone::Loud => format!("E2E {label}!"),
        })
    }
}
/// An enum of the package's own.
#[derive(ecml::Enum, Clone, Copy, PartialEq)]
enum Tone {
    Plain,
    Loud,
}
