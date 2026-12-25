use std::sync::LazyLock;

/// Optional Lucide icons, embedded as white SVGs for egui tinting.
#[cfg(feature = "lucide_icon")]
pub mod lucide;

/// Built-in icons for component behavior and status feedback: a few of the Lucide icons,
/// there without the `lucide_icon` feature.
/// Enable `lucide_icon` for general-purpose application icons.
pub struct Icons {
    pub close: egui::ImageSource<'static>,
    pub arrow_down: egui::ImageSource<'static>,
    pub eye: egui::ImageSource<'static>,
    pub eye_slash: egui::ImageSource<'static>,

    pub success: egui::ImageSource<'static>,
    pub warning: egui::ImageSource<'static>,
    pub error: egui::ImageSource<'static>,
}

pub static ICONS: LazyLock<Icons> = LazyLock::new(|| Icons {
    close: egui::include_image!("../../assets/lucide/x.svg"),
    arrow_down: egui::include_image!("../../assets/lucide/chevron-down.svg"),
    eye: egui::include_image!("../../assets/lucide/eye.svg"),
    eye_slash: egui::include_image!("../../assets/lucide/eye-off.svg"),

    success: egui::include_image!("../../assets/lucide/circle-check.svg"),
    warning: egui::include_image!("../../assets/lucide/circle-alert.svg"),
    error: egui::include_image!("../../assets/lucide/circle-x.svg"),
});
