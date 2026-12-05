//! Recherche de mises à jour. Un peu après le démarrage, puis une fois par jour au plus, Plume demande
//! à GitHub le numéro de la dernière version publiée. Rien d'autre n'est envoyé : ni texte, ni clé,
//! ni réglage, ni le numéro de la version installée. La comparaison se fait ici, sur le PC.
//! Plume ne télécharge et n'installe rien tout seul : il signale la nouvelle version, et l'utilisateur
//! va chercher l'installateur sur la page de la release.
//! Le réglage « Me prévenir quand une nouvelle version de Plume sort » (activé par défaut) arrête tout.
//! Sur Mac et sur Android, rien pour l'instant : sans version Mac ni APK publiés, Plume signalerait l'installateur Windows.

use std::time::Duration;

use reqwest::{header, Client, StatusCode};
use serde::Deserialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_opener::OpenerExt;

use crate::{error::ErrorCode, state::AppState, tray, window::MAIN};

/// La seule adresse que Plume contacte en plus de l'IA choisie (adresse fixe).
const LATEST_RELEASE_API: &str = "https://api.github.com/repos/Joaonino91/plume/releases/latest";
/// Page ouverte par « Télécharger » : la dernière version publiée (adresse fixe).
const RELEASE_PAGE: &str = "https://github.com/Joaonino91/plume/releases/latest";
/// Première recherche une minute après le démarrage : ça ne le ralentit pas, et à l'ouverture de
/// session le réseau a le temps d'arriver.
const FIRST_CHECK_DELAY: Duration = Duration::from_secs(60);
/// Une recherche réussie par jour au plus.
const CHECK_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
/// La boucle se réveille toutes les heures pour voir si une recherche est due (après une mise en veille
/// du PC, ou après un échec faute de réseau).
const WAKE_EVERY: Duration = Duration::from_secs(60 * 60);

/// Ce que Plume lit dans la réponse de GitHub (le reste est ignoré).
#[derive(Debug, Deserialize)]
struct Release {
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
}

/// « v1.2.3 » ou « 1.2.3 » donne (1, 2, 3). Une préversion (« 1.2.3-beta ») ou un numéro bizarre : rien.
fn parse_version(tag: &str) -> Option<(u64, u64, u64)> {
    let mut parts = tag.trim().trim_start_matches(['v', 'V']).split('.');
    let mut number = || parts.next()?.parse::<u64>().ok();
    let version = (number()?, number()?, number()?);
    parts.next().is_none().then_some(version)
}

/// La version publiée, si elle est plus récente que la version installée (« 1.2.0 »).
fn newer_version(latest_tag: &str, current: &str) -> Option<String> {
    let latest = parse_version(latest_tag)?;
    let current = parse_version(current)?;
    (latest > current).then(|| format!("{}.{}.{}", latest.0, latest.1, latest.2))
}

/// Ce que dit la réponse de GitHub : la nouvelle version, ou rien si Plume est à jour.
fn read_release(release: &Release, current: &str) -> Option<String> {
    if release.draft || release.prerelease {
        return None;
    }
    newer_version(&release.tag_name, current)
}

/// Demande à GitHub le numéro de la dernière version publiée.
async fn fetch(http: &Client, current: &str) -> Result<Option<String>, ErrorCode> {
    let response = http
        .get(LATEST_RELEASE_API)
        // GitHub exige cet en-tête. Le client de Plume y met d'habitude son numéro de version : ici, non.
        .header(header::USER_AGENT, "Plume")
        .header(header::ACCEPT, "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .map_err(|_| ErrorCode::Offline)?;
    match response.status() {
        // Aucune version publiée pour l'instant.
        StatusCode::NOT_FOUND => Ok(None),
        status if status.is_success() => {
            let release: Release = response.json().await.map_err(|_| ErrorCode::Unknown)?;
            Ok(read_release(&release, current))
        }
        _ => Err(ErrorCode::Unknown),
    }
}

/// Cherche une nouvelle version et prévient l'interface et la zone de notification si ça change.
/// Renvoie la nouvelle version, ou rien si Plume est à jour.
pub async fn check(app: &AppHandle) -> Result<Option<String>, ErrorCode> {
    if cfg!(any(target_os = "macos", target_os = "android")) {
        return Ok(None);
    }
    let (http, current) = {
        let state = app.state::<AppState>();
        (state.http.clone(), app.package_info().version.to_string())
    };
    let found = fetch(&http, &current).await?;
    let state = app.state::<AppState>();
    state.mark_update_checked();
    if state.set_update(found.clone()) {
        notify(app);
    }
    Ok(found)
}

/// Dit à l'interface et au menu de la zone de notification ce qu'il faut afficher.
pub fn notify(app: &AppHandle) {
    let update = app.try_state::<AppState>().and_then(|state| state.update());
    let _ = app.emit_to(MAIN, "plume://update", update);
    tray::refresh(app);
}

/// Recherche une fois dans quelques secondes, sans attendre (réglage tout juste activé).
pub fn check_soon(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let _ = check(&app).await;
    });
}

