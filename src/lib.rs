//! Bibliothèque partagée d'Opela : réglages du bureau (`~/.config/opela/desktop.ini`), thème,
//! lancement d'applications et, dans `ui/`, les composants Slint communs (`@opela`).
//!
//! Dans le `build.rs` d'une application qui utilise Slint :
//! ```ignore
//! let ui = std::env::var("DEP_OPELA_UI").expect("dépendance opela");
//! let config = slint_build::CompilerConfiguration::new()
//!     .with_library_paths([("opela".to_owned(), ui.into())].into());
//! slint_build::compile_with_config("ui/main.slint", config).unwrap();
//! ```
//! puis `import { Theme, AppWindow } from "@opela";` dans le `.slint`.

pub mod bluetooth;
pub mod display;
pub mod follow;
pub mod launcher;
pub mod network;
pub mod settings;
pub mod theme;

pub use follow::follow_settings;

/// Reporte une [`theme::Palette`] sur la globale `Theme` d'une fenêtre Slint (Slint instancie les
/// globales par fenêtre) : `opela::apply_theme!(window, Theme, palette)`.
#[macro_export]
macro_rules! apply_theme {
    ($window:expr, $theme:ty, $palette:expr) => {{
        use ::slint::ComponentHandle as _;
        let palette: $crate::theme::Palette = $palette;
        let color = ::slint::Color::from_argb_encoded;
        let theme = $window.global::<$theme>();
        theme.set_dark(palette.dark);
        theme.set_accent(color(palette.accent));
        theme.set_wallpaper_accent(color(palette.wallpaper_accent));
        theme.set_wallpaper_top(color(palette.wallpaper_top));
        theme.set_wallpaper_bottom(color(palette.wallpaper_bottom));
    }};
}
