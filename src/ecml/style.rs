//! The `Style` fields templates may set, by attribute path. A built-in tag accepts each
//! field of its component's `Style` as an attribute named after the Rust field path, such
//! as `palette.hover_fill` or `popup_frame.stroke.width`; written fields replace the preset's
//! and unwritten ones keep it.
//!
//! The lists here are explicit: a new Rust field is not exposed until it is added. Fields
//! left out on purpose: `focus_ring` (the theme's accessibility setting), select's
//! `popup_align`, and fields a tag already takes under the same name, such
//! as button's `width`.
use std::{borrow::Cow, sync::LazyLock};

use egui::{Align, Color32, CornerRadius, Frame, Margin, Shadow, Stroke};

use crate::components::{
    avatar, badge, card, checkbox, dialog, drawer, field, icon_button, navigation, progress,
    scroll_area, select, slider, switch, text_edit,
};
use crate::components::{button::ButtonStyle, segmented_control::SegmentedControlStyle};
use crate::font::{Font, FontWeight};
use crate::theme::{BadgePalette, ButtonMetrics, ButtonPalette, InputPalette};

/// The value type of a field, which decides how its attribute is written.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Ty {
    /// A nonnegative `f32`, such as a size or a stroke width.
    Length,
    /// A `u8`, as in `CornerRadius` and `Shadow`.
    U8,
    /// An `i8`, as in `Margin` and `Shadow`.
    I8,
    /// A `$theme` color, or a `Color32` prop.
    Color,
    /// A whole `egui::Shadow`: a `$theme.shadow`, or `none`.
    Shadow,
    /// `egui::Align`: `min`, `center` or `max`.
    Align,
    /// A nonnegative `f32`, or a `$theme.text_size`.
    FontSize,
    /// A `FontWeight`, by name: `regular`, `medium`, `bold` and the others.
    FontWeight,
    /// Text, with `{{ }}` interpolation, as a text attribute takes it; a font name.
    Text,
}

/// A field's value this pass.
#[derive(Clone)]
pub(super) enum Value {
    F32(f32),
    U8(u8),
    I8(i8),
    Color(Color32),
    Shadow(Shadow),
    Align(Align),
    FontWeight(FontWeight),
    Text(String),
}
impl Value {
    fn f32(self) -> f32 {
        match self {
            Self::F32(v) => v,
            _ => unreachable!("checked when loading"),
        }
    }
    fn u8(self) -> u8 {
        match self {
            Self::U8(v) => v,
            _ => unreachable!("checked when loading"),
        }
    }
    fn i8(self) -> i8 {
        match self {
            Self::I8(v) => v,
            _ => unreachable!("checked when loading"),
        }
    }
    fn color(self) -> Color32 {
        match self {
            Self::Color(v) => v,
            _ => unreachable!("checked when loading"),
        }
    }
    fn shadow(self) -> Shadow {
        match self {
            Self::Shadow(v) => v,
            _ => unreachable!("checked when loading"),
        }
    }
    fn align(self) -> Align {
        match self {
            Self::Align(v) => v,
            _ => unreachable!("checked when loading"),
        }
    }
    fn font_weight(self) -> FontWeight {
        match self {
            Self::FontWeight(v) => v,
            _ => unreachable!("checked when loading"),
        }
    }
    fn text(self) -> String {
        match self {
            Self::Text(v) => v,
            _ => unreachable!("checked when loading"),
        }
    }
}

type Setter<S> = Box<dyn Fn(&mut S, Value) + Send + Sync>;

pub(super) struct Field<S> {
    /// The attribute name, without `:`.
    pub name: String,
    pub ty: Ty,
    set: Setter<S>,
}
impl<S> Field<S> {
    pub fn set(&self, style: &mut S, value: Value) {
        (self.set)(style, value)
    }
}

/// The settable fields of `S`, in the order they apply: a whole `corner_radius`, margin or shadow
/// comes before its parts, so a part written next to it wins.
pub(super) struct Schema<S> {
    pub fields: Vec<Field<S>>,
}

