//! Publie le chemin de la bibliothèque Slint (`ui/lib.slint`) : les `build.rs` des applications la
//! lisent dans `DEP_OPELA_UI` et la déclarent sous le nom `@opela` (cf. `opela::slint_config`).

fn main() {
    let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/lib.slint");
    println!("cargo::rerun-if-changed=ui");
    println!("cargo::metadata=ui={}", ui.display());
}
