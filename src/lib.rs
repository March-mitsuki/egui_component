// Lets macros that expand to `::egui_component::...` work inside this crate too.
extern crate self as egui_component;

/// Declares `$style::builder()` and its builder: setters for the choices a theme's style
/// is made from (variant, size, color and the like), each with a default, and `build(ui)`,
/// which resolves them against the theme in `ui`'s context. A field after `?` is optional
/// and its setter takes `impl Into<Option<T>>`; one after `~` is unset until given, and
/// its setter takes `impl Into<T>`, so `.font_family("Inter")` takes a literal.
macro_rules! style_builder {
    (
        $(#[$doc:meta])*
        $style:ident => $builder:ident {
            $( $(#[$fdoc:meta])* $field:ident : $ty:ty = $default:expr, )*
            $( ? $(#[$odoc:meta])* $ofield:ident : $oty:ty, )*
            $( ~ $(#[$idoc:meta])* $ifield:ident : $ity:ty, )*
        }
        |$theme:ident, $b:ident| $build:expr
    ) => {
        impl $style {
            #[doc = concat!("Starts a [`", stringify!($builder), "`]; its `build(ui)` gives the theme's `", stringify!($style), "`, light or dark as `ui` is.")]
            pub fn builder() -> $builder {
                $builder {
                    $( $field: $default, )*
                    $( $ofield: None, )*
                    $( $ifield: None, )*
                }
            }
        }

        $(#[$doc])*
        #[derive(Clone, Debug)]
        #[must_use]
        pub struct $builder {
            $( $field: $ty, )*
            $( $ofield: Option<$oty>, )*
            $( $ifield: Option<$ity>, )*
        }

        impl $builder {
            $(
                $(#[$fdoc])*
                pub fn $field(mut self, $field: $ty) -> Self {
                    self.$field = $field;
                    self
                }
            )*
            $(
                $(#[$odoc])*
                pub fn $ofield(mut self, $ofield: impl Into<Option<$oty>>) -> Self {
                    self.$ofield = $ofield.into();
                    self
                }
            )*
            $(
                $(#[$idoc])*
                pub fn $ifield(mut self, $ifield: impl Into<$ity>) -> Self {
                    self.$ifield = Some($ifield.into());
                    self
                }
            )*
            #[doc = concat!("The `", stringify!($style), "` from the theme set with [`set_theme`](crate::set_theme), light or dark as `ui` is.")]
            pub fn build(self, ui: &egui::Ui) -> $style {
                #[allow(unused_variables)]
                let $b = self;
                crate::theme::with_current(ui, |$theme| $build)
            }
        }
    };
}

pub mod animation;
pub mod components;
pub mod font;
pub mod form;
pub mod icon;
pub mod theme;
pub mod theme_gen;
pub mod toast;
pub mod vector;

#[cfg(feature = "ecml")]
pub mod ecml;
#[cfg(feature = "markdown")]
pub mod markdown;

/// Sets the theme that components such as [`Button`](components::button::Button) read
/// from `ctx`. Call it once at startup, and again whenever the theme changes; each
/// `Ui` uses `theme.dark` or `theme.light` as its visuals are dark or light. Until it
/// is called, components use the bundled `examples/theme.json`.
pub fn set_theme(ctx: &egui::Context, theme: theme::UiTheme) {
    theme::store(ctx, theme);
}