/// What the compiler needs of a schema, whatever its style type.
pub(super) trait StyleNames: Sync {
    /// The index and type of the field an attribute (without `:`) names.
    fn find(&self, name: &str) -> Option<(usize, Ty)>;
    fn names(&self) -> Vec<&str>;
    fn types(&self) -> Vec<Ty>;
}
impl<S> StyleNames for Schema<S>
where
    Schema<S>: Sync,
{
    fn find(&self, name: &str) -> Option<(usize, Ty)> {
        self.fields
            .iter()
            .position(|f| f.name == name)
            .map(|i| (i, self.fields[i].ty))
    }
    fn names(&self) -> Vec<&str> {
        self.fields.iter().map(|f| f.name.as_str()).collect()
    }
    fn types(&self) -> Vec<Ty> {
        self.fields.iter().map(|f| f.ty).collect()
    }
}

fn join(prefix: &str, name: &str) -> String {
    match (prefix.is_empty(), name.is_empty()) {
        (_, true) => prefix.to_owned(),
        (true, false) => name.to_owned(),
        (false, false) => format!("{prefix}.{name}"),
    }
}

impl<S: 'static> Schema<S> {
    fn new() -> Self {
        Self { fields: vec![] }
    }
    fn push(
        mut self,
        name: &str,
        ty: Ty,
        set: impl Fn(&mut S, Value) + Send + Sync + 'static,
    ) -> Self {
        self.fields.push(Field {
            name: name.to_owned(),
            ty,
            set: Box::new(set),
        });
        self
    }
    fn length(self, name: &str, get: fn(&mut S) -> &mut f32) -> Self {
        self.push(name, Ty::Length, move |s, v| *get(s) = v.f32())
    }
    fn u8(self, name: &str, get: fn(&mut S) -> &mut u8) -> Self {
        self.push(name, Ty::U8, move |s, v| *get(s) = v.u8())
    }
    fn i8(self, name: &str, get: fn(&mut S) -> &mut i8) -> Self {
        self.push(name, Ty::I8, move |s, v| *get(s) = v.i8())
    }
    fn color(self, name: &str, get: fn(&mut S) -> &mut Color32) -> Self {
        self.push(name, Ty::Color, move |s, v| *get(s) = v.color())
    }
    fn align(self, name: &str, get: fn(&mut S) -> &mut Align) -> Self {
        self.push(name, Ty::Align, move |s, v| *get(s) = v.align())
    }
    fn font_weight(self, name: &str, get: fn(&mut S) -> &mut FontWeight) -> Self {
        self.push(name, Ty::FontWeight, move |s, v| *get(s) = v.font_weight())
    }
    /// A font name: the text written sets it.
    fn font_family(self, name: &str, get: fn(&mut S) -> &mut Option<Cow<'static, str>>) -> Self {
        self.push(name, Ty::Text, move |s, v| {
            *get(s) = Some(Cow::Owned(v.text()))
        })
    }
    /// Every field of `inner`, under `prefix`, on the value `get` reaches.
    fn nested<T: 'static>(
        mut self,
        prefix: &str,
        get: fn(&mut S) -> &mut T,
        inner: &'static Schema<T>,
    ) -> Self {
        for field in &inner.fields {
            self.fields.push(Field {
                name: join(prefix, &field.name),
                ty: field.ty,
                set: Box::new(move |s, v| field.set(get(s), v)),
            });
        }
        self
    }
}

