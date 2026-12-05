//! A package built on another package: `<Bin>` is egcpkg_dnd's `<Droppable>` with a label
//! drawn by this package's own `<x-droppable>`, a widget name egcpkg_dnd and the test
//! application also register, to show that each package sees only its own widgets.
//! `<TextField>` is an input that the caller's validator checks inside a form, passed as an
//! `Option<Validator>` prop.
use egui_component::ecml::{self, Package};

pub fn package<S: 'static>() -> Package<S> {
    ecml::package!("ecml")
        .depends(egcpkg_dnd::package())
        .widget("droppable", |w| {
            w.prop::<String>("label")
                .show(|ui, cx| ui.label(format!("e2e {}", cx.prop::<String>("label"))))
        })
}
