# Opela — libs

Crate Rust `opela`, partagé par le shell et les applications :

- `src/settings.rs` : réglages du bureau, enregistrés dans `~/.config/opela/desktop.ini` (format INI de
  `QSettings`, partagé avec le compositeur) : lecture, écriture ciblée et détection des changements ;
- `src/theme.rs` : accents, fonds d'écran, thème clair/sombre/auto ;
- `src/launcher.rs` : lancement des applications Opela ;
- `src/display.rs` : écran publié par le compositeur ;
- `src/network/` : client NetworkManager et logique de la page réseau ;
- `src/bluetooth/` : client BlueZ, agent d'appairage et logique de la page Bluetooth (test en lecture
  seule sur le vrai bus : `cargo test -p opela live_ -- --ignored`) ;
- `ui/` : bibliothèque Slint `@opela` (`Theme`, `AppFrame`, `Sidebar`, `SidebarLayout`, `ChoiceGroup`,
  `EmptyState`, `TextButton`, `IconPaths`). `ui/icon-paths.slint` est généré par
  `scripts/gen_icon_paths.py` depuis `resources/icons/symbolic/`.

Les applications déclarent la bibliothèque Slint dans leur `build.rs` (voir `src/lib.rs`).

Se construit depuis le workspace Cargo du dépôt principal :
```
git clone --recurse-submodules https://github.com/Linux-LMD/opela.git
```
