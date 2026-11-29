# Changelog

Breaking changes and migration instructions are recorded here.

## 0.4.0

### Breaking changes

- Starting with `egui_component` 0.4.0, the supported egui version is 0.37. Update your direct `egui`, `eframe`, and `egui_extras` dependencies to 0.37 if you use them.
- `scroll_area::Style` constructors are renamed to follow the other components: `Style::new(theme)` is now a plain viewport without a frame or padding (the previous `Style::new_no_frame()`), and the framed viewport is `Style::new_with_frame(theme)` (the previous `Style::new(theme)`). Existing calls to `Style::new(theme)` still compile but lose the frame, so rename them to `new_with_frame`, then replace `Style::new_no_frame()` with `Style::new(theme)`. Both keep their previous frame, padding and sizes.
- Form and scroll area ID parameters now require `egui::AsIdSalt`, and `drawer::render` requires `Hash + Debug` for its ID. If your custom ID type previously implemented only `Hash`, add `#[derive(Debug)]` or implement `Debug` manually.
- Each component's `Style` now holds only appearance: colors, sizes, spacing, fonts, frames and alignment. Behavior, state, content and accessible names move into an `Options` struct that `render` takes after `style` (in `select::render`, before the trailing `menu_render` closure). `Options` implements `Default` and has builders, and its strings are borrowed `&str`. Pass `Default::default()` to keep the previous defaults, and move builder calls such as `.disabled(true)` from the style to the options, for example `button::render(ui, "Save", style, button::Options::default().state(ButtonState::Loading))`. Full struct literals and exhaustive destructuring patterns of these `Style`s drop the moved fields. Moved fields by component:
  - `text`: `selectable` and `sense`. `.selectable(false).sense(egui::Sense::click())` makes text clickable; read `clicked()` or `double_clicked()` from the returned `Response`. Without `.selectable(false)` a double click also selects a word.
  - `code`: `selectable`.
  - `button`: `state`, and the new `aria_label`.
  - `switch`: `disabled`, and the new `aria_label`.
  - `text_edit` (`render` and `render_multiline`): `placeholder` and `input_type`, and the new `disabled`, `read_only`, `password_toggle_aria_label` (default `"Show password"`) and `aria_label`.
  - `select`: `placeholder`, `disabled`, `is_invalid` and `popup_close_behavior`, and the new `aria_label`; `render(ui, id, selected_text, style, options, menu_render)`.
  - `slider`: `disabled` and `step`, and the new `aria_label`.
  - `segmented_control`: `disabled`.
  - `accordion`: `default_open` and `disabled`, and the `description` parameter, which becomes `Options::description`: `render(ui, id, title, open, body, style, options)`.
  - `avatar` and `icon`: `sense`, into the existing `icon::Options`.
  - `navigation`: the new `current_kind`.
  - `scroll_area` (`render` and `render_global`): `scroll_offset`.
  - `dialog`: `title`, which identifies the modal.
  - `window`: `init_pos` and `collapsible`, into the new `window::Options`.
  - `color_picker`: `alpha` and `disabled`, into the existing `color_picker::Options`.
  - `icon_menu_button`: `menu.close_behavior` as `close_behavior`, and the new `menu_handle_aria_label` (default `"More options"`).
  - `menu_button` and `tooltip`: `close_behavior`; `menu_button::render(ui, id, button_render, menu_render, style, options)` and `tooltip::render(target, content, &style, options)`.

  An `aria_label` option names a control for screen readers, like `aria-label`, replacing its visible text: for example `.aria_label("Delete Buy milk")` on one of many Delete buttons, or on a switch, slider or input without a visible label. A `text_edit` placeholder is not a name, since it disappears once there is text. `checkbox`, `drawer`, `calendar` and `date_picker` are new in this release and follow the same split.
