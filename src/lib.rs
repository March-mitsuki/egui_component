// Lets macros that expand to `::egui_component::...` work inside this crate too.
extern crate self as egui_component;

/// Declares `$style::builder()` and its builder: setters for the choices a theme's style
/// is made from (variant, size, color and the like), each with a default, and `build(ui)`,
/// which resolves them against the theme in `ui`'s context.
macro_rules! style_builder {
    (
        $(#[$doc:meta])*
        $style:ident => $builder:ident {
            $( $(#[$fdoc:meta])* $field:ident : $ty:ty = $default:expr, )*
            $( ? $(#[$odoc:meta])* $ofield:ident : $oty:ty, )*
        }
        |$theme:ident, $b:ident| $build:expr
    ) => {
        impl $style {
            #[doc = concat!("Starts a [`", stringify!($builder), "`]; its `build(ui)` gives the theme's `", stringify!($style), "`, light or dark as `ui` is.")]
            pub fn builder() -> $builder {
                $builder {
                    $( $field: $default, )*
                    $( $ofield: None, )*
                }
            }
        }

        $(#[$doc])*
        #[derive(Clone, Copy)]
        #[must_use]
        pub struct $builder {
            $( $field: $ty, )*
            $( $ofield: Option<$oty>, )*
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
pub mod consts;
pub mod font;
pub mod form;
pub mod icon;
pub mod theme;
pub mod theme_gen;
pub mod toast;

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