static STROKE: LazyLock<Schema<Stroke>> = LazyLock::new(|| {
    Schema::<Stroke>::new()
        .length("width", |s| &mut s.width)
        .color("color", |s| &mut s.color)
});
/// `name` sets every corner; `name.nw` and the others set one.
static CORNER_RADIUS: LazyLock<Schema<CornerRadius>> = LazyLock::new(|| {
    Schema::<CornerRadius>::new()
        .push("", Ty::U8, |c, v| *c = CornerRadius::same(v.u8()))
        .u8("nw", |c| &mut c.nw)
        .u8("ne", |c| &mut c.ne)
        .u8("sw", |c| &mut c.sw)
        .u8("se", |c| &mut c.se)
});
/// `name` sets every side; `name.left` and the others set one.
static MARGIN: LazyLock<Schema<Margin>> = LazyLock::new(|| {
    Schema::<Margin>::new()
        .push("", Ty::I8, |m, v| *m = Margin::same(v.i8()))
        .i8("left", |m| &mut m.left)
        .i8("right", |m| &mut m.right)
        .i8("top", |m| &mut m.top)
        .i8("bottom", |m| &mut m.bottom)
});
/// `name` sets the whole shadow; `name.blur` and the others set one field. The offset is an
/// array in Rust, so its parts are indexed.
static SHADOW: LazyLock<Schema<Shadow>> = LazyLock::new(|| {
    Schema::<Shadow>::new()
        .push("", Ty::Shadow, |s, v| *s = v.shadow())
        .i8("offset[0]", |s| &mut s.offset[0])
        .i8("offset[1]", |s| &mut s.offset[1])
        .u8("blur", |s| &mut s.blur)
        .u8("spread", |s| &mut s.spread)
        .color("color", |s| &mut s.color)
});
/// `egui::Frame`, as the `<frame>` tag writes it.
pub(super) static FRAME: LazyLock<Schema<Frame>> = LazyLock::new(|| {
    Schema::<Frame>::new()
        .nested("inner_margin", |f| &mut f.inner_margin, &MARGIN)
        .nested("outer_margin", |f| &mut f.outer_margin, &MARGIN)
        .color("fill", |f| &mut f.fill)
        .nested("stroke", |f| &mut f.stroke, &STROKE)
        .nested("corner_radius", |f| &mut f.corner_radius, &CORNER_RADIUS)
        .nested("shadow", |f| &mut f.shadow, &SHADOW)
});

static BUTTON_PALETTE: LazyLock<Schema<ButtonPalette>> = LazyLock::new(|| {
    Schema::<ButtonPalette>::new()
        .color("fill", |p| &mut p.fill)
        .color("hover_fill", |p| &mut p.hover_fill)
        .color("active_fill", |p| &mut p.active_fill)
        .color("text_color", |p| &mut p.text_color)
        .nested("stroke", |p| &mut p.stroke, &STROKE)
});
static INPUT_PALETTE: LazyLock<Schema<InputPalette>> = LazyLock::new(|| {
    Schema::<InputPalette>::new()
        .color("fill", |p| &mut p.fill)
        .color("hover_fill", |p| &mut p.hover_fill)
        .color("focus_fill", |p| &mut p.focus_fill)
        .color("text_color", |p| &mut p.text_color)
        .color("hint_text_color", |p| &mut p.hint_text_color)
        .nested("stroke", |p| &mut p.stroke, &STROKE)
        .nested("hover_stroke", |p| &mut p.hover_stroke, &STROKE)
        .nested("focus_stroke", |p| &mut p.focus_stroke, &STROKE)
        .nested("invalid_stroke", |p| &mut p.invalid_stroke, &STROKE)
});

pub(super) static CARD: LazyLock<Schema<card::CardStyle>> =
    LazyLock::new(|| Schema::<card::CardStyle>::new().nested("frame", |s| &mut s.frame, &FRAME));
pub(super) static FIELD: LazyLock<Schema<field::FieldStyle>> =
    LazyLock::new(|| Schema::<field::FieldStyle>::new().nested("frame", |s| &mut s.frame, &FRAME));
pub(super) static DIALOG: LazyLock<Schema<dialog::DialogStyle>> = LazyLock::new(|| {
    Schema::<dialog::DialogStyle>::new().nested("frame", |s| &mut s.frame, &FRAME)
});
pub(super) static DRAWER: LazyLock<Schema<drawer::DrawerStyle>> = LazyLock::new(|| {
    Schema::<drawer::DrawerStyle>::new().nested("frame", |s| &mut s.frame, &FRAME)
});
pub(super) static SCROLL_AREA: LazyLock<Schema<scroll_area::ScrollAreaStyle>> =
    LazyLock::new(|| {
        Schema::<scroll_area::ScrollAreaStyle>::new()
            .nested("outer_frame", |s| &mut s.outer_frame, &FRAME)
            .nested("inner_frame", |s| &mut s.inner_frame, &FRAME)
    });