- `color_picker::Style` replaces `size: f32` with `width: f32` and `height: f32`. To keep a square swatch, set both to the previous size. Full struct literals also need `border_stroke` and `corner_radius`. Use `Style::new(theme).width(...).height(...)` to keep the default border and radius, or override them with `.border_stroke(...)` and `.corner_radius(...)`. The default swatch is still 32 × 32, and its transparency checkerboard keeps square tiles inside the rounded outline.
- `icon_button::Style` replaces the public `size: f32` field with `width: f32` and `height: f32`. Replace direct reads of `style.size` with the dimension you need. In struct literals, replace `size` with both fields. The `.size(value)` builder still sets both dimensions, while `.width(value)` and `.height(value)` set them independently.
- `button::Style` adds the public `content_align: egui::Align` field. Add `content_align: egui::Align::Center` to struct literals that list every field to preserve centered alignment. Include the field or use `..` in exhaustive destructuring patterns. Constructors default to `Center`. Use `.content_align(...)` with `Min`, `Center`, or `Max` to align the entire content group to the left, center, or right.
- The `Style` structs in `accordion`, `avatar`, `button`, `icon`, `icon_button`, `navigation`, `select`, `slider`, `switch` add the public field `focus_ring: theme::FocusRing` (`slider::Style` replaces its `focus_color: Color32`). In struct literals that list every field, add `focus_ring: theme.focus_ring` to match the constructor default. In exhaustive destructuring patterns, include `focus_ring` or use `..`.
- Theme JSON now requires a `focus_ring` object in both `light` and `dark`, with `color` and `width`; components draw their keyboard focus indicator from it, and the focused border of `text_edit` uses its width. Add for example `"focus_ring": { "color": <color>, "width": 2.0 }` to each mode, or compute the color with `theme_gen::auto_focus_color(&theme)`. Keep the color at least 3:1 against your backgrounds. `theme_gen::generate` derives the color from the generated primary, unless `Options::focus_ring_color` is set, and takes the width from `Options::focus_ring_width`.
- `theme_gen::Options` adds `focus_ring_color_light: Option<Color32>` and `focus_ring_color_dark: Option<Color32>` (default `None`, derived per mode) and `focus_ring_width: f32` (default `2.0`, shared by both modes). Add them to full struct literals, or use `..Default::default()`. `theme_gen::apply_focus_ring(theme, color, width)` sets one mode's ring.
- `theme::Color.foreground` is now a required `Color32` instead of `Option<Color32>`. Theme JSON must give `foreground` on every color scale (`primary`, `gray`, `red`, `green`, `blue`, `yellow`, `orange`) in both modes. Previously a missing value fell back to `colors.fg.base` for solid button text and to white for the switch knob; to keep that look, set it to `fg.base`, or pick whichever of `fg.base` and `bg.base` contrasts more with `l5`–`l7`, as the gallery theme now does. `theme_gen::generate` already fills every scale. In Rust, replace `Some(color)` with `color` and drop `unwrap_or(...)`.
- `Color::to_button_palette` no longer takes a `&Theme`: call `color.to_button_palette(variant)`.
- `UiTheme::dummy` (debug builds only) is removed. Use `theme_gen::generate` or an existing theme file to create a theme.
- `accordion::Style` adds the public field `show_body_guide: bool`. Add `show_body_guide: false` to full struct literals. In exhaustive destructuring patterns, include the field or use `..`. The guide defaults to off. Enable it with `.show_body_guide(true)`.
- `accordion::Style` replaces `padding: i8` with `header_padding_y: i8` for the padding above and below the title and `body_indent: i8` for the left indent when the guide is enabled. Both default to `12` and clamp negative values to zero. Replace `padding` with the two new fields in full struct literals and exhaustive destructuring patterns. Accordion titles now accept any `Into<egui::WidgetText>`. Pass `egui::RichText` to customize the title, and its explicit color also applies to the hover underline. The default header is transparent and borderless, with a title underline on hover. If you customize `hover_background`, a transparent value now inherits `background`.
- `egui_component` no longer enables `egui_extras`' `all_loaders` feature; it now enables only `svg`, which the built-in icons need. Applications that load other images, such as `avatar` URLs over `http(s)://` or `file://`, PNG/JPEG, GIF, or WebP, must enable the matching loaders on their own `egui_extras` dependency, for example `egui_extras = { version = "0.37", features = ["all_loaders"] }`, and keep calling `egui_extras::install_image_loaders(ctx)`. Without them, `avatar` falls back to the name initial.
- `card::render` now returns `egui::InnerResponse<R>`, like `egui::Frame::show`: the closure's value and the response for the whole card, frame included. Its `renderer` is `impl FnOnce(&mut Ui) -> R` instead of `impl FnOnce(&mut Ui)`. Calls written as statements (`card::render(...);`) need no change. Where a call was used as a `()` expression, for example a match arm or the last expression of a closure that must return `()`, add a trailing `;`. Read `.response.rect` to get the card's size, or `.inner` for a value returned from the closure.
- `field::render` now requires `input_content` to return the input control's `egui::Response`, and returns `InnerResponse<Response>` instead of `InnerResponse<R>`. Clicking the label focuses that control, and toggle controls such as `switch` also toggle. In most cases, remove the trailing `;` in the closure so it returns the widget's response; `form.field` and `form.field_with_error` already return it. To pass other data out of the closure, assign it to a variable declared outside. Field labels are no longer selectable and are not Tab stops.
- `icon_button::render` now takes an accessible name: `render(ui, icon, aria_label, style)`. Screen readers read `aria_label` (like `aria-label`); it is not drawn. Pass a short, localized action name such as `"Close"`. Throughout the crate, `label` now means text drawn on screen and `aria_label` a name only screen readers read.
- `icon::render` adds an `options: icon::Options` parameter: `render(ui, icon, style, options)`. Pass `Default::default()` for decorative icons. Set `Options::aria_label` to name an icon: interactive icons (for example a drag handle with `icon::Options::default().sense(egui::Sense::drag())`) are then exposed as buttons, hover-only icons as images. Debug builds log a warning once for an interactive icon without one.
- `calendar::render_with_options`, `date_picker::render_with_options` and `color_picker::render_with_options` are removed; `render` now takes their `options` argument as the last parameter. Rename `render_with_options` calls to `render`, and add `Default::default()` to existing `render` calls.
- `dialog::render_header` and `drawer::render_header` add an `options: HeaderOptions` last parameter, and `window::render` adds `options: window::Options`. Pass `Default::default()`, or set `close_aria_label` (and `collapse_aria_label` for `window`) to localize the screen-reader names of the close button and collapse toggle, which default to `"Close"` and `"Collapse"`.
- `toast::custom` adds an `announcement: Option<&str>` parameter before `content`: `custom(ctx, kind, duration, announcement, content)`. Pass `None` when the content draws its own text, which screen readers announce; pass `Some("...")` to name a toast whose content has no text, such as a progress bar alone.
- `progress::render` adds an `options: progress::Options` last parameter: `render(ui, value, style, options)`. Pass `Default::default()`, or set `Options::aria_label` to name the bar for screen readers, which read it with the percentage, for example `progress::Options::default().aria_label("Upload")`.
- The third parameter of `navigation::render` is renamed from `selected` to `current`; its type and meaning are unchanged.
- `FontManager::set_egui_fonts` is removed; call `FontManager::apply`, which it already forwarded to. `get_egui_font_family_with_style` is merged into `get_egui_font_family`, which now takes `italic: bool` as its last argument: add `false` to existing calls, and rename `get_egui_font_family_with_style` calls to `get_egui_font_family`.
- `FontManager::load_from_bytes` and `replace_family` take font bytes as egui's shared `Blob` (re-exported as `font::manager::Blob`) instead of `&[u8]`, so the manager no longer copies each font twice, and the faces of one collection share its bytes. Wrap bytes in an `Arc`: `load_from_bytes("ui", Arc::new(bytes), 0)`, `Arc::new(include_bytes!("font.ttf"))`, and `replace_family("ui", &[(Arc::new(regular), 0)])`; clone one `Blob` to register several faces of a `.ttc`/`.otc`. `FontFace::data` is a `Blob` too.
- `FontManager::load_from_file(family, path)` is replaced by `FontManager::read_file(path) -> Blob`, which reads a file once; register its faces with `load_from_bytes(family, data.clone(), index)`. The old function could only load face 0.
- `FontFace` adds the public field `weights: Option<(FontWeight, FontWeight)>`. Variable fonts with a `wght` axis now draw every weight on the axis: Bold text in a variable font is bold instead of the font's default weight. Such a face still takes the slot of the weight it declares (Noto Sans CJK VF declares Thin), which `remove_face` uses. Add `weights: None` to full struct literals.
- `text::Style` adds the public fields `underline: egui::Stroke` and `strikethrough: egui::Stroke`, named after egui's `TextFormat` fields. Add `underline: egui::Stroke::NONE` and `strikethrough: egui::Stroke::NONE` to full struct literals to keep undecorated text. In exhaustive destructuring patterns, include both fields or use `..`. Constructors default both to `Stroke::NONE`; draw a line with `.underline(Stroke::new(1.0, color))` or `.strikethrough(...)`, each with its own width and color.

