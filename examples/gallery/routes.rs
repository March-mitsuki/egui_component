use egui_component_router::{PathPattern, Route};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentGroup {
    Actions,
    Inputs,
    Layout,
    Content,
    Identity,
    Feedback,
}
impl ComponentGroup {
    pub const ALL: [Self; 6] = [
        Self::Actions,
        Self::Inputs,
        Self::Layout,
        Self::Content,
        Self::Identity,
        Self::Feedback,
    ];
    pub fn label(self, locale: crate::i18n::Locale) -> &'static str {
        locale.text(match self {
            Self::Actions => "groups:actions",
            Self::Inputs => "groups:inputs",
            Self::Layout => "groups:layout",
            Self::Content => "groups:content",
            Self::Identity => "groups:identity",
            Self::Feedback => "groups:feedback",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Component {
    SegmentedControl,
    ColorPicker,
    Calendar,
    DatePicker,
    Slider,
    Progress,
    Accordion,
    Avatar,
    Button,
    Card,
    Checkbox,
    Code,
    Dialog,
    Drawer,
    Divider,
    Field,
    Form,
    Icon,
    IconButton,
    IconMenuButton,
    Link,
    MenuButton,
    Navigation,
    ScrollArea,
    VirtualList,
    Select,
    Separator,
    Switch,
    Text,
    TextEdit,
    Toast,
    Tooltip,
}
impl Component {
    pub const ALL: &'static [Self] = &[
        Self::Accordion,
        Self::Avatar,
        Self::Button,
        Self::Card,
        Self::Checkbox,
        Self::Code,
        Self::ColorPicker,
        Self::Calendar,
        Self::DatePicker,
        Self::Dialog,
        Self::Drawer,
        Self::Divider,
        Self::Field,
        Self::Form,
        Self::Icon,
        Self::IconButton,
        Self::IconMenuButton,
        Self::Link,
        Self::MenuButton,
        Self::Navigation,
        Self::ScrollArea,
        Self::VirtualList,
        Self::SegmentedControl,
        Self::Select,
        Self::Separator,
        Self::Slider,
        Self::Progress,
        Self::Switch,
        Self::Text,
        Self::TextEdit,
        Self::Toast,
        Self::Tooltip,
    ];
    pub fn slug(self) -> &'static str {
        match self {
            Self::Progress => "progress",
            Self::Slider => "slider",
            Self::ColorPicker => "color-picker",
            Self::Calendar => "calendar",
            Self::DatePicker => "date-picker",
            Self::SegmentedControl => "segmented-control",
            Self::Accordion => "accordion",
            Self::Avatar => "avatar",
            Self::Button => "button",
            Self::Card => "card",
            Self::Checkbox => "checkbox",
            Self::Code => "code",
            Self::Dialog => "dialog",
            Self::Drawer => "drawer",
            Self::Divider => "divider",
            Self::Field => "field",
            Self::Form => "form",
            Self::Icon => "icon",
            Self::IconButton => "icon-button",
            Self::IconMenuButton => "icon-menu-button",
            Self::Link => "link",
            Self::MenuButton => "menu-button",
            Self::Navigation => "navigation",
            Self::ScrollArea => "scroll-area",
            Self::VirtualList => "virtual-list",
            Self::Select => "select",
            Self::Separator => "separator",
            Self::Switch => "switch",
            Self::Text => "text",
            Self::TextEdit => "text-edit",
            Self::Toast => "toast",
            Self::Tooltip => "tooltip",
        }
    }
    pub fn name(self, locale: crate::i18n::Locale) -> &'static str {
        match self {
            Self::Progress => locale.text("component.progress:name"),
            Self::Slider => locale.text("component.slider:name"),
            Self::ColorPicker => locale.text("component.colorPicker:name"),
            Self::Calendar => locale.text("component.calendar:name"),
            Self::DatePicker => locale.text("component.datePicker:name"),
            Self::SegmentedControl => locale.text("component.segmentedControl:name"),
            Self::Accordion => locale.text("component.accordion:name"),
            Self::Avatar => locale.text("component.avatar:name"),
            Self::Button => locale.text("component.button:name"),
            Self::Card => locale.text("component.card:name"),
            Self::Checkbox => locale.text("component.checkbox:name"),
            Self::Code => locale.text("component.code:name"),
            Self::Dialog => locale.text("component.dialog:name"),
            Self::Drawer => locale.text("component.drawer:name"),
            Self::Divider => locale.text("component.divider:name"),
            Self::Field => locale.text("component.field:name"),
            Self::Form => locale.text("component.form:name"),
            Self::Icon => locale.text("component.icon:name"),
            Self::IconButton => locale.text("component.iconButton:name"),
            Self::IconMenuButton => locale.text("component.iconMenuButton:name"),
            Self::Link => locale.text("component.link:name"),
            Self::MenuButton => locale.text("component.menuButton:name"),
            Self::Navigation => locale.text("component.navigation:name"),
            Self::ScrollArea => locale.text("component.scrollArea:name"),
            Self::VirtualList => locale.text("component.virtualList:name"),
            Self::Select => locale.text("component.select:name"),
            Self::Separator => locale.text("component.separator:name"),
            Self::Switch => locale.text("component.switch:name"),
            Self::Text => locale.text("component.text:name"),
            Self::TextEdit => locale.text("component.textEdit:name"),
            Self::Toast => locale.text("component.toast:name"),
            Self::Tooltip => locale.text("component.tooltip:name"),
        }
    }
    pub fn group(self) -> ComponentGroup {
        match self {
            Self::Progress => ComponentGroup::Feedback,
            Self::Slider => ComponentGroup::Inputs,
            Self::ColorPicker => ComponentGroup::Inputs,
            Self::Calendar => ComponentGroup::Inputs,
            Self::DatePicker => ComponentGroup::Inputs,
            Self::SegmentedControl => ComponentGroup::Inputs,
            Self::Accordion => ComponentGroup::Layout,
            Self::Avatar => ComponentGroup::Identity,
            Self::Button => ComponentGroup::Actions,
            Self::Card => ComponentGroup::Layout,
            Self::Checkbox => ComponentGroup::Inputs,
            Self::Code => ComponentGroup::Content,
            Self::Dialog => ComponentGroup::Feedback,
            Self::Drawer => ComponentGroup::Feedback,
            Self::Divider => ComponentGroup::Layout,
            Self::Field => ComponentGroup::Inputs,
            Self::Form => ComponentGroup::Inputs,
            Self::Icon => ComponentGroup::Content,
            Self::IconButton => ComponentGroup::Actions,
            Self::IconMenuButton => ComponentGroup::Actions,
            Self::Link => ComponentGroup::Actions,
            Self::MenuButton => ComponentGroup::Actions,
            Self::Navigation => ComponentGroup::Layout,
            Self::ScrollArea => ComponentGroup::Layout,
            Self::VirtualList => ComponentGroup::Layout,
            Self::Select => ComponentGroup::Inputs,
            Self::Separator => ComponentGroup::Layout,
            Self::Switch => ComponentGroup::Inputs,
            Self::Text => ComponentGroup::Content,
            Self::TextEdit => ComponentGroup::Inputs,
            Self::Toast => ComponentGroup::Feedback,
            Self::Tooltip => ComponentGroup::Feedback,
        }
    }
    pub fn description(self, locale: crate::i18n::Locale) -> &'static str {
        match self {
            Self::Progress => locale.text("component.progress:description"),
            Self::Slider => locale.text("component.slider:description"),
            Self::ColorPicker => locale.text("component.colorPicker:description"),
            Self::Calendar => locale.text("component.calendar:description"),
            Self::DatePicker => locale.text("component.datePicker:description"),
            Self::SegmentedControl => locale.text("component.segmentedControl:description"),
            Self::Accordion => locale.text("component.accordion:description"),
            Self::Avatar => locale.text("component.avatar:description"),
            Self::Button => locale.text("component.button:description"),
            Self::Card => locale.text("component.card:description"),
            Self::Checkbox => locale.text("component.checkbox:description"),
            Self::Code => locale.text("component.code:description"),
            Self::Dialog => locale.text("component.dialog:description"),
            Self::Drawer => locale.text("component.drawer:description"),
            Self::Divider => locale.text("component.divider:description"),
            Self::Field => locale.text("component.field:description"),
            Self::Form => locale.text("component.form:description"),
            Self::Icon => locale.text("component.icon:description"),
            Self::IconButton => locale.text("component.iconButton:description"),
            Self::IconMenuButton => locale.text("component.iconMenuButton:description"),
            Self::Link => locale.text("component.link:description"),
            Self::MenuButton => locale.text("component.menuButton:description"),
            Self::Navigation => locale.text("component.navigation:description"),
            Self::ScrollArea => locale.text("component.scrollArea:description"),
            Self::VirtualList => locale.text("component.virtualList:description"),
            Self::Select => locale.text("component.select:description"),
            Self::Separator => locale.text("component.separator:description"),
            Self::Switch => locale.text("component.switch:description"),
            Self::Text => locale.text("component.text:description"),
            Self::TextEdit => locale.text("component.textEdit:description"),
            Self::Toast => locale.text("component.toast:description"),
            Self::Tooltip => locale.text("component.tooltip:description"),
        }
    }
    pub fn source(self) -> &'static str {
        match self {
            Self::Progress => include_str!("pages/progress.rs"),
            Self::Slider => include_str!("pages/slider.rs"),
            Self::ColorPicker => include_str!("pages/color_picker.rs"),
            Self::Calendar => include_str!("pages/calendar.rs"),
            Self::DatePicker => include_str!("pages/date_picker.rs"),
            Self::SegmentedControl => include_str!("pages/segmented_control.rs"),
            Self::Accordion => include_str!("pages/accordion.rs"),
            Self::Avatar => include_str!("pages/avatar.rs"),
            Self::Button => include_str!("pages/button.rs"),
            Self::Card => include_str!("pages/card.rs"),
            Self::Checkbox => include_str!("pages/checkbox.rs"),
            Self::Code => include_str!("pages/code.rs"),
            Self::Dialog => include_str!("pages/dialog.rs"),
            Self::Drawer => include_str!("pages/drawer.rs"),
            Self::Divider => include_str!("pages/divider.rs"),
            Self::Field => include_str!("pages/field.rs"),
            Self::Form => include_str!("pages/form.rs"),
            Self::Icon => include_str!("pages/icon.rs"),
            Self::IconButton => include_str!("pages/icon_button.rs"),
            Self::IconMenuButton => include_str!("pages/icon_menu_button.rs"),
            Self::Link => include_str!("pages/link.rs"),
            Self::MenuButton => include_str!("pages/menu_button.rs"),
            Self::Navigation => include_str!("pages/navigation.rs"),
            Self::ScrollArea => include_str!("pages/scroll_area.rs"),
            Self::VirtualList => include_str!("pages/virtual_list.rs"),
            Self::Select => include_str!("pages/select.rs"),
            Self::Separator => include_str!("pages/separator.rs"),
            Self::Switch => include_str!("pages/switch.rs"),
            Self::Text => include_str!("pages/text.rs"),
            Self::TextEdit => include_str!("pages/text_edit.rs"),
            Self::Toast => include_str!("pages/toast.rs"),
            Self::Tooltip => include_str!("pages/tooltip.rs"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Doc {
    GettingStarted,
    Styling,
    Theming,
    Routing,
    Ecml,
}
impl Doc {
    pub const ALL: &'static [Self] = &[
        Self::GettingStarted,
        Self::Styling,
        Self::Theming,
        Self::Routing,
        Self::Ecml,
    ];
    pub fn slug(self) -> &'static str {
        match self {
            Self::GettingStarted => "getting-started",
            Self::Styling => "styling",
            Self::Theming => "theming",
            Self::Routing => "routing",
            Self::Ecml => "ecml",
        }
    }
    pub fn title(self, locale: crate::i18n::Locale) -> &'static str {
        match self {
            Self::GettingStarted => locale.text("doc.gettingStarted:title"),
            Self::Styling => locale.text("doc.styling:title"),
            Self::Theming => locale.text("doc.theming:title"),
            Self::Routing => locale.text("doc.routing:title"),
            Self::Ecml => locale.text("doc.ecml:title"),
        }
    }
    pub fn description(self, locale: crate::i18n::Locale) -> &'static str {
        match self {
            Self::GettingStarted => locale.text("doc.gettingStarted:description"),
            Self::Styling => locale.text("doc.styling:description"),
            Self::Theming => locale.text("doc.theming:description"),
            Self::Routing => locale.text("doc.routing:description"),
            Self::Ecml => locale.text("doc.ecml:description"),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EcmlGroup {
    Basics,
    Tags,
    Runtime,
}
impl EcmlGroup {
    pub const ALL: [Self; 3] = [Self::Basics, Self::Tags, Self::Runtime];
    pub fn label(self, locale: crate::i18n::Locale) -> &'static str {
        locale.text(match self {
            Self::Basics => "ecml.group:basics",
            Self::Tags => "ecml.group:tags",
            Self::Runtime => "ecml.group:runtime",
        })
    }
}

