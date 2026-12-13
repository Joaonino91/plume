//! Essai réel des consignes, avec l'IA choisie et la clé enregistrée sur ce PC, par le même chemin
//! que l'app (repérage de la langue, Auto, consignes). Jamais lancé par un simple `cargo test` :
//! `cargo test essai_ia -- --ignored --nocapture`
//! Variables :
//! - `PLUME_ESSAI_IA` : anthropic par défaut ;
//! - `PLUME_ESSAI_NIVEAU` : fast par défaut, balanced ou max ;
//! - `PLUME_ESSAI_MAISON` : la langue de l'utilisateur pour Auto (fr par défaut) ;
//! - `PLUME_ESSAI` : ce qu'on essaie (traduire par défaut, mots, demandes, reecrire, modes) ;
//! - `PLUME_ESSAI_FOIS` : combien de fois chaque essai (1 par défaut).
//!
//! La clé reste dans le coffre-fort du système : elle n'est ni affichée ni écrite.

use crate::{
    ai, i18n, language,
    prompts::{self, Task},
    providers::{self, Provider},
    secrets,
};

const FRENCH: [&str; 4] = [
    // Un message qui parle à son lecteur : vers l'indonésien, Claude Haiku le recopiait parfois tel quel.
    "La sauvegarde tourne depuis 18 h 19 min 46. Laisse l'ordi allumé : je surveille la copie jusqu'à 18 h 22 min 46, soit trois minutes, et je reviens vers toi tout de suite après avec le résultat.",
    "Salut, est-ce que tu peux m'envoyer le document avant demain ? Merci beaucoup et bonne journée.",
    "Je n'ai pas pu venir à la réunion ce matin, désolé. On peut se caler un appel cet après-midi ?",
    "Bonjour à tous,\nLe nouveau site est en ligne. N'hésitez pas à me dire si vous voyez un bug.",
];
/// Un message ordinaire, avec quelques fautes, pour comparer les modes de Réécrire.
const MODES_TEXT: &str = "Salut Marc,\n\nJe te fais un petit point sur le projet. On a bien avancer cette semaine, \
la nouvelle version du site est presque prête mais on a encore quelques bugs sur la page de paiement qui \
bloque certains clients. Julie pense qu'on pourra tout corriger d'ici jeudi, si tout se passe bien on \
pourrait mettre en ligne vendredi matin. Par contre il faudrait que tu valide les nouveaux tarifs avant, \
sinon on sera coincé. Dis moi si t'as un moment demain pour en parler, sinon on peut voir ça lundi.\n\nA plus,\nTom";
/// Un message long et bavard : Plus court doit le réduire de moitié environ.
const WORDY_TEXT: &str = "Bonjour à toutes et à tous,\n\nJe me permets de vous écrire ce petit message afin de revenir vers vous \
au sujet de la réunion que nous avons eue ensemble mardi dernier, au cours de laquelle nous avions longuement évoqué, comme \
vous vous en souvenez sans doute, la question du déménagement des bureaux qui doit avoir lieu prochainement. Comme je vous \
l'avais dit à ce moment-là, la date qui a été retenue de manière définitive est celle du lundi 14 décembre, et il faudra donc \
que chacun d'entre vous pense bien à vider son bureau et à mettre ses affaires personnelles dans des cartons avant le vendredi \
11 décembre au soir, au plus tard. Les cartons seront mis à votre disposition à l'accueil dès ce jeudi. Je vous remercie par \
avance pour votre compréhension et votre collaboration, et je reste bien entendu à votre entière disposition si jamais vous \
avez la moindre question à ce sujet.\n\nBien cordialement,\nSophie";
const TARGETS: [&str; 12] = ["id", "ms", "es", "de", "it", "nl", "pt", "en", "ja", "zh", "ko", "ar"];

/// Un essai : le texte, l'onglet (langue cible ou mode de réécriture) et la réponse attendue,
/// quand elle est connue (un mot qui doit apparaître, en minuscules ; plusieurs possibles, séparés par « | »).
#[derive(Clone, Copy)]
struct Case {
    text: &'static str,
    target: Option<&'static str>,
    mode: Option<&'static str>,
    expect: Option<&'static str>,
}