### Color picker behavior changes

- The color picker popup now uses a saturation/value plane, hue and optional alpha bars, and a ghost button to switch between HEX and RGB(A) inputs. Alpha input uses `0–1` instead of the previous `0–255` slider scale; RGB inputs remain integers in `0–255`. Update UI automation and user instructions that depend on the old popup layout or alpha scale.
- HEX input accepts an optional `#` and normalizes valid edits on Enter or focus loss. With alpha disabled, it displays `#rrggbb`; with alpha enabled, it displays `#rrggbbaa`. Valid edits still update the color immediately; invalid drafts preserve the last valid color. Validation outlines appear on Enter or focus loss. Error text is opt-in through `Options::error_message`, which maps `ColorInputError` to an application-localized `String`.
- `alpha` and `disabled` move from `Style` to `Options` (see Breaking changes), and the lossless `hex_to_rgba` / `rgba_to_hex` helpers are new.

### Form behavior changes

- Pressing Enter in a single-line input registered with `form.field` or `form.field_with_error` now requests submission, so `submitted` becomes `true` when the form is valid. The input keeps focus after submitting. Multiline inputs still insert a newline, and Enter used to confirm an IME composition does not submit. To keep the previous behavior, use `Form::new(id).submit_on_enter(false)`.

### Text edit behavior changes