/// One page of the ECML guide; its example and live demo live in `ecml_docs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EcmlTopic {
    QuickStart,
    Bindings,
    Syntax,
    Loops,
    NestedLoops,
    Conditionals,
    Styling,
    Optional,
    Components,
    RustWidgets,
    Text,
    Button,
    IconButton,
    Link,
    TextEdit,
    Switch,
    Checkbox,
    SegmentedControl,
    Select,
    Slider,
    Field,
    Form,
    Dialog,
    Drawer,
    Progress,
    Icon,
    Avatar,
    Layout,
    Frame,
    Card,
    ScrollArea,
    VirtualList,
    Separator,
    Template,
    Slot,
    Sources,
    Diagnostics,
}
impl EcmlTopic {
    /// Reading order: the sidebar and previous/next links follow it.
    pub const ALL: &'static [Self] = &[
        Self::QuickStart,
        Self::Bindings,
        Self::Syntax,
        Self::Loops,
        Self::NestedLoops,
        Self::Conditionals,
        Self::Styling,
        Self::Optional,
        Self::Components,
        Self::RustWidgets,
        Self::Text,
        Self::Button,
        Self::IconButton,
        Self::Link,
        Self::TextEdit,
        Self::Switch,
        Self::Checkbox,
        Self::SegmentedControl,
        Self::Select,
        Self::Slider,
        Self::Field,
        Self::Form,
        Self::Dialog,
        Self::Drawer,
        Self::Progress,
        Self::Icon,
        Self::Avatar,
        Self::Layout,
        Self::Frame,
        Self::Card,
        Self::ScrollArea,
        Self::VirtualList,
        Self::Separator,
        Self::Template,
        Self::Slot,
        Self::Sources,
        Self::Diagnostics,
    ];
    pub fn slug(self) -> &'static str {
        match self {
            Self::QuickStart => "quick-start",
            Self::Bindings => "bindings",
            Self::Syntax => "syntax",
            Self::Text => "text",
            Self::Button => "button",
            Self::IconButton => "icon-button",
            Self::Link => "link",
            Self::SegmentedControl => "segmented-control",
            Self::Select => "select",
            Self::Slider => "slider",
            Self::Field => "field",
            Self::Form => "form",
            Self::Dialog => "dialog",
            Self::Drawer => "drawer",
            Self::Progress => "progress",
            Self::Icon => "icon",
            Self::Avatar => "avatar",
            Self::TextEdit => "text-edit",
            Self::Switch => "switch",
            Self::Checkbox => "checkbox",
            Self::Layout => "layout",
            Self::Frame => "frame",
            Self::Card => "card",
            Self::ScrollArea => "scroll-area",
            Self::VirtualList => "virtual-list",
            Self::Separator => "separator",
            Self::Loops => "loops",
            Self::NestedLoops => "nested-loops",
            Self::Conditionals => "conditionals",
            Self::Styling => "dynamic-styling",
            Self::Optional => "optional-values",
            Self::Components => "components",
            Self::RustWidgets => "rust-widgets",
            Self::Template => "template",
            Self::Slot => "slot",
            Self::Sources => "hot-reload",
            Self::Diagnostics => "diagnostics",
        }
    }
    pub fn group(self) -> EcmlGroup {
        match self {
            Self::QuickStart
            | Self::Bindings
            | Self::Syntax
            | Self::Loops
            | Self::NestedLoops
            | Self::Conditionals
            | Self::Styling
            | Self::Optional
            | Self::Components
            | Self::RustWidgets => EcmlGroup::Basics,
            Self::Text
            | Self::Button
            | Self::IconButton
            | Self::Link
            | Self::SegmentedControl
            | Self::Select
            | Self::Slider
            | Self::Field
            | Self::Form
            | Self::Dialog
            | Self::Drawer
            | Self::Progress
            | Self::Icon
            | Self::Avatar
            | Self::TextEdit
            | Self::Switch
            | Self::Checkbox
            | Self::Layout
            | Self::Frame
            | Self::Card
            | Self::ScrollArea
            | Self::VirtualList
            | Self::Separator
            | Self::Template
            | Self::Slot => EcmlGroup::Tags,
            Self::Sources | Self::Diagnostics => EcmlGroup::Runtime,
        }
    }
    /// The tag a Tags page documents; its title is the tag name, never translated.
    pub fn tag(self) -> Option<&'static str> {
        Some(match self {
            Self::Text => "text",
            Self::Button => "button",
            Self::IconButton => "icon_button",
            Self::Link => "link",
            Self::SegmentedControl => "segmented_control",
            Self::Select => "select",
            Self::Slider => "slider",
            Self::Field => "field",
            Self::Form => "form",
            Self::Dialog => "dialog",
            Self::Drawer => "drawer",
            Self::Progress => "progress",
            Self::Icon => "icon",
            Self::Avatar => "avatar",
            Self::TextEdit => "text_edit",
            Self::Switch => "switch",
            Self::Checkbox => "checkbox",
            Self::Layout => "layout",
            Self::Frame => "frame",
            Self::Card => "card",
            Self::ScrollArea => "scroll_area",
            Self::VirtualList => "virtual_list",
            Self::Separator => "separator",
            Self::Template => "template",
            Self::Slot => "slot",
            _ => return None,
        })
    }
    pub fn title(self, locale: crate::i18n::Locale) -> &'static str {
        if let Some(tag) = self.tag() {
            return tag;
        }
        locale.text(match self {
            Self::QuickStart => "ecml.quickStart:title",
            Self::Bindings => "ecml.bindings:title",
            Self::Syntax => "ecml.syntax:title",
            Self::Loops => "ecml.loops:title",
            Self::NestedLoops => "ecml.nestedLoops:title",
            Self::Conditionals => "ecml.conditionals:title",
            Self::Styling => "ecml.styling:title",
            Self::Optional => "ecml.optional:title",
            Self::Components => "ecml.components:title",
            Self::RustWidgets => "ecml.rustWidgets:title",
            Self::Sources => "ecml.sources:title",
            Self::Diagnostics => "ecml.diagnostics:title",
            _ => unreachable!("tag pages are titled by their tag"),
        })
    }
    pub fn body(self, locale: crate::i18n::Locale) -> &'static str {
        locale.text(match self {
            Self::QuickStart => "ecml.quickStart:body",
            Self::Bindings => "ecml.bindings:body",
            Self::Syntax => "ecml.syntax:body",
            Self::Text => "ecml.text:body",
            Self::Button => "ecml.button:body",
            Self::IconButton => "ecml.iconButton:body",
            Self::Link => "ecml.link:body",
            Self::SegmentedControl => "ecml.segmentedControl:body",
            Self::Select => "ecml.select:body",
            Self::Slider => "ecml.slider:body",
            Self::Field => "ecml.field:body",
            Self::Form => "ecml.form:body",
            Self::Dialog => "ecml.dialog:body",
            Self::Drawer => "ecml.drawer:body",
            Self::Progress => "ecml.progress:body",
            Self::Icon => "ecml.icon:body",
            Self::Avatar => "ecml.avatar:body",
            Self::TextEdit => "ecml.textEdit:body",
            Self::Switch => "ecml.switch:body",
            Self::Checkbox => "ecml.checkbox:body",
            Self::Loops => "ecml.loops:body",
            Self::NestedLoops => "ecml.nestedLoops:body",
            Self::Conditionals => "ecml.conditionals:body",
            Self::Styling => "ecml.styling:body",
            Self::Optional => "ecml.optional:body",
            Self::Components => "ecml.components:body",
            Self::RustWidgets => "ecml.rustWidgets:body",
            Self::Template => "ecml.template:body",
            Self::Slot => "ecml.slot:body",
            Self::Layout => "ecml.layout:body",
            Self::Frame => "ecml.frame:body",
            Self::Card => "ecml.card:body",
            Self::ScrollArea => "ecml.scrollArea:body",
            Self::VirtualList => "ecml.virtualList:body",
            Self::Separator => "ecml.separator:body",
            Self::Sources => "ecml.sources:body",
            Self::Diagnostics => "ecml.diagnostics:body",
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Page {
    Home,
    ThemeGenerator,
    Docs(Doc),
    Component(Component),
    Ecml(EcmlTopic),
    NotFound(String),
}
impl Route for Page {
    fn from_path(path: &str) -> Self {
        if path == "/theme-generator" {
            return Self::ThemeGenerator;
        }
        if path == "/" {
            return Self::Home;
        }
        if path == "/docs" {
            return Self::Docs(Doc::GettingStarted);
        }
        if path == "/components" {
            return Self::Component(Component::Button);
        }
        if path == "/ecml" {
            return Self::Ecml(EcmlTopic::QuickStart);
        }
        if let Some(params) = PathPattern::new("/ecml/:topic").unwrap().match_path(path)
            && let Some(topic) = EcmlTopic::ALL
                .iter()
                .find(|topic| Some(topic.slug()) == params.get("topic"))
        {
            return Self::Ecml(*topic);
        }
        if let Some(params) = PathPattern::new("/docs/:page").unwrap().match_path(path)
            && let Some(doc) = Doc::ALL
                .iter()
                .find(|doc| Some(doc.slug()) == params.get("page"))
        {
            return Self::Docs(*doc);
        }
        if let Some(params) = PathPattern::new("/components/:name")
            .unwrap()
            .match_path(path)
            && let Some(component) = Component::ALL
                .iter()
                .find(|component| Some(component.slug()) == params.get("name"))
        {
            return Self::Component(*component);
        }
        Self::NotFound(path.into())
    }
    fn to_path(&self) -> String {
        match self {
            Self::Home => "/".into(),
            Self::ThemeGenerator => "/theme-generator".into(),
            Self::Docs(doc) => format!("/docs/{}", doc.slug()),
            Self::Component(component) => format!("/components/{}", component.slug()),
            Self::Ecml(topic) => format!("/ecml/{}", topic.slug()),
            Self::NotFound(path) => path.clone(),
        }
    }
}
/// Language is part of the route; Page remains independent of presentation.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GalleryRoute {
    pub locale: crate::i18n::Locale,
    pub page: Page,
}
impl GalleryRoute {
    pub fn new(locale: crate::i18n::Locale, page: Page) -> Self {
        Self { locale, page }
    }
}
// The published router API stays unchanged: deployment paths belong to this gallery.
fn deployment_base() -> &'static str {
    option_env!("GALLERY_BASE_PATH")
        .unwrap_or("")
        .trim_end_matches('/')
}

