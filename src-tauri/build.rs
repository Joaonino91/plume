use std::{env, fs, path::PathBuf};

fn main() {
    embed_translations();
    tauri_build::build();
}

/// Embarque dans l'exe les fichiers de traduction listés dans `src/i18n/languages.json`,
/// pour que le Rust (menu et infobulle de la zone de notification) utilise les mêmes textes
/// que l'interface. Ajouter une langue = ajouter son fichier et une ligne dans cette liste.
fn embed_translations() {
    #[derive(serde::Deserialize)]
    struct Language {
        code: String,
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let i18n_dir = manifest_dir.join("..").join("src").join("i18n");
    println!("cargo:rerun-if-changed={}", i18n_dir.display());

    let list_path = i18n_dir.join("languages.json");
    let list_text = fs::read_to_string(&list_path).expect("src/i18n/languages.json introuvable");
    let languages: Vec<Language> =
        serde_json::from_str(&list_text).expect("src/i18n/languages.json n'est pas un JSON valide");

    let mut code = String::from("pub static LANGUAGES: &[(&str, &str)] = &[\n");
    for language in &languages {
        let file = i18n_dir.join(format!("{}.json", language.code));
        assert!(file.exists(), "Fichier de traduction manquant : {}", file.display());
        code.push_str(&format!(
            "    ({:?}, include_str!({:?})),\n",
            language.code,
            file.display().to_string()
        ));
    }
    code.push_str("];\n");

    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR")).join("i18n_files.rs");
    fs::write(out, code).expect("impossible d'écrire i18n_files.rs");
}
