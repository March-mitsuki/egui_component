//! Packages: ECML components published in their own crate, with the Rust widgets they use.
use super::runtime::{Enum, EnumInfo};
use super::source::{Loader, PackageFiles};
use super::widget::{Widget, WidgetBuilder};
use std::collections::HashMap;

/// ECML files and Rust widgets from another crate, which templates import as
/// `import Name from "package/path.ecml"`. Make one with [`crate::ecml::package!`] in the
/// package's crate, and register it with [`Builder::package`](crate::ecml::Builder::package).
///
/// A package's files see only their own props, the package's own widgets, its
/// dependencies and `$theme`: never the application's bindings, handlers, lists or
/// widgets. Callers pass everything else in as props, so a package works in any app.
///
/// `#[ecml::widgets]` registers the functions an `impl` block marks `#[widget]`, as
/// [`Bind`](crate::ecml::Bind) describes: the parameters after `cx` are the widget's props. A
/// package does not know the application's state, so its widgets take a `Cx<impl Any>`. The
/// type only names the package, and gets a `package()` that makes it:
///
/// ```ignore
/// struct Dnd;
///
/// #[ecml::widgets(dir = "ecml")] // the crate's folder of .ecml files
/// impl Dnd {
///     #[widget(slots("default"), handlers(on_drop: fn()))]
///     fn droppable(
///         ui: &mut Ui,
///         cx: &mut Cx<impl Any>,
///         #[model] dropped: String,
///         group: String,
///     ) -> Response { /* ... */ }
/// }
///
/// pub fn package<S: 'static>() -> Package<S> {
///     Dnd::package()
/// }
/// ```
///
/// `depends = other_package::package()` and `enum_type = Status` are the methods below, as
/// often as needed. A package whose files are not a folder of its crate is made by hand, from
/// [`Package::inline`] or [`Package::dir`].
pub struct Package<S> {
    pub(super) name: String,
    pub(super) loader: Loader,
    pub(super) widgets: Vec<Widget<S>>,
    pub(super) enums: Vec<&'static EnumInfo>,
    pub(super) depends: Vec<Package<S>>,
}
impl<S: 'static> Package<S> {
    /// A package whose files are held in memory; add them with [`Package::with_file`].
    /// `name` is what imports write before the first `/`: the crate's name, as
    /// `CARGO_CRATE_NAME` spells it (`egcpkg_dnd`).
    pub fn inline(name: impl Into<String>) -> Self {
        Self::new(name.into(), Loader::Inline(HashMap::new()))
    }
    /// A package whose files are read from the folder `dir`, and reloaded after saves
    /// while a View that imports them is shown.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn dir(name: impl Into<String>, dir: impl Into<std::path::PathBuf>) -> Self {
        Self::new(name.into(), Loader::Dir(dir.into()))
    }
    fn new(name: String, loader: Loader) -> Self {
        Self {
            name,
            loader,
            widgets: vec![],
            enums: vec![],
            depends: vec![],
        }
    }
    /// Adds a file to an inline package, at `path` within it: imports reach it as
    /// `"<name>/<path>"`, and the package's own files as a relative path.
    ///
    /// # Panics
    ///
    /// On a [`Package::dir`], which reads its files from disk.
    pub fn with_file(mut self, path: impl Into<String>, text: impl Into<String>) -> Self {
        match &mut self.loader {
            Loader::Inline(files) => {
                files.insert(super::source::normalize(&path.into()), text.into());
            }
            #[cfg(not(target_arch = "wasm32"))]
            _ => panic!("Package::with_file is for inline packages; Package::dir reads from disk"),
        }
        self
    }
    /// A Rust widget the package's files draw as `<x-name>`, like
    /// [`Builder::widget`](crate::ecml::Builder::widget). Only this package's files see it,
    /// so its name never collides with the application's or another package's widgets.
    /// It does not know the application's state: it reads and writes through its props.
    pub fn widget(
        mut self,
        name: impl Into<String>,
        declare: impl FnOnce(WidgetBuilder<S>) -> Widget<S>,
    ) -> Self {
        self.widgets
            .push(declare(WidgetBuilder::new()).named(name.into()));
        self
    }
    /// An enum the package's files name as a type and write as `Type::Variant`, like
    /// [`Builder::enum_type`](crate::ecml::Builder::enum_type). Only this package's files
    /// see it; every enum its widgets use is registered here.
    pub fn enum_type<T: Enum>(mut self) -> Self {
        self.enums.push(T::INFO);
        self
    }
    /// Another package this one's files import. The View registers it too, once however
    /// many packages depend on it; the application's own files import it only if the
    /// application registers it as well.
    pub fn depends(mut self, package: Package<S>) -> Self {
        self.depends.push(package);
        self
    }
}