/// Lance la recherche en arrière-plan : une minute après le démarrage, puis une fois par jour au plus.
pub fn start(app: &AppHandle) {
    if cfg!(any(target_os = "macos", target_os = "android")) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST_CHECK_DELAY).await;
        loop {
            let due = app
                .try_state::<AppState>()
                .is_some_and(|state| state.settings().check_updates && state.update_check_due(CHECK_EVERY));
            if due {
                // Un échec (pas de réseau) sera retenté au prochain réveil.
                let _ = check(&app).await;
            }
            tokio::time::sleep(WAKE_EVERY).await;
        }
    });
}

/// Ouvre dans le navigateur la page de la dernière version de Plume.
pub fn open_page(app: &AppHandle) -> Result<(), ErrorCode> {
    app.opener()
        .open_url(RELEASE_PAGE, None::<&str>)
        .map_err(|_| ErrorCode::Unknown)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lecture_des_numeros_de_version() {
        assert_eq!(parse_version("v1.2.3"), Some((1, 2, 3)));
        assert_eq!(parse_version("1.10.0"), Some((1, 10, 0)));
        assert_eq!(parse_version(" V2.0.0 "), Some((2, 0, 0)));
        assert_eq!(parse_version("v1.2.3-beta"), None);
        assert_eq!(parse_version("v1.2"), None);
        assert_eq!(parse_version("v1.2.3.4"), None);
        assert_eq!(parse_version("plume"), None);
        assert_eq!(parse_version(""), None);
    }

    #[test]
    fn seule_une_version_plus_recente_est_signalee() {
        assert_eq!(newer_version("v1.2.0", "1.1.0"), Some("1.2.0".into()));
        assert_eq!(newer_version("v1.1.1", "1.1.0"), Some("1.1.1".into()));
        assert_eq!(newer_version("v2.0.0", "1.9.9"), Some("2.0.0".into()));
        // 1.10 est plus récente que 1.9 : on compare des nombres, pas du texte.
        assert_eq!(newer_version("v1.10.0", "1.9.0"), Some("1.10.0".into()));
        assert_eq!(newer_version("v1.1.0", "1.1.0"), None);
        assert_eq!(newer_version("v1.0.2", "1.1.0"), None);
        assert_eq!(newer_version("n'importe quoi", "1.1.0"), None);
    }

    #[test]
    fn brouillons_et_preversions_ignores() {
        let json = r#"{ "tag_name": "v9.0.0", "draft": false, "prerelease": false, "body": "…", "assets": [] }"#;
        let release: Release = serde_json::from_str(json).unwrap();
        assert_eq!(read_release(&release, "1.1.0"), Some("9.0.0".into()));
        let draft = Release { tag_name: "v9.0.0".into(), draft: true, prerelease: false };
        assert_eq!(read_release(&draft, "1.1.0"), None);
        let beta = Release { tag_name: "v9.0.0".into(), draft: false, prerelease: true };
        assert_eq!(read_release(&beta, "1.1.0"), None);
    }

    #[test]
    fn adresses_fixes_vers_le_depot_de_plume() {
        assert!(LATEST_RELEASE_API.starts_with("https://api.github.com/repos/Joaonino91/plume/"));
        assert!(RELEASE_PAGE.starts_with("https://github.com/Joaonino91/plume/"));
    }
}
