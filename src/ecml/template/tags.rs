//! The built-in tags, one arm each; dialog, drawer, form and field are in `containers`.
use super::*;

impl<'r> Compiler<'r> {
    /// The kind of a built-in element, whose attributes `node` has checked.
    pub(super) fn built_in(&mut self, e: Element, path: String, key: &str) -> Result<Kind, Error> {
        let kind = match e.tag.as_str() {
            "layout" => {
                let main_dir = match self.choice(
                    &e,
                    "main_dir",
                    "top_down",
                    &["top_down", "bottom_up", "left_to_right", "right_to_left"],
                )? {
                    "bottom_up" => egui::Direction::BottomUp,
                    "left_to_right" => egui::Direction::LeftToRight,
                    "right_to_left" => egui::Direction::RightToLeft,
                    _ => egui::Direction::TopDown,
                };
                let align = |name: &str| -> Result<egui::Align, Error> {
                    Ok(
                        match self.choice(&e, name, "min", &["min", "center", "max"])? {
                            "center" => egui::Align::Center,
                            "max" => egui::Align::Max,
                            _ => egui::Align::Min,
                        },
                    )
                };
                let layout =
                    egui::Layout::from_main_dir_and_cross_align(main_dir, align("cross_align")?)
                        .with_main_align(align("main_align")?);
                Kind::Layout(Box::new(LayoutNode {
                    layout,
                    main_wrap: self.flag(&e, "main_wrap")?,
                    main_justify: self.flag(&e, "main_justify")?,
                    cross_justify: self.flag(&e, "cross_justify")?,
                    width: self.length(&e, "width")?,
                    min_width: self.length(&e, "min_width")?,
                    max_width: self.length(&e, "max_width")?,
                    height: self.length(&e, "height")?,
                    min_height: self.length(&e, "min_height")?,
                    max_height: self.length(&e, "max_height")?,
                    take_available_width: self.flag(&e, "take_available_width")?,
                    take_available_height: self.flag(&e, "take_available_height")?,
                    item_spacing_x: self.length(&e, "item_spacing.x")?,
                    item_spacing_y: self.length(&e, "item_spacing.y")?,
                    disabled: self.flag(&e, "disabled")?,
                    opacity: self.float(&e, "opacity", 0.0, 1.0, false)?,
                    children: self.children(e.children, &path)?,
                }))
            }
            "frame" => Kind::Frame {
                children: self.children(e.children, &path)?,
            },
            "template" => Kind::Fragment {
                children: self.children(e.children, &path)?,
            },
            "choice" => {
                let Some(value) = self.text_attr(&e, "value", false)?.map(required) else {
                    return Err(self.error(
                        &e,
                        "",
                        "<choice> needs value, the String the model takes when it is chosen",
                    ));
                };
                let icon = self.icon(&e, "icon", true)?;
                // An icon-only choice must always be named, so its label cannot be none;
                // a choice with text is named by its text.
                let icon_only = icon.is_some() && e.text.trim().is_empty();
                let aria_label = self.text_attr(&e, "aria_label", false)?;
                if icon_only && aria_label.is_none() {
                    return Err(self.error(
                        &e,
                        "",
                        "a choice with only an icon needs aria_label, so screen readers can name it",
                    ));
                }
                if !icon_only && aria_label.is_some() {
                    let attr = if e.attrs.contains_key("aria_label") {
                        "aria_label"
                    } else {
                        ":aria_label"
                    };
                    return Err(self.error(
                        &e,
                        attr,
                        "aria_label names a choice that shows only an icon; a choice with text is named by its text",
                    ));
                }
                Kind::Choice {
                    value,
                    label: self.text(&e, "", e.text.trim())?,
                    icon,
                    aria_label,
                }
            }
            "nav_item" => {
                let Some(value) = self.text_attr(&e, "value", false)?.map(required) else {
                    return Err(self.error(
                        &e,
                        "",
                        "<nav_item> needs value, the String the model takes when it is chosen",
                    ));
                };
                if e.text.trim().is_empty() {
                    return Err(self.error(
                        &e,
                        "",
                        "<nav_item> needs text, the label it shows and screen readers read",
                    ));
                }
                Kind::Choice {
                    value,
                    label: self.text(&e, "", e.text.trim())?,
                    icon: None,
                    aria_label: None,
                }
            }
            "navigation" => {
                let at = self.error(&e, "", "");
                let model = self.binding(
                    &e,
                    "e-model",
                    self.attr(&e, "e-model", ""),
                    Some(ValueKind::String),
                    true,
                    true,
                )?;
                let Some(aria_label) = self.text_attr(&e, "aria_label", false)?.map(required)
                else {
                    return Err(self.error(
                        &e,
                        "",
                        "<navigation> needs aria_label, the name screen readers announce for the navigation landmark",
                    ));
                };
                Kind::Navigation {
                    model,
                    items: self.choice_children(&e, "navigation", &path)?,
                    aria_label,
                    current_kind: self.value(
                        &e,
                        "current_kind",
                        crate::components::navigation::Current::Page,
                        &words("current_kind", CURRENT_KINDS),
                    )?,
                    text_style: self.text_style(&e, "text.")?,
                    file: self.file(),
                    line: at.line,
                    column: at.column,
                }
            }
            "select" => {
                let at = self.error(&e, "", "");
                let model = self.binding(
                    &e,
                    "e-model",
                    self.attr(&e, "e-model", ""),
                    Some(ValueKind::String),
                    true,
                    true,
                )?;
                Kind::Select {
                    model,
                    choices: self.choice_children(&e, "select", &path)?,
                    size: self.value(
                        &e,
                        "size",
                        SelectSize::Md,
                        &words(
                            "size",
                            &[
                                ("xs", SelectSize::Xs),
                                ("sm", SelectSize::Sm),
                                ("md", SelectSize::Md),
                                ("lg", SelectSize::Lg),
                            ],
                        ),
                    )?,
                    color: self.optional(&e, "color", &|l| self.scale(l))?,
                    width: self.optional_length(&e, "width")?,
                    popup_max_height: self.length(&e, "popup_max_height")?,
                    placeholder: self.text_attr(&e, "placeholder", true)?,
                    disabled: self.flag(&e, "disabled")?,
                    is_invalid: self.flag(&e, "is_invalid")?,
                    aria_label: self.text_attr(&e, "aria_label", true)?,
                    file: self.file(),
                    line: at.line,
                    column: at.column,
                }
            }
            "scroll_area" => {
                let flag_or = |name: &str, default: BoolExpr| -> Result<BoolExpr, Error> {
                    if e.attrs.contains_key(name) || e.attrs.contains_key(&format!(":{name}")) {
                        self.flag(&e, name)
                    } else {
                        Ok(default)
                    }
                };
                let shrink = flag_or("auto_shrink", BoolExpr::Literal(true))?;
                Kind::ScrollArea {
                    with_frame: self.choice(&e, "with_frame", "false", &["true", "false"])?
                        == "true",
                    scroll_axes: match self.choice(
                        &e,
                        "scroll_axes",
                        "vertical",
                        &["vertical", "horizontal", "both"],
                    )? {
                        "horizontal" => "horizontal",
                        "both" => "both",
                        _ => "vertical",
                    },
                    max_height: self.optional_length(&e, "max_height")?,
                    min_height: self.optional_length(&e, "min_height")?,
                    auto_shrink: [
                        flag_or("auto_shrink.x", shrink.clone())?,
                        flag_or("auto_shrink.y", shrink)?,
                    ],
                    stick_to_bottom: flag_or("stick_to_bottom", BoolExpr::Literal(false))?,
                    children: self.children(e.children, &path)?,
                }
            }
            "virtual_list" => Kind::VirtualList {
                overscan: self.optional_length(&e, "overscan")?,
                estimated_height: self.optional_length(&e, "estimated_height")?,
                anchor: if e.attrs.contains_key("anchor") || e.attrs.contains_key(":anchor") {
                    self.flag(&e, "anchor")?
                } else {
                    BoolExpr::Literal(true)
                },
                children: self.children(e.children, &path)?,
            },
            "card" => Kind::Card {
                size: self.value(
                    &e,
                    "size",
                    theme::CardSize::Md,
                    &words(
                        "size",
                        &[
                            ("sm", theme::CardSize::Sm),
                            ("md", theme::CardSize::Md),
                            ("lg", theme::CardSize::Lg),
                        ],
                    ),
                )?,
                children: self.children(e.children, &path)?,
            },
            "separator" => Kind::Separator {
                ratio: self.float(&e, "ratio", 0.0, 1.0, false)?,
            },
            "text" => {
                let click = self.event(&e, "@click")?;
                let double_click = self.event(&e, "@double_click")?;
                let selectable = if e.attrs.contains_key("selectable")
                    || e.attrs.contains_key(":selectable")
                {
                    if click.is_some() || double_click.is_some() {
                        let attr = if e.attrs.contains_key("selectable") {
                            "selectable"
                        } else {
                            ":selectable"
                        };
                        return Err(self.error(
                            &e,
                            attr,
                            "text with @click or @double_click is never selectable; remove selectable",
                        ));
                    }
                    Some(self.flag(&e, "selectable")?)
                } else {
                    None
                };
                Kind::Text {
                    text: self.text(&e, "", e.text.trim())?,
                    style: self.text_style(&e, "")?,
                    selectable,
                    click,
                    double_click,
                }
            }
            #[cfg(feature = "markdown")]
            "markdown" => self.markdown_text(&e, &path)?,
            "button" => {
                let size = self.value(&e, "size", ButtonSize::Md, &words("size", BUTTON_SIZES))?;
                let variant = self.value(
                    &e,
                    "variant",
                    ButtonVariant::Solid,
                    &words("variant", BUTTON_VARIANTS),
                )?;
                let click = self.event(&e, "@click")?;
                let icon_left = self.icon(&e, "icon_left", true)?;
                let icon_right = self.icon(&e, "icon_right", true)?;
                // An icon-only button must always be named, so its label cannot be none.
                let icon_only =
                    (icon_left.is_some() || icon_right.is_some()) && e.text.trim().is_empty();
                let aria_label = self.text_attr(&e, "aria_label", !icon_only)?;
                if icon_only && aria_label.is_none() {
                    return Err(self.error(
                        &e,
                        "",
                        "a button with only an icon needs aria_label, so screen readers can name it",
                    ));
                }
                Kind::Button {
                    text: self.text(&e, "", e.text.trim())?,
                    size,
                    variant,
                    color: self.optional(&e, "color", &|l| self.scale(l))?,
                    icon_left,
                    icon_right,
                    click,
                    width: self.optional_length(&e, "width")?,
                    disabled: self.flag(&e, "disabled")?,
                    loading: self.flag(&e, "loading")?,
                    spinner_side: self.value(
                        &e,
                        "spinner_side",
                        crate::components::Side::Start,
                        &words("spinner_side", SPINNER_SIDES),
                    )?,
                    aria_label,
                    tooltip: self.text_attr(&e, "tooltip", true)?,
                }
            }
            "badge" => {
                let icon_left = self.icon(&e, "icon_left", true)?;
                let icon_right = self.icon(&e, "icon_right", true)?;
                // Like a button: an icon-only badge must be named.
                let icon_only =
                    (icon_left.is_some() || icon_right.is_some()) && e.text.trim().is_empty();
                let aria_label = self.text_attr(&e, "aria_label", !icon_only)?;
                if icon_only && aria_label.is_none() {
                    return Err(self.error(
                        &e,
                        "",
                        "a badge with only an icon needs aria_label, so screen readers can name it",
                    ));
                }
                Kind::Badge {
                    text: self.text(&e, "", e.text.trim())?,
                    variant: self.value(
                        &e,
                        "variant",
                        crate::theme::BadgeVariant::Solid,
                        &words("variant", BADGE_VARIANTS),
                    )?,
                    color: self.optional(&e, "color", &|l| self.scale(l))?,
                    icon_left,
                    icon_right,
                    loading: self.flag(&e, "loading")?,
                    spinner_side: self.value(
                        &e,
                        "spinner_side",
                        crate::components::Side::Start,
                        &words("spinner_side", SPINNER_SIDES),
                    )?,
                    aria_label,
                    click: self.event(&e, "@click")?,
                }
            }
            "icon_button" => {
                let Some(icon) = self.icon(&e, "icon", false)?.map(required) else {
                    return Err(self.error(
                        &e,
                        "",
                        "<icon_button> needs :icon=\"my_icon\" with an icon registered by .bind",
                    ));
                };
                let Some(aria_label) = self.text_attr(&e, "aria_label", false)?.map(required)
                else {
                    return Err(self.error(
                        &e,
                        "",
                        "<icon_button> needs aria_label, so screen readers can name it",
                    ));
                };
                Kind::IconButton {
                    icon,
                    size: self.value(&e, "size", ButtonSize::Md, &words("size", BUTTON_SIZES))?,
                    variant: self.value(
                        &e,
                        "variant",
                        ButtonVariant::Solid,
                        &words("variant", BUTTON_VARIANTS),
                    )?,
                    color: self.optional(&e, "color", &|l| self.scale(l))?,
                    aria_label,
                    tooltip: self.text_attr(&e, "tooltip", true)?,
                    click: self.event(&e, "@click")?,
                }
            }
            "icon" => {
                let Some(icon) = self.icon(&e, "icon", false)?.map(required) else {
                    return Err(self.error(
                        &e,
                        "",
                        "<icon> needs :icon=\"my_icon\" with an icon registered by .bind",
                    ));
                };
                Kind::Icon {
                    icon,
                    box_size: self.length(&e, "box_size")?,
                    icon_size: self.length(&e, "icon_size")?,
                    color: self.optional(&e, "color", &|l| self.color(l))?,
                    aria_label: self.text_attr(&e, "aria_label", true)?,
                }
            }
            "link" => {
                let Some(href) = self.text_attr(&e, "href", false)?.map(required) else {
                    return Err(self.error(&e, "", "<link> needs href, the URL it opens"));
                };
                let text = e.text.trim();
                let aria_label = self.text_attr(&e, "aria_label", !text.is_empty())?;
                if text.is_empty() && aria_label.is_none() {
                    return Err(self.error(
                        &e,
                        "",
                        "a <link> without text needs aria_label, so screen readers can name it",
                    ));
                }
                Kind::Link {
                    text: self.text(&e, "", text)?,
                    href,
                    open: self.value(&e, "open", LinkOpen::SameTab, &words("open", LINK_OPENS))?,
                    variant: self.value(
                        &e,
                        "variant",
                        LinkVariant::Text,
                        &words("variant", LINK_VARIANTS),
                    )?,
                    size: self.value(&e, "size", ButtonSize::Md, &words("size", BUTTON_SIZES))?,
                    color: self.optional(&e, "color", &|l| self.scale(l))?,
                    icon_right: self.icon(&e, "icon_right", true)?,
                    aria_label,
                    click: self.event(&e, "@click")?,
                }
            }
            "avatar" => {
                let Some(name) = self.text_attr(&e, "name", false)?.map(required) else {
                    return Err(self.error(
                        &e,
                        "",
                        "<avatar> needs name, its first letter drawn without an image and read by screen readers",
                    ));
                };
                Kind::Avatar {
                    name,
                    url: self.text_attr(&e, "url", true)?,
                    size: self.value(&e, "size", AvatarSize::Md, &words("size", AVATAR_SIZES))?,
                    click: self.event(&e, "@click")?,
                }
            }
            "progress" => Kind::Progress {
                value: self.float(&e, "value", 0.0, 1.0, true)?,
                width: self.length(&e, "width")?,
                height: self.length(&e, "height")?,
                aria_label: self.text_attr(&e, "aria_label", true)?,
            },
            "segmented_control" => {
                let model = self.binding(
                    &e,
                    "e-model",
                    self.attr(&e, "e-model", ""),
                    Some(ValueKind::String),
                    true,
                    false,
                )?;
                let at = self.error(&e, "", "");
                let choices = self.choice_children(&e, "segmented_control", &path)?;
                Kind::SegmentedControl {
                    model,
                    choices,
                    color: self.optional(&e, "color", &|l| self.scale(l))?,
                    animation: self.optional(
                        &e,
                        "animation",
                        &words(
                            "animation",
                            &[
                                ("smooth", Some(crate::animation::Spring::SMOOTH)),
                                ("snappy", Some(crate::animation::Spring::SNAPPY)),
                                ("bouncy", Some(crate::animation::Spring::BOUNCY)),
                                ("none", None),
                            ],
                        ),
                    )?,
                    disabled: self.flag(&e, "disabled")?,
                    file: self.file(),
                    line: at.line,
                    column: at.column,
                }
            }
            "slider" => {
                let model = self.binding(
                    &e,
                    "e-model",
                    self.attr(&e, "e-model", ""),
                    Some(ValueKind::F32),
                    true,
                    false,
                )?;
                let bound = |name: &str| -> Result<Float, Error> {
                    self.float(&e, name, f32::MIN, f32::MAX, false)?
                        .ok_or_else(|| {
                            self.error(
                                &e,
                                "",
                                format!("<slider> needs '{name}', like egui's Slider range"),
                            )
                        })
                };
                let (min, max) = (bound("min")?, bound("max")?);
                if let (Expr::Const(Num::Lit(lo)), Expr::Const(Num::Lit(hi))) =
                    (&min.expr, &max.expr)
                    && hi <= lo
                {
                    return Err(self.error(
                        &e,
                        &max.attr,
                        format!("'max' is {hi:?}, but must be greater than 'min' ({lo:?})"),
                    ));
                }
                let step = self.float(&e, "step", 0.0, f32::MAX, false)?;
                if let Some(Expr::Const(Num::Lit(v))) = step.as_ref().map(|s| &s.expr)
                    && *v == 0.0
                {
                    return Err(self.error(&e, "step", "'step' must be greater than 0"));
                }
                let at = self.error(&e, "", "");
                Kind::Slider {
                    model,
                    min,
                    max,
                    step,
                    width: self.length(&e, "width")?,
                    disabled: self.flag(&e, "disabled")?,
                    aria_label: self.text_attr(&e, "aria_label", true)?,
                    file: self.file(),
                    line: at.line,
                    column: at.column,
                }
            }
            "text_edit" => {
                let multiline =
                    self.choice(&e, "multiline", "false", &["true", "false"])? == "true";
                let multiline = if multiline {
                    for name in ["input_type", "password_toggle_aria_label", "@submit"] {
                        if let Some(attr) = [name.to_owned(), format!(":{name}")]
                            .into_iter()
                            .find(|a| e.attrs.contains_key(a))
                        {
                            let why = if name == "@submit" {
                                "Enter starts a new line"
                            } else {
                                "passwords are single-line"
                            };
                            return Err(self.error(
                                &e,
                                &attr,
                                format!(
                                    "'{attr}' is not allowed on a multiline <text_edit>: {why}"
                                ),
                            ));
                        }
                    }
                    let at_least_one = |v: u8| {
                        if v >= 1 {
                            Ok(())
                        } else {
                            Err("'rows' must be at least 1".to_owned())
                        }
                    };
                    let rows = self
                        .numeric::<u8>(&e, "rows", &at_least_one, false)?
                        .unwrap_or(Expr::Const(Num::Lit(4)));
                    let max_rows = self.numeric::<u8>(&e, "max_rows", &|_| Ok(()), true)?;
                    if let (Expr::Const(Num::Lit(rows)), Some(Expr::Const(Num::Lit(max)))) =
                        (&rows, &max_rows)
                        && max < rows
                    {
                        let attr = if e.attrs.contains_key("max_rows") {
                            "max_rows"
                        } else {
                            ":max_rows"
                        };
                        return Err(self.error(
                            &e,
                            attr,
                            format!("'max_rows' is {max}, but must be at least 'rows' ({rows})"),
                        ));
                    }
                    Some(Box::new(Multiline { rows, max_rows }))
                } else {
                    for name in ["rows", "max_rows"] {
                        if let Some(attr) = [name.to_owned(), format!(":{name}")]
                            .into_iter()
                            .find(|a| e.attrs.contains_key(a))
                        {
                            return Err(self.error(
                                &e,
                                &attr,
                                format!("'{attr}' needs a multiline <text_edit>; add 'multiline'"),
                            ));
                        }
                    }
                    None
                };
                let size = self.value(
                    &e,
                    "size",
                    TextEditSize::Md,
                    &words(
                        "size",
                        &[
                            ("xs", TextEditSize::Xs),
                            ("sm", TextEditSize::Sm),
                            ("md", TextEditSize::Md),
                            ("lg", TextEditSize::Lg),
                        ],
                    ),
                )?;
                let variant = self.value(
                    &e,
                    "variant",
                    TextEditVariant::Outline,
                    &words(
                        "variant",
                        &[
                            ("subtle", TextEditVariant::Subtle),
                            ("outline", TextEditVariant::Outline),
                            ("flushed", TextEditVariant::Flushed),
                        ],
                    ),
                )?;
                Kind::TextEdit {
                    model: self.binding(
                        &e,
                        "e-model",
                        self.attr(&e, "e-model", ""),
                        Some(ValueKind::String),
                        true,
                        false,
                    )?,
                    size,
                    variant,
                    color: self.optional(&e, "color", &|l| self.scale(l))?,
                    placeholder: self.text_attr(&e, "placeholder", true)?,
                    width: self.optional_length(&e, "width")?,
                    disabled: self.flag(&e, "disabled")?,
                    read_only: self.flag(&e, "read_only")?,
                    is_invalid: self.flag(&e, "is_invalid")?,
                    input_type: self.value(
                        &e,
                        "input_type",
                        InputType::Text,
                        &words(
                            "input_type",
                            &[("text", InputType::Text), ("password", InputType::Password)],
                        ),
                    )?,
                    password_toggle_aria_label: self.text_attr(
                        &e,
                        "password_toggle_aria_label",
                        true,
                    )?,
                    aria_label: self.text_attr(&e, "aria_label", true)?,
                    multiline,
                    autofocus: self.choice(&e, "autofocus", "false", &["true", "false"])? == "true",
                    submit: self.event(&e, "@submit")?,
                    cancel: self.event(&e, "@cancel")?,
                    blur: self.event(&e, "@blur")?,
                }
            }
            "switch" => Kind::Switch {
                model: self.binding(
                    &e,
                    "e-model",
                    self.attr(&e, "e-model", ""),
                    Some(ValueKind::Bool),
                    true,
                    false,
                )?,
                size: self.value(
                    &e,
                    "size",
                    "md",
                    &words("size", &[("sm", "sm"), ("md", "md"), ("lg", "lg")]),
                )?,
                color: self.optional(&e, "color", &|l| self.scale(l))?,
                disabled: self.flag(&e, "disabled")?,
                aria_label: self.text_attr(&e, "aria_label", true)?,
            },
            "checkbox" => Kind::Checkbox {
                model: self.binding(
                    &e,
                    "e-model",
                    self.attr(&e, "e-model", ""),
                    Some(ValueKind::Bool),
                    true,
                    false,
                )?,
                label: self.text(&e, "", e.text.trim())?,
                label_style: {
                    if e.text.trim().is_empty()
                        && let Some(attr) = e
                            .attrs
                            .keys()
                            .find(|a| a.trim_start_matches(':').starts_with("label_style."))
                    {
                        return Err(self.error(
                            &e,
                            attr,
                            format!(
                                "'{attr}' styles the checkbox's text, so it needs text content"
                            ),
                        ));
                    }
                    self.text_style(&e, "label_style.")?
                },
                size: self.value(
                    &e,
                    "size",
                    "md",
                    &words("size", &[("sm", "sm"), ("md", "md"), ("lg", "lg")]),
                )?,
                color: self.optional(&e, "color", &|l| self.scale(l))?,
                disabled: self.flag(&e, "disabled")?,
                indeterminate: self.flag(&e, "indeterminate")?,
                aria_label: self.text_attr(&e, "aria_label", true)?,
            },
            "field" => self.field(e, &path)?,
            "form" => self.form(e, &path, key)?,
            "dialog" | "drawer" => self.modal(e, &path)?,
            _ => unreachable!(),
        };
        Ok(kind)
    }
}
