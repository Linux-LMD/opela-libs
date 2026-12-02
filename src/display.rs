//! Écran principal tel que le publie le compositeur dans `<XDG_RUNTIME_DIR>/opela/outputs.ini`
//! (port de `display_info` C++). Le fichier est remplacé de façon atomique à chaque changement
//! d'écran : [`Watcher`] compare sa date de modification. Un fichier absent donne un écran vide.

use std::{
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

use crate::settings::{parse_ini, split_list};

/// Un mode d'affichage publié (« 1920x1080@60000 », fréquence en millihertz).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mode {
    pub width: u32,
    pub height: u32,
    pub refresh_mhz: u32,
}

impl Mode {
    /// Lit « LxH@fréquence » ; `None` si le texte n'a pas cette forme.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (size, refresh) = text.split_once('@')?;
        let (width, height) = size.split_once('x')?;
        Some(Self {
            width: width.trim().parse().ok()?,
            height: height.trim().parse().ok()?,
            refresh_mhz: refresh.trim().parse().ok()?,
        })
    }

    /// Libellé affiché : « 1920 × 1080 · 60 Hz ».
    #[must_use]
    pub fn label(self) -> String {
        format!(
            "{} × {} · {} Hz",
            self.width,
            self.height,
            (f64::from(self.refresh_mhz) / 1000.0).round()
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DisplayInfo {
    /// Nom de la sortie ; vide si le compositeur n'a rien publié.
    pub name: String,
    pub width: i32,
    pub height: i32,
    /// Modes tels que publiés (« 1920x1080@60000 »), sans doublon ni entrée vide : c'est la valeur
    /// enregistrée dans `display/mode`.
    pub modes: Vec<String>,
}

impl DisplayInfo {
    /// Lit le fichier ; toute erreur d'entrée-sortie donne un écran inconnu.
    #[must_use]
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .map(|text| Self::parse(&text))
            .unwrap_or_default()
    }

    #[must_use]
    pub fn parse(text: &str) -> Self {
        let values = parse_ini(text);
        let number = |key: &str| values.get(key).and_then(|v| v.parse::<i32>().ok()).unwrap_or(0);
        let mut modes: Vec<String> = Vec::new();
        for mode in values
            .get("output/modes")
            .map(|v| split_list(v))
            .unwrap_or_default()
        {
            if !modes.contains(&mode) {
                modes.push(mode);
            }
        }
        Self {
            name: values.get("output/name").cloned().unwrap_or_default(),
            width: number("output/width"),
            height: number("output/height"),
            modes,
        }
    }
}

/// `<XDG_RUNTIME_DIR>/opela/outputs.ini`, ou `None` sans `XDG_RUNTIME_DIR` absolu.
#[must_use]
pub fn outputs_file() -> Option<PathBuf> {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from)?;
    runtime
        .is_absolute()
        .then(|| runtime.join("opela").join("outputs.ini"))
}

/// Détecte les changements du fichier publié par le compositeur.
#[derive(Debug)]
pub struct Watcher {
    path: Option<PathBuf>,
    modified: Option<SystemTime>,
}

impl Watcher {
    #[must_use]
    pub fn new(path: Option<PathBuf>) -> Self {
        let modified = path.as_deref().and_then(Self::mtime);
        Self { path, modified }
    }

    fn mtime(path: &Path) -> Option<SystemTime> {
        fs::metadata(path).and_then(|m| m.modified()).ok()
    }

    /// L'écran actuel, quel que soit le contenu du fichier.
    #[must_use]
    pub fn current(&self) -> DisplayInfo {
        self.path.as_deref().map(DisplayInfo::load).unwrap_or_default()
    }

    /// Le nouvel état si le fichier a changé (ou disparu) depuis le dernier appel.
    pub fn poll(&mut self) -> Option<DisplayInfo> {
        let modified = self.path.as_deref().and_then(Self::mtime);
        if modified == self.modified {
            return None;
        }
        self.modified = modified;
        Some(self.current())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PUBLISHED: &str =
        "[output]\nname=Virtual-1\nwidth=1920\nheight=1080\nmodes=1920x1080@60000,1280x720@59940,1920x1080@60000\n";

    #[test]
    fn reads_the_published_output() {
        let info = DisplayInfo::parse(PUBLISHED);
        assert_eq!(info.name, "Virtual-1");
        assert_eq!((info.width, info.height), (1920, 1080));
        assert_eq!(info.modes, ["1920x1080@60000", "1280x720@59940"]);
    }

    #[test]
    fn missing_or_empty_file_is_an_unknown_screen() {
        assert_eq!(DisplayInfo::parse(""), DisplayInfo::default());
        assert_eq!(
            DisplayInfo::load(Path::new("/nonexistent/outputs.ini")),
            DisplayInfo::default()
        );
    }

    #[test]
    fn garbage_numbers_and_empty_modes_are_ignored() {
        let info = DisplayInfo::parse("[output]\nwidth=abc\nmodes=\n");
        assert_eq!((info.width, info.height), (0, 0));
        assert!(info.modes.is_empty());
    }

    #[test]
    fn mode_label_rounds_the_refresh_rate() {
        let mode = Mode::parse("1920x1080@59940").expect("mode valide");
        assert_eq!(mode.label(), "1920 × 1080 · 60 Hz");
        assert_eq!(Mode::parse("1920x1080"), None);
        assert_eq!(Mode::parse("axb@1"), None);
    }

    #[test]
    fn watcher_follows_the_file() {
        let dir = std::env::temp_dir().join(format!("opela-display-test-{}", std::process::id()));
        fs::create_dir_all(&dir).expect("dossier de test");
        let path = dir.join("outputs.ini");
        let mut watcher = Watcher::new(Some(path.clone()));
        assert!(watcher.poll().is_none());
        fs::write(&path, PUBLISHED).expect("écriture");
        let seen = watcher.poll().expect("fichier créé");
        assert_eq!(seen.name, "Virtual-1");
        assert!(watcher.poll().is_none());
        fs::remove_file(&path).expect("suppression");
        assert_eq!(watcher.poll(), Some(DisplayInfo::default()));
        fs::remove_dir_all(&dir).expect("nettoyage");
    }
}