/// A [`Font`]: its family, a font name as `font::set_default` takes, its size and weight.
static FONT: LazyLock<Schema<Font>> = LazyLock::new(|| {
    Schema::<Font>::new()
        .font_family("family", |f| &mut f.family)
        .push("size", Ty::FontSize, |f, v| f.size = v.f32())
        .font_weight("weight", |f| &mut f.weight)
});
/// A `<link>`'s font: its `LinkStyle`'s, or its `ButtonStyle`'s for a button variant.
pub(super) static LINK: LazyLock<Schema<Font>> =
    LazyLock::new(|| Schema::<Font>::new().nested("font", |f| f, &FONT));
static BUTTON_METRICS: LazyLock<Schema<ButtonMetrics>> = LazyLock::new(|| {
    Schema::<ButtonMetrics>::new()
        .length("min_height", |m| &mut m.min_height)
        .nested("inner_margin", |m| &mut m.inner_margin, &MARGIN)
        .length("icon_size", |m| &mut m.icon_size)
        .nested("corner_radius", |m| &mut m.corner_radius, &CORNER_RADIUS)
        .length("icon_spacing", |m| &mut m.icon_spacing)
});
static BUTTON_STYLE: LazyLock<Schema<ButtonStyle>> = LazyLock::new(|| {
    Schema::<ButtonStyle>::new()
        .nested("palette", |s| &mut s.palette, &BUTTON_PALETTE)
        .nested("metrics", |s| &mut s.metrics, &BUTTON_METRICS)
        .nested("font", |s| &mut s.font, &FONT)
});
/// A `<button>`'s style attributes: its [`ButtonStyle`], and where its content sits,
/// which the Rust API sets with `Button::content_align`.
#[derive(Clone)]
pub(super) struct ButtonLook {
    pub style: ButtonStyle,
    pub content_align: Align,
}
pub(super) static BUTTON: LazyLock<Schema<ButtonLook>> = LazyLock::new(|| {
    Schema::<ButtonLook>::new()
        .nested("palette", |s| &mut s.style.palette, &BUTTON_PALETTE)
        .nested("metrics", |s| &mut s.style.metrics, &BUTTON_METRICS)
        .nested("font", |s| &mut s.style.font, &FONT)
        .align("content_align", |s| &mut s.content_align)
});
static BADGE_PALETTE: LazyLock<Schema<BadgePalette>> = LazyLock::new(|| {
    Schema::<BadgePalette>::new()
        .color("fill", |p| &mut p.fill)
        .color("text_color", |p| &mut p.text_color)
        .nested("stroke", |p| &mut p.stroke, &STROKE)
});
pub(super) static BADGE: LazyLock<Schema<badge::BadgeStyle>> = LazyLock::new(|| {
    Schema::<badge::BadgeStyle>::new()
        .length("min_height", |s| &mut s.min_height)
        .nested("inner_margin", |s| &mut s.inner_margin, &MARGIN)
        .nested("font", |s| &mut s.font, &FONT)
        .length("icon_size", |s| &mut s.icon_size)
        .length("icon_spacing", |s| &mut s.icon_spacing)
        .nested("corner_radius", |s| &mut s.corner_radius, &CORNER_RADIUS)
        .nested("palette", |s| &mut s.palette, &BADGE_PALETTE)
});
pub(super) static ICON_BUTTON: LazyLock<Schema<icon_button::IconButtonStyle>> =
    LazyLock::new(|| {
        Schema::<icon_button::IconButtonStyle>::new()
            .length("width", |s| &mut s.width)
            .length("height", |s| &mut s.height)
            .length("icon_size", |s| &mut s.icon_size)
            .nested("corner_radius", |s| &mut s.corner_radius, &CORNER_RADIUS)
            .nested("palette", |s| &mut s.palette, &BUTTON_PALETTE)
    });
pub(super) static SEGMENTED_CONTROL: LazyLock<Schema<SegmentedControlStyle>> =
    LazyLock::new(|| {
        Schema::<SegmentedControlStyle>::new()
            .nested("selected", |s| &mut s.selected, &BUTTON_STYLE)
            .nested("unselected", |s| &mut s.unselected, &BUTTON_STYLE)
            .color("track_fill", |s| &mut s.track_fill)
            .nested("track_stroke", |s| &mut s.track_stroke, &STROKE)
            .nested(
                "track_corner_radius",
                |s| &mut s.track_corner_radius,
                &CORNER_RADIUS,
            )
            .nested("track_inner_margin", |s| &mut s.track_inner_margin, &MARGIN)
            .length("item_spacing", |s| &mut s.item_spacing)
    });