/// What one package's files see besides their imports.
pub(super) struct Scope {
    /// Where the package's widgets are in the View's widgets.
    pub widgets: std::ops::Range<usize>,
    pub enums: Vec<&'static EnumInfo>,
}
/// Every registered package and its dependencies, each once.
pub(super) struct Flat {
    pub files: Vec<PackageFiles>,
    /// Each package's widgets and enums.
    pub scopes: Vec<Scope>,
    /// The packages the application registered.
    pub roots: Vec<usize>,
}
/// Flattens `packages` and their dependencies, appending their widgets to `widgets`.
/// Two packages of one name must be the same package, as Cargo builds it once.
pub(super) fn flatten<S>(
    packages: Vec<Package<S>>,
    widgets: &mut Vec<Widget<S>>,
) -> Result<Flat, String> {
    let mut flat = Flat {
        files: vec![],
        scopes: vec![],
        roots: vec![],
    };
    for package in packages {
        let index = add(package, widgets, &mut flat)?;
        if flat.roots.contains(&index) {
            return Err(format!(
                "package '{}' is registered twice",
                flat.files[index].name
            ));
        }
        flat.roots.push(index);
    }
    // egui_component's own types, after every package's widgets so the ranges stay in
    // order; every file may import them.
    #[cfg_attr(not(feature = "markdown"), allow(unused_mut))]
    let mut files = HashMap::new();
    #[cfg(feature = "markdown")]
    files.insert(
        "markdown.ecml".to_owned(),
        include_str!("built_in/markdown.ecml").to_owned(),
    );
    flat.scopes.push(Scope {
        widgets: widgets.len()..widgets.len(),
        enums: crate::ecml::built_in_enums(),
    });
    flat.files.push(PackageFiles {
        name: super::source::BUILT_IN.to_owned(),
        loader: Loader::Inline(files),
        depends: vec![],
        anonymous: false,
    });
    Ok(flat)
}
fn add<S>(
    package: Package<S>,
    widgets: &mut Vec<Widget<S>>,
    flat: &mut Flat,
) -> Result<usize, String> {
    let Package {
        name,
        loader,
        widgets: own,
        enums,
        depends,
    } = package;
    if name == super::source::BUILT_IN {
        return Err(format!(
            "a package cannot be named '{name}': import type uses that name for egui_component's own enums"
        ));
    }
    if !super::parser::package_path(&format!("{name}/x")) {
        return Err(format!(
            "invalid package name '{name}'; a package is named after its crate, in lowercase letters, digits and _"
        ));
    }
    let mut deps = vec![];
    for dep in depends {
        let index = add(dep, widgets, flat)?;
        if !deps.contains(&index) {
            deps.push(index);
        }
    }
    let names: Vec<String> = own.iter().map(|w| w.name.clone()).collect();
    if let Some(index) = flat.files.iter().position(|p| p.name == name) {
        let same = flat.files[index].loader == loader
            && flat.files[index].depends == deps
            && widgets[flat.scopes[index].widgets.clone()]
                .iter()
                .map(|w| &w.name)
                .eq(names.iter())
            && flat.scopes[index].enums == enums;
        if !same {
            return Err(format!(
                "two different packages are named '{name}'; is Cargo building two versions of it?"
            ));
        }
        return Ok(index);
    }
    let start = widgets.len();
    widgets.extend(own);
    flat.scopes.push(Scope {
        widgets: start..widgets.len(),
        enums,
    });
    flat.files.push(PackageFiles {
        name,
        loader,
        depends: deps,
        anonymous: false,
    });
    Ok(flat.files.len() - 1)
}