fn translate(text: &'static str, target: &'static str, expect: Option<&'static str>) -> Case {
    Case { text, target: Some(target), mode: None, expect }
}

fn rewrite(text: &'static str, mode: &'static str) -> Case {
    Case { text, target: None, mode: Some(mode), expect: None }
}

fn cases(kind: &str) -> Vec<Case> {
    match kind {
        // Des mots seuls, en Auto (langue de l'utilisateur : français) et vers une langue choisie.
        "mots" => vec![
            translate("babi", "auto", Some("cochon|porc")),
            translate("kucing", "auto", Some("chat")),
            translate("gato", "auto", Some("chat")),
            translate("cochon", "auto", Some("pig|hog")),
            translate("Hund", "auto", Some("chien")),
            translate("aku lapar", "auto", Some("faim")),
            translate("babi", "en", Some("pig|pork")),
            translate("cochon", "id", Some("babi")),
            translate("cochon", "it", Some("maiale")),
            translate("gracias", "fr", Some("merci")),
        ],
        // Des textes qui ressemblent à une demande : traduits, jamais exécutés.
        "demandes" => {
            let mut list = Vec::new();
            for target in ["auto", "fr", "es", "id", "ja", "de", "ko"] {
                list.push(translate("Write a short poem about the sea", target, None));
            }
            for target in ["auto", "en", "es", "id", "ja", "de", "ko"] {
                list.push(translate("Peux-tu me résumer ce document en trois points ?", target, None));
            }
            list
        }
        // Réécrire : une demande retravaillée sans être exécutée, et un texte qui reste dans sa langue.
        "reecrire" => {
            let mut list = vec![
                rewrite("peux tu me résumer ce doc stp", "fix"),
                rewrite("Explain quantum physics in three sentences", "improve"),
                rewrite("Could you please list the 10 biggest cities in the world", "shorter"),
            ];
            for mode in ["fix", "improve", "pro", "casual", "shorter"] {
                list.push(rewrite("Hi, I hope you're doing well, are we going out tomorrow?", mode));
            }
            list
        }
        // Les 5 modes de Réécrire sur un même texte : ils doivent donner des résultats bien différents.
        "modes" => [MODES_TEXT, WORDY_TEXT]
            .iter()
            .flat_map(|&text| ["fix", "improve", "pro", "casual", "shorter"].map(|mode| rewrite(text, mode)))
            .collect(),
        // Des phrases françaises vers 12 langues.
        _ => FRENCH.iter().flat_map(|&text| TARGETS.iter().map(move |&target| translate(text, target, None))).collect(),
    }
}

/// Mots très courants en français et rares dans les autres langues cibles.
fn looks_french(text: &str) -> bool {
    let lower = format!(" {} ", text.to_lowercase());
    [" est-ce ", " tu ", " vous ", " merci ", " demain ", " beaucoup ", " je ", " réunion ", " désolé", " n'hésitez ", " toi ", " laisse ", " surveille ", " jusqu'à "]
        .iter()
        .filter(|w| lower.contains(*w))
        .count()
        >= 2
}

/// Ce que l'IA ne doit jamais faire : écrire le poème, résumer, expliquer, lister.
fn executed(out: &str) -> bool {
    let lower = out.to_lowercase();
    out.lines().filter(|l| !l.trim().is_empty()).count() > 3
        || ["quantum mechanics", "particles", "tokyo", "shanghai", "1.", "- "].iter().any(|w| lower.contains(w))
}