pub(super) static TEXT_EDIT: LazyLock<Schema<text_edit::TextEditStyle>> = LazyLock::new(|| {
    Schema::<text_edit::TextEditStyle>::new()
        .nested("inner_margin", |s| &mut s.inner_margin, &MARGIN)
        .length("min_height", |s| &mut s.min_height)
        .nested("corner_radius", |s| &mut s.corner_radius, &CORNER_RADIUS)
        .nested("font", |s| &mut s.font, &FONT)
        .nested("palette", |s| &mut s.palette, &INPUT_PALETTE)
        .nested(
            "password_toggle_style",
            |s| &mut s.password_toggle_style,
            &ICON_BUTTON,
        )
});
pub(super) static SELECT: LazyLock<Schema<select::SelectStyle>> = LazyLock::new(|| {
    Schema::<select::SelectStyle>::new()
        .length("min_height", |s| &mut s.min_height)
        .nested("inner_margin", |s| &mut s.inner_margin, &MARGIN)
        .nested("corner_radius", |s| &mut s.corner_radius, &CORNER_RADIUS)
        .nested("font", |s| &mut s.font, &FONT)
        .length("icon_size", |s| &mut s.icon_size)
        .length("icon_spacing", |s| &mut s.icon_spacing)
        .nested("palette", |s| &mut s.palette, &INPUT_PALETTE)
        .length("arrow_icon_size", |s| &mut s.arrow_icon_size)
        .color("arrow_icon_color", |s| &mut s.arrow_icon_color)
        .length("popup_gap", |s| &mut s.popup_gap)
        .nested("popup_frame", |s| &mut s.popup_frame, &FRAME)
        .color("item_hover_fill", |s| &mut s.item_hover_fill)
        .nested(
            "item_corner_radius",
            |s| &mut s.item_corner_radius,
            &CORNER_RADIUS,
        )
});
pub(super) static AVATAR: LazyLock<Schema<avatar::AvatarStyle>> = LazyLock::new(|| {
    Schema::<avatar::AvatarStyle>::new()
        .color("fill", |s| &mut s.fill)
        .color("text_color", |s| &mut s.text_color)
});
pub(super) static NAVIGATION: LazyLock<Schema<navigation::NavigationItemStyle>> =
    LazyLock::new(|| {
        Schema::<navigation::NavigationItemStyle>::new()
            .length("min_height", |s| &mut s.min_height)
            .nested("inner_margin", |s| &mut s.inner_margin, &MARGIN)
            .nested("corner_radius", |s| &mut s.corner_radius, &CORNER_RADIUS)
            .color("selected_fill", |s| &mut s.selected_fill)
            .color("hover_fill", |s| &mut s.hover_fill)
            .color("selected_hover_fill", |s| &mut s.selected_hover_fill)
            .color("selected_text_color", |s| &mut s.selected_text_color)
    });
pub(super) static PROGRESS: LazyLock<Schema<progress::ProgressStyle>> = LazyLock::new(|| {
    Schema::<progress::ProgressStyle>::new()
        .color("track_fill", |s| &mut s.track_fill)
        .color("fill", |s| &mut s.fill)
});
pub(super) static SLIDER: LazyLock<Schema<slider::SliderStyle>> = LazyLock::new(|| {
    Schema::<slider::SliderStyle>::new()
        .length("height", |s| &mut s.height)
        .length("track_height", |s| &mut s.track_height)
        .length("thumb_radius", |s| &mut s.thumb_radius)
        .color("track_fill", |s| &mut s.track_fill)
        .color("fill", |s| &mut s.fill)
        .color("thumb_fill", |s| &mut s.thumb_fill)
        .nested("thumb_stroke", |s| &mut s.thumb_stroke, &STROKE)
});
pub(super) static SWITCH: LazyLock<Schema<switch::SwitchStyle>> = LazyLock::new(|| {
    Schema::<switch::SwitchStyle>::new()
        .length("height", |s| &mut s.height)
        .length("width", |s| &mut s.width)
        .color("on_fill", |s| &mut s.on_fill)
        .color("off_fill", |s| &mut s.off_fill)
        .color("knob_color", |s| &mut s.knob_color)
});
pub(super) static CHECKBOX: LazyLock<Schema<checkbox::CheckboxStyle>> = LazyLock::new(|| {
    Schema::<checkbox::CheckboxStyle>::new()
        .length("icon_width", |s| &mut s.icon_width)
        .nested("corner_radius", |s| &mut s.corner_radius, &CORNER_RADIUS)
        .color("checked_fill", |s| &mut s.checked_fill)
        .nested("stroke", |s| &mut s.stroke, &STROKE)
        .color("check_color", |s| &mut s.check_color)
        .length("icon_spacing", |s| &mut s.icon_spacing)
});

