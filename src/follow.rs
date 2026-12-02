//! Suivi en direct des réglages du bureau : Paramètres réécrit `desktop.ini`, les autres programmes
//! reportent aussitôt le thème et les réglages sur leurs fenêtres.

use std::{cell::RefCell, rc::Rc, time::Duration};

use crate::{
    settings::{self, DesktopSettings, Watcher},
    theme::{self, Palette},
};

/// Relecture du fichier de réglages, et du thème « auto » qui dépend de l'heure.
const POLL: Duration = Duration::from_millis(500);

/// Appelle `on_change` tout de suite, puis à chaque changement des réglages ou de la palette. Le
/// suivi s'arrête quand la minuterie retournée est détruite : la garder en vie.
pub fn follow_settings(on_change: impl Fn(&DesktopSettings, Palette) + 'static) -> slint::Timer {
    let mut watcher = Watcher::new(settings::settings_file());
    let mut settings = DesktopSettings::load(watcher.path());
    let mut palette = theme::palette(&settings, theme::local_hour());
    on_change(&settings, palette);

    let on_change = Rc::new(RefCell::new(on_change));
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, POLL, move || {
        let mut changed = false;
        if let Some(new) = watcher.poll() {
            changed = new != settings;
            settings = new;
        }
        let new_palette = theme::palette(&settings, theme::local_hour());
        if new_palette != palette {
            palette = new_palette;
            changed = true;
        }
        if changed {
            (on_change.borrow())(&settings, palette);
        }
    });
    timer
}