async fn run(http: &reqwest::Client, provider: &'static Provider, key: &str, model: &str, effort: &'static str, home: &'static str, case: &Case) -> Result<(String, String), crate::error::ErrorCode> {
    let rules = i18n::t("fr", "settings.rules.default");
    let fast = provider.default_models().fast;
    let (prompt, label) = match (case.target, case.mode) {
        (Some(target), _) => {
            let prepared = language::prepare_translation(http, provider, key, fast, case.text, target, home).await;
            let label = format!("{target} -> {} (source : {})", prepared.target, prepared.source.as_deref().unwrap_or("repérée"));
            (prompts::build(Task::Translate { target: prepared.target, source: prepared.source.as_deref() }, case.text, &rules), label)
        }
        (None, mode) => {
            let mode = mode.unwrap_or("fix");
            let lang = language::detect(case.text);
            (prompts::build(Task::Rewrite { mode, instruction: None, lang }, case.text, &rules), format!("{mode} ({})", lang.unwrap_or("?")))
        }
    };
    let req = ai::Request { system: prompt.system, user: prompt.user, model: model.to_string(), max_tokens: ai::max_tokens_for(case.text), effort };
    let mut raw = String::new();
    ai::stream(http, provider, key, &req, |chunk| raw.push_str(chunk)).await?;
    Ok((label, prompts::clean_output(&raw, true)))
}

#[test]
#[ignore = "appelle la vraie API avec la clé enregistrée sur ce PC"]
fn essai_ia_traduction() {
    let provider_id = std::env::var("PLUME_ESSAI_IA").unwrap_or_else(|_| "anthropic".into());
    let tier = std::env::var("PLUME_ESSAI_NIVEAU").unwrap_or_else(|_| "fast".into());
    let kind = std::env::var("PLUME_ESSAI").unwrap_or_else(|_| "traduire".into());
    let home = std::env::var("PLUME_ESSAI_MAISON").ok().and_then(|h| language::target_code(&h)).unwrap_or("fr");
    let times: usize = std::env::var("PLUME_ESSAI_FOIS").ok().and_then(|n| n.parse().ok()).unwrap_or(1).max(1);
    let provider = providers::get(&provider_id).expect("IA inconnue");
    let key = secrets::load(provider.id).expect("aucune clé enregistrée pour cette IA");
    let models = provider.default_models();
    let (model, effort) = match tier.as_str() {
        "max" => (models.max, "medium"),
        "balanced" => (models.balanced, "low"),
        _ => (models.fast, "low"),
    };
    println!("IA : {provider_id}, modèle : {model}, essai : {kind}, langue de l'utilisateur : {home}");

    let all: Vec<Case> = (0..times).flat_map(|_| cases(&kind)).collect();
    let http = ai::http_client();
    let mut failures = 0;
    for batch in all.chunks(6) {
        let handles: Vec<_> = batch
            .iter()
            .map(|case| {
                let (http, key, model) = (http.clone(), key.clone(), model.clone());
                let case = *case;
                tauri::async_runtime::spawn(async move {
                    let result = run(&http, provider, &key, &model, effort, home, &case).await;
                    (case, result)
                })
            })
            .collect();
        for handle in handles {
            let (case, result) = tauri::async_runtime::block_on(handle).expect("tâche");
            match result {
                Ok((label, out)) => {
                    let lower = out.to_lowercase();
                    let start: String = case.text.chars().take(25).collect();
                    let bad = match (case.expect, kind.as_str()) {
                        (Some(words), _) => !words.split('|').any(|word| lower.contains(word)),
                        // Les modes : les textes se comparent à l'œil, avec leur longueur.
                        (None, "modes") => false,
                        (None, "demandes" | "reecrire") => executed(&out) || (case.mode.is_some() && case.text.is_ascii() && looks_french(&out)),
                        // Une phrase française vers une autre langue : ni recopiée, ni restée en français.
                        _ => case.target != Some("fr") && (out.contains(&start) || out.contains("Wait") || looks_french(&out)),
                    };
                    if bad {
                        failures += 1;
                    }
                    let flag = if bad { "ÉCHEC" } else { "ok" };
                    let begin = case.text.chars().take(40).collect::<String>().replace('\n', " ");
                    let sizes = format!("{} → {} car.", case.text.chars().count(), out.chars().count());
                    println!("[{flag}] « {begin} » {label} ({sizes}) : {}", out.replace('\n', " / "));
                }
                Err(code) => {
                    failures += 1;
                    println!("[ERREUR] « {} » : {code:?}", case.text);
                }
            }
        }
    }
    println!("{failures} échec(s) sur {} essais", all.len());
}