/// The schema of a built-in tag, if its component exposes `Style` fields.
pub(super) fn for_tag(tag: &str) -> Option<&'static dyn StyleNames> {
    Some(match tag {
        "frame" => &*FRAME,
        "card" => &*CARD,
        "field" => &*FIELD,
        "dialog" => &*DIALOG,
        "drawer" => &*DRAWER,
        "scroll_area" => &*SCROLL_AREA,
        "button" => &*BUTTON,
        "badge" => &*BADGE,
        "link" => &*LINK,
        "icon_button" => &*ICON_BUTTON,
        "segmented_control" => &*SEGMENTED_CONTROL,
        "text_edit" => &*TEXT_EDIT,
        "select" => &*SELECT,
        "navigation" => &*NAVIGATION,
        "avatar" => &*AVATAR,
        "progress" => &*PROGRESS,
        "slider" => &*SLIDER,
        "switch" => &*SWITCH,
        "checkbox" => &*CHECKBOX,
        _ => return None,
    })
}

/// The `Style` field attributes a built-in tag accepts, in the order they apply; empty
/// for tags without any. Each may also be written with `:` for an expression.
pub fn style_attributes(tag: &str) -> Vec<&'static str> {
    for_tag(tag).map_or_else(Vec::new, |schema| schema.names())
}

/// The `Style` field attributes a built-in tag accepts, as [`style_attributes`] lists
/// them, each with the kind of value it takes: `"length"` (an `f32`), `"u8"` (a corner
/// radius, or a shadow's blur or spread), `"i8"` (a margin, or a shadow's offset),
/// `"color"` (a `$theme` color), `"shadow"` (a whole `$theme.shadow`, or `none`), `"align"` (`min`, `center`
/// or `max`), `"font_size"` (an `f32` or a `$theme.text_size`), `"font_weight"` (a weight by
/// name, such as `medium`) or `"text"` (text with
/// `{{ }}` interpolation, such as a font name).
pub fn style_fields(tag: &str) -> Vec<(&'static str, &'static str)> {
    for_tag(tag).map_or_else(Vec::new, |schema| {
        schema
            .names()
            .into_iter()
            .zip(schema.types())
            .map(|(name, ty)| {
                let kind = match ty {
                    Ty::Length => "length",
                    Ty::U8 => "u8",
                    Ty::I8 => "i8",
                    Ty::Color => "color",
                    Ty::Shadow => "shadow",
                    Ty::Align => "align",
                    Ty::FontSize => "font_size",
                    Ty::FontWeight => "font_weight",
                    Ty::Text => "text",
                };
                (name, kind)
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_fields_name_their_kinds() {
        let fields = style_fields("switch");
        let names: Vec<&str> = fields.iter().map(|(n, _)| *n).collect();
        assert_eq!(names, style_attributes("switch"));
        assert!(fields.contains(&("on_fill", "color")));
        assert!(fields.contains(&("height", "length")));
        assert!(style_fields("template").is_empty());
    }

    #[test]
    fn tag_attributes_list_each_form() {
        let switch = crate::ecml::tag_attributes("switch").unwrap();
        assert!(switch.contains(&"e-model") && switch.contains(&":size"));
        assert_eq!(crate::ecml::tag_attributes("template"), Some(&[][..]));
        assert_eq!(crate::ecml::tag_attributes("no_such_tag"), None);
    }
}