impl GalleryRoute {
    fn from_deployment_path(path: &str, base: &str) -> Self {
        let base = base.trim_end_matches('/');
        let path = if base.is_empty() {
            path
        } else if path == base {
            "/"
        } else if let Some(path) = path.strip_prefix(base).filter(|path| path.starts_with('/')) {
            path
        } else {
            return Self::new(crate::i18n::Locale::En, Page::NotFound(path.into()));
        };
        // Static hosts may append a slash when serving a directory URL.
        let path = if path == "/" {
            path
        } else {
            path.trim_end_matches('/')
        };

        let (prefix, tail) = path
            .strip_prefix('/')
            .unwrap_or(path)
            .split_once('/')
            .unwrap_or((path.trim_start_matches('/'), ""));
        if let Some(locale) = crate::i18n::Locale::parse(prefix) {
            Self::new(locale, Page::from_path(&format!("/{tail}")))
        } else {
            Self::new(crate::i18n::Locale::En, Page::from_path(path))
        }
    }
    fn to_deployment_path(&self, base: &str) -> String {
        let base = base.trim_end_matches('/');
        let page = self.page.to_path();
        if page == "/" {
            format!("{base}/{}", self.locale.code())
        } else {
            format!("{base}/{}{page}", self.locale.code())
        }
    }
}
impl Route for GalleryRoute {
    fn from_path(path: &str) -> Self {
        Self::from_deployment_path(path, deployment_base())
    }
    fn to_path(&self) -> String {
        self.to_deployment_path(deployment_base())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deployment_prefix_round_trips_every_page_and_locale() {
        use crate::i18n::Locale;
        for base in ["", "/", "/egui_component", "/egui_component/"] {
            for locale in Locale::ALL {
                for page in [Page::Home, Page::ThemeGenerator]
                    .into_iter()
                    .chain(Doc::ALL.iter().copied().map(Page::Docs))
                    .chain(Component::ALL.iter().copied().map(Page::Component))
                    .chain(EcmlTopic::ALL.iter().copied().map(Page::Ecml))
                {
                    let route = GalleryRoute::new(locale, page);
                    let path = route.to_deployment_path(base);
                    assert!(path.starts_with(&format!("{}/", base.trim_end_matches('/'))));
                    assert_eq!(GalleryRoute::from_deployment_path(&path, base), route);
                    assert_eq!(
                        GalleryRoute::from_deployment_path(&format!("{path}/"), base),
                        route
                    );
                }
            }
        }
        assert_eq!(
            GalleryRoute::from_deployment_path("/egui_component/", "/egui_component").page,
            Page::Home
        );
        assert!(matches!(
            GalleryRoute::from_deployment_path("/egui_component-other/en", "/egui_component").page,
            Page::NotFound(_)
        ));
    }

    #[test]
    fn localized_pages_round_trip_and_legacy_urls_default_to_english() {
        use crate::i18n::Locale;
        for locale in Locale::ALL {
            for page in [Page::Home, Page::ThemeGenerator]
                .into_iter()
                .chain(Doc::ALL.iter().copied().map(Page::Docs))
                .chain(Component::ALL.iter().copied().map(Page::Component))
                .chain(EcmlTopic::ALL.iter().copied().map(Page::Ecml))
                .chain([Page::NotFound("/missing".into())])
            {
                let route = GalleryRoute::new(locale, page);
                assert_eq!(GalleryRoute::from_path(&route.to_path()), route);
            }
            assert_eq!(
                GalleryRoute::from_path(&format!("/{}/components", locale.code())).page,
                Page::Component(Component::Button)
            );
            assert_eq!(
                GalleryRoute::from_path(&format!("/{}/docs", locale.code())).page,
                Page::Docs(Doc::GettingStarted)
            );
        }
        for path in ["/", "/components/button", "/docs/styling"] {
            let route = GalleryRoute::from_path(path);
            assert_eq!(route.locale, Locale::En);
            assert_eq!(route.page, Page::from_path(path));
            assert!(route.to_path().starts_with("/en"));
        }
        assert!(matches!(
            GalleryRoute::from_path("/fr/components/button").page,
            Page::NotFound(_)
        ));
    }
    #[test]
    fn language_navigation_preserves_search_and_browser_history() {
        use crate::i18n::Locale;
        use egui_component_router::{Location, Router, SearchParams};
        let original = GalleryRoute::new(Locale::En, Page::Component(Component::Select));
        let search = SearchParams::parse("section=usage&tag=a&tag=b");
        let mut router =
            Router::with_location(Location::new(original.clone(), search.clone()), || {}).unwrap();
        let translated = GalleryRoute::new(Locale::Ja, original.page.clone());
        router
            .navigate_with_search(translated.clone(), router.search_params())
            .unwrap();
        assert_eq!(
            router.location().to_url(),
            "/ja/components/select?section=usage&tag=a&tag=b"
        );
        router.back().unwrap();
        assert_eq!(router.current(), original);
        assert_eq!(router.search_params(), search);
        router.forward().unwrap();
        assert_eq!(router.current(), translated);
    }
    #[test]
    fn every_page_round_trips() {
        for page in [Page::Home, Page::ThemeGenerator]
            .into_iter()
            .chain(Doc::ALL.iter().copied().map(Page::Docs))
            .chain(Component::ALL.iter().copied().map(Page::Component))
            .chain(EcmlTopic::ALL.iter().copied().map(Page::Ecml))
        {
            assert_eq!(Page::from_path(&page.to_path()), page);
        }
    }
    #[test]
    fn fallback_and_section_roots() {
        assert_eq!(Page::from_path("/docs"), Page::Docs(Doc::GettingStarted));
        assert_eq!(
            Page::from_path("/components"),
            Page::Component(Component::Button)
        );
        assert_eq!(Page::from_path("/ecml"), Page::Ecml(EcmlTopic::QuickStart));
        for path in [
            "/missing",
            "/docs/missing",
            "/components/missing",
            "/components/button/extra",
            "/ecml/missing",
            "/docs/ecml/extra",
        ] {
            assert_eq!(Page::from_path(path), Page::NotFound(path.into()));
        }
    }
}
