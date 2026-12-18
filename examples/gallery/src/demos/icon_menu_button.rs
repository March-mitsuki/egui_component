use super::Draw;
use eframe::egui;
use egui_component::{
    components::icon_menu_button::{self, IconWithTooltip},
    icon::lucide,
    theme::Theme,
    toast,
};

pub const EXAMPLES: &[(&str, Draw)] = &[("preview", preview)];

pub fn preview(ui: &mut egui::Ui, theme: &Theme) {
    let ctx = ui.ctx().clone();
    // The first icon is the main action; the others are in the menu.
    let icons = vec![
        IconWithTooltip { icon: lucide::TEXT_ALIGN_START, tooltip: "Align left".into() },
        IconWithTooltip { icon: lucide::TEXT_ALIGN_CENTER, tooltip: "Align center".into() },
        IconWithTooltip { icon: lucide::TEXT_ALIGN_END, tooltip: "Align right".into() },
    ];
    icon_menu_button::render(
        ui,
        ui.scope_id().with("align"),
        icons,
        |index| toast::create(&ctx, format!("Picked icon {}", index + 1), toast::ToastKind::Info),
        theme,
        icon_menu_button::Style::new(theme),
        Default::default(),
    );
}