- `render_multiline` now stops growing at `Style::max_rows` rows (default `5`) and scrolls inside its frame, keeping the border and focus ring in place; previously it grew with its text without limit. `rows` is still the minimum height. Set `.max_rows(None)` to keep growing, or `.max_rows(Some(n))` with `n` equal to `rows` for a fixed height like an HTML textarea. Full `text_edit::Style` struct literals need the new `max_rows` field.
- In password inputs, Tab now moves from the input to the show/hide toggle, then to the next control; previously the toggle came first. Clicking the toggle with a pointer keeps focus in the input, while toggling with the keyboard keeps focus on the toggle.

### Progress behavior changes

- `progress::Style::new` now defaults `width` to `f32::INFINITY`, so the bar fills the available width like egui's `ProgressBar`; previously it was 240 points wide. To keep the previous size, set `.width(240.0)`.

### Segmented control behavior changes

- In a right-to-left layout (`egui::Layout::right_to_left`, or a vertical layout with `cross_align` `Max`), `segmented_control::render` now keeps its choices in order from left to right and places the group at the end of the row. Previously egui's horizontal layout followed the parent and drew the choices in reverse, so ArrowRight moved the selection to the left. In such a layout the choices do not wrap, and the first pass after the group's width changes is discarded and redrawn. Other layouts are unchanged.

### Button behavior changes

- `button::render` now fills the space its layout allocates, like egui's `Button`. In a justified layout (`cross_justify` or `main_justify`, for example `egui::Layout::top_down_justified`) the button stretches to the slot and its content follows `content_align`; previously it was painted at its content size inside a larger clickable area. Outside justified layouts nothing changes. To keep a button at its content size in a justified layout, wrap it in a non-justified layout, such as `ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| button::render(...))`.

### Accessibility and keyboard behavior changes

These changes follow the WAI-ARIA Authoring Practices and WCAG. They need no code changes unless noted, but may affect UI automation.

