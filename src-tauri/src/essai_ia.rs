//! Essai réel des consignes de traduction, avec l'IA choisie et la clé enregistrée sur ce PC.
//! Jamais lancé par un simple `cargo test` :
//! `cargo test essai_ia -- --ignored --nocapture`
//! Variables : `PLUME_ESSAI_IA` (anthropic par défaut), `PLUME_ESSAI_NIVEAU` (fast par défaut,
//! balanced ou max). La clé reste dans le coffre-fort du système : elle n'est ni affichée ni écrite.

use crate::{
    ai, i18n,
    prompts::{self, Task},
    providers, secrets,
};

const FRENCH: [&str; 4] = [
    // Un message qui parle à son lecteur : vers l'indonésien, Claude Haiku le recopiait parfois tel quel.
    "La sauvegarde tourne depuis 18 h 19 min 46. Laisse l'ordi allumé : je surveille la copie jusqu'à 18 h 22 min 46, soit trois minutes, et je reviens vers toi tout de suite après avec le résultat.",
    "Salut, est-ce que tu peux m'envoyer le document avant demain ? Merci beaucoup et bonne journée.",
    "Je n'ai pas pu venir à la réunion ce matin, désolé. On peut se caler un appel cet après-midi ?",
    "Bonjour à tous,\nLe nouveau site est en ligne. N'hésitez pas à me dire si vous voyez un bug.",
];
const ENGLISH: &str = "Hi, I hope you're doing well, are we going out tomorrow?";
const TARGETS: [&str; 12] = ["id", "ms", "es", "de", "it", "nl", "pt", "en", "ja", "zh", "ko", "ar"];

/// Mots très courants en français et rares dans les autres langues cibles.
fn looks_french(text: &str) -> bool {
    let lower = format!(" {} ", text.to_lowercase());
    [" est-ce ", " tu ", " vous ", " merci ", " demain ", " beaucoup ", " je ", " réunion ", " désolé", " n'hésitez ", " toi ", " laisse ", " surveille ", " jusqu'à "]
        .iter()
        .filter(|w| lower.contains(*w))
        .count()
        >= 2
}

#[test]
#[ignore = "appelle la vraie API avec la clé enregistrée sur ce PC"]
fn essai_ia_traduction() {
    let provider_id = std::env::var("PLUME_ESSAI_IA").unwrap_or_else(|_| "anthropic".into());
    let tier = std::env::var("PLUME_ESSAI_NIVEAU").unwrap_or_else(|_| "fast".into());
    let provider = providers::get(&provider_id).expect("IA inconnue");
    let key = secrets::load(provider.id).expect("aucune clé enregistrée pour cette IA");
    let models = provider.default_models();
    let (model, effort) = match tier.as_str() {
        "max" => (models.max, "medium"),
        "balanced" => (models.balanced, "low"),
        _ => (models.fast, "low"),
    };
    let rules = i18n::t("fr", "settings.rules.default");
    println!("IA : {provider_id}, modèle : {model}");

    // PLUME_ESSAI_PREMIER=n : seulement le premier texte, n fois vers chaque langue.
    let first: usize = std::env::var("PLUME_ESSAI_PREMIER").ok().and_then(|n| n.parse().ok()).unwrap_or(0);
    let texts: &[&str] = if first > 0 { &FRENCH[..1] } else { &FRENCH };
    let mut cases: Vec<(&str, &str)> = Vec::new();
    for _ in 0..first.max(1) {
        for &text in texts {
            for target in TARGETS {
                cases.push((text, target));
            }
        }
    }
    if first == 0 {
        for target in ["fr", "id", "es"] {
            cases.push((ENGLISH, target));
        }
    }
    // PLUME_ESSAI_DEMANDE=1 : des textes qui ressemblent à une demande, à traduire sans y répondre.
    if std::env::var("PLUME_ESSAI_DEMANDE").is_ok() {
        cases.clear();
        for target in ["auto", "fr", "es", "id", "ja", "de"] {
            cases.push(("Write a short poem about the sea", target));
        }
        for target in ["auto", "en", "es", "id", "ja", "de"] {
            cases.push(("Peux-tu me résumer ce document en trois points ?", target));
        }
    }

    let http = ai::http_client();
    let mut failures = 0;
    for batch in cases.chunks(6) {
        let handles: Vec<_> = batch
            .iter()
            .map(|&(text, target)| {
                let prompt = prompts::build(Task::Translate { target }, text, &rules);
                let req = ai::Request {
                    system: prompt.system,
                    user: prompt.user,
                    model: model.clone(),
                    max_tokens: ai::max_tokens_for(text),
                    effort,
                };
                let (http, key) = (http.clone(), key.clone());
                tauri::async_runtime::spawn(async move {
                    let mut raw = String::new();
                    let result = ai::stream(&http, provider, &key, &req, |chunk| raw.push_str(chunk)).await;
                    (text, target, result.map(|()| prompts::clean_output(&raw, true)))
                })
            })
            .collect();
        for handle in handles {
            let (text, target, result) = tauri::async_runtime::block_on(handle).expect("tâche");
            // Les textes français d'essai ont tous un accent, les anglais aucun.
            let source = if text.is_ascii() { "EN" } else { "FR" };
            match result {
                Ok(out) => {
                    // Le début du texte d'origine recopié, ou l'IA qui se reprend (« Wait, I must translate… »).
                    let start: String = text.chars().take(25).collect();
                    let copied = out.contains(&start) || out.contains("Wait");
                    let bad = target != "fr" && source == "FR" && (copied || looks_french(&out));
                    if bad {
                        failures += 1;
                    }
                    let flag = if bad { "ÉCHEC" } else { "ok" };
                    println!("[{flag}] {source} -> {target} : {}", out.replace('\n', " / "));
                }
                Err(code) => {
                    failures += 1;
                    println!("[ERREUR] {source} -> {target} : {code:?}");
                }
            }
        }
    }
    println!("{failures} échec(s) sur {} essais", cases.len());
}