- `icon` and `avatar` now default to `Sense::hover()`, so decorative icons and avatars are no longer Tab stops. Pass `Options::default().sense(egui::Sense::click())` to make one clickable; prefer `icon_button` for clickable icons.
- Tooltips from `tooltip::render` also appear while the target has keyboard focus, and Escape dismisses them until the pointer leaves and focus moves away.
- A `button` in the `Loading` state stays focusable but cannot be activated, so focus is not lost after pressing it. Disabled buttons are still not focusable.
- `segmented_control` is now a single Tab stop on the selected choice. ArrowLeft/ArrowRight (and ArrowUp/ArrowDown) select the previous or next choice, wrapping at the ends. Choices are exposed as radio buttons.
- `dialog::render` and `drawer::render` move focus to their first control when they open, keep Tab and Shift+Tab inside, and return focus to the control that opened them once they close.
- `select` and `menu_button`/`icon_menu_button` popups are keyboard operable: Enter, Space, ArrowDown or ArrowUp opens the popup and focuses the selected option or the first item; ArrowDown/ArrowUp move between items (wrapping), Home/End jump to the ends, Enter or Space activates an item and closes the popup, and Tab or Escape closes it. Focus returns to the trigger after closing. The arrow keys move between this crate's buttons and select items; other widgets remain reachable with Tab.
- Keyboard focus rings are now drawn inside every control, so they are never clipped and take no extra space. A 1px line in black or white (whichever contrasts with the ring, see `FocusRing::separator_color`) separates the ring from the control's fill, so the ring stays visible on solid fills such as a selected calendar day, which previously showed no visible ring. Previously most rings were drawn around the control and overlapped its edge.
- Buttons, icon buttons, switches, select triggers and options, avatars, the window collapse toggle and menu triggers now report roles, names and states (pressed, checked, expanded) to screen readers through AccessKit.
- `field::render` links its label to the control (like `<label for>`), so screen readers announce the label as the control's name. `Form::field` and `field_with_error` mark a field with a displayed error as invalid and link the error message as its description (like `aria-invalid` and `aria-describedby`).
- `dialog::render` and `drawer::render` are exposed as modal dialogs (`role="dialog"`, `aria-modal`). `dialog::render_header` and `drawer::render_header` name the enclosing dialog after their title (like `aria-labelledby`).
- `tooltip::render` links the open tooltip to its target as a description. The `date_picker` trigger reports a dialog popup, and its calendar popup is a non-modal dialog. Calendar days report whether they are selected, and today is marked like `aria-current="date"`.
- `slider` reports its minimum, maximum and step. Arrow keys on a focused slider no longer also move keyboard focus to a neighboring control.
- The color picker's saturation/brightness plane and hue/alpha bars show the focus ring and are operable with the arrow keys (1% per press, 10% with Shift). They are exposed as sliders, named in English by default; localize the names with `color_picker::Options::aria_labels`.
- `switch` no longer toggles on Enter, matching `checkbox`: Space, a pointer click, or clicking its `field` label toggles it, and Enter stays free for form submission.
- `navigation` items are exposed as links instead of toggle buttons, and the current item is marked like HTML `aria-current` (`Page` by default; set `.current_kind(navigation::Current::Location)` for a table of contents). Wrap a list of items in `navigation::group(ui, label, ...)` to expose it as a named navigation landmark.
- New `theme_gen::audit(&theme)` lists the color pairs that fail WCAG contrast (`theme_gen::contrast_checks` lists all of them), as errors (text below 4.5:1, focus ring below 3:1 on backgrounds) or warnings (surface button text on `l0`, and a focus ring below 9:1 against its separator line, which then no longer guarantees a visible indicator on every fill, per WCAG technique C40). Themes from `theme_gen::generate` have no errors. The gallery theme (`examples/theme.json`) is regenerated from the default seed and passes, so its colors changed slightly: for example the light primary is now `#584EDC` instead of `#6B65F5`. The gallery's theme generator can check pasted JSON without importing it.
- Toasts are live regions: info and success toasts are announced politely (`role="status"`), warning and error toasts immediately (`role="alert"`). The auto-dismiss timer now also pauses while keyboard focus is inside a toast, not only while it is hovered. Announcements depend on the platform's AccessKit adapter; eframe on the web does not provide one.

## 0.3.0

### Breaking changes

- Toast state is now stored in egui's temporary Context data instead of a process-wide global manager. Separate Contexts have independent toast queues, positions, IDs, custom content, and animation state. Cloned handles of the same Context share state. Toasts are not serialized.
- `toast::create`, `custom`, `dismiss`, `set_position`, `info`, `success`, `warning`, and `error` now require `&egui::Context` as their first argument. Use the same Context for creation, dismissal, and rendering; a toast ID is only meaningful within its originating Context. `toast::renderer(ui, theme)` is unchanged and uses `ui.ctx()`.

```rust
// Before
toast::success("Saved");
toast::dismiss(id);

// After
toast::success(ui.ctx(), "Saved");
toast::dismiss(ui.ctx(), id);
```

For background tasks, clone the application's Context and pass a reference to it. Toast mutations request a repaint automatically. Custom UI callbacks may still create or dismiss toasts.
