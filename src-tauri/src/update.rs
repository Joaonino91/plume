//! Recherche de mises à jour. Un peu après le démarrage, puis une fois par jour au plus, Plume demande
//! à GitHub le numéro de la dernière version publiée. Rien d'autre n'est envoyé : ni texte, ni clé,
//! ni réglage, ni le numéro de la version installée. La comparaison se fait ici, sur le PC.
//! Plume ne télécharge et n'installe rien tout seul : il signale la nouvelle version, et l'utilisateur
//! va chercher l'installateur sur la page de la release.
//! Le réglage « Me prévenir quand une nouvelle version de Plume sort » (activé par défaut) arrête tout.
//!
//! Sur Mac, une version n'est signalée que si sa release contient le .dmg, et « Télécharger »
//! télécharge ce .dmg.
//!
//! Sur Android, trois différences. Android ferme Plume dès qu'on ne s'en sert plus : la première
//! recherche part quelques secondes après l'ouverture, et Plume note la date et le résultat de la
//! dernière recherche dans `update.json` (dossier des réglages) pour ne chercher qu'une fois par jour.
//! Une version n'est signalée que si sa release contient l'APK, et « Télécharger » télécharge cet APK.

use std::{
    fs,
    path::PathBuf,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use reqwest::{header, Client, StatusCode};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_opener::OpenerExt;

use crate::{error::ErrorCode, state::AppState, tray, window::MAIN};

/// La seule adresse que Plume contacte en plus de l'IA choisie (adresse fixe).
const LATEST_RELEASE_API: &str = "https://api.github.com/repos/Joaonino91/plume/releases/latest";
/// Page ouverte par « Télécharger » : la dernière version publiée (adresse fixe).
const RELEASE_PAGE: &str = "https://github.com/Joaonino91/plume/releases/latest";
/// Android : nom de l'APK dans chaque release, et lien ouvert par « Télécharger » (adresse fixe).
/// Le navigateur du téléphone le télécharge, puis l'utilisateur l'installe par-dessus l'ancienne version.
const ANDROID_APK: &str = "Plume_android.apk";
const ANDROID_APK_URL: &str = "https://github.com/Joaonino91/plume/releases/latest/download/Plume_android.apk";
/// Mac : nom du .dmg dans chaque release, et lien ouvert par « Télécharger » (adresse fixe).
/// Le navigateur le télécharge, puis l'utilisateur remplace Plume dans Applications.
const MAC_DMG: &str = "Plume_mac.dmg";
const MAC_DMG_URL: &str = "https://github.com/Joaonino91/plume/releases/latest/download/Plume_mac.dmg";
/// Android : Plume retient sa dernière recherche, puisque l'app ne reste pas ouverte des jours.
const REMEMBER: bool = cfg!(target_os = "android");
/// Première recherche une minute après le démarrage : ça ne le ralentit pas, et à l'ouverture de
/// session le réseau a le temps d'arriver. Sur Android, quelques secondes après l'ouverture de
/// Plume, pendant qu'on s'en sert (Android l'endort peu après).
const FIRST_CHECK_DELAY: Duration =
    if cfg!(target_os = "android") { Duration::from_secs(5) } else { Duration::from_secs(60) };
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
    /// Les fichiers de la release (seul leur nom sert, sur Mac et Android).
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Debug, Deserialize)]
struct Asset {
    name: String,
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

/// Le fichier dont la release a besoin pour être signalée : l'APK sur Android, le .dmg sur Mac,
/// rien sur Windows.
fn needed_file() -> Option<&'static str> {
    if cfg!(target_os = "android") {
        Some(ANDROID_APK)
    } else if cfg!(target_os = "macos") {
        Some(MAC_DMG)
    } else {
        None
    }
}

/// Ce que dit la réponse de GitHub : la nouvelle version, ou rien si Plume est à jour.
/// `needed` : une release sans ce fichier n'est pas signalée (« Télécharger » ne le trouverait pas).
fn read_release(release: &Release, current: &str, needed: Option<&str>) -> Option<String> {
    if release.draft || release.prerelease {
        return None;
    }
    if needed.is_some_and(|name| !release.assets.iter().any(|asset| asset.name == name)) {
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
            Ok(read_release(&release, current, needed_file()))
        }
        _ => Err(ErrorCode::Unknown),
    }
}

/// Cherche une nouvelle version et prévient l'interface et la zone de notification si ça change.
/// Renvoie la nouvelle version, ou rien si Plume est à jour.
pub async fn check(app: &AppHandle) -> Result<Option<String>, ErrorCode> {
    let (http, current) = {
        let state = app.state::<AppState>();
        (state.http.clone(), app.package_info().version.to_string())
    };
    let found = fetch(&http, &current).await?;
    let state = app.state::<AppState>();
    state.mark_update_checked();
    if REMEMBER {
        remember(app, &Remembered { checked_at: now(), version: found.clone() });
    }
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
/// Sur Android, reprend d'abord la dernière recherche : le bandeau s'affiche tout de suite.
pub fn start(app: &AppHandle) {
    if REMEMBER {
        restore(app);
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(FIRST_CHECK_DELAY).await;
        loop {
            let due = app.try_state::<AppState>().is_some_and(|state| {
                state.settings().check_updates
                    && state.update_check_due(CHECK_EVERY)
                    && (!REMEMBER || recall(&app).is_none_or(|memory| is_due(memory.checked_at, now(), CHECK_EVERY)))
            });
            if due {
                // Un échec (pas de réseau) sera retenté au prochain réveil.
                let _ = check(&app).await;
            }
            tokio::time::sleep(WAKE_EVERY).await;
        }
    });
}

/// Ouvre dans le navigateur la page de la dernière version de Plume. Sur Android, télécharge son APK,
/// et sur Mac son .dmg.
pub fn open_page(app: &AppHandle) -> Result<(), ErrorCode> {
    let url = if cfg!(target_os = "android") {
        ANDROID_APK_URL
    } else if cfg!(target_os = "macos") {
        MAC_DMG_URL
    } else {
        RELEASE_PAGE
    };
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|_| ErrorCode::Unknown)
}

/// Android : ce que Plume retient de sa dernière recherche réussie (`update.json`).
#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Remembered {
    /// Date de la recherche, en secondes depuis 1970.
    checked_at: u64,
    /// La nouvelle version trouvée, ou rien si Plume était à jour.
    version: Option<String>,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_secs())
}

/// Une recherche est due si la dernière a plus de `every`, ou si l'horloge du téléphone a reculé.
fn is_due(checked_at: u64, now: u64, every: Duration) -> bool {
    checked_at > now || now - checked_at >= every.as_secs()
}

fn memory_path(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_config_dir().ok()?.join("update.json"))
}

/// Lit la dernière recherche. Un fichier absent ou abîmé : rien, et Plume cherchera.
fn recall(app: &AppHandle) -> Option<Remembered> {
    let text = fs::read_to_string(memory_path(app)?).ok()?;
    serde_json::from_str(&text).ok()
}

/// Note la recherche qui vient de réussir. Un échec d'écriture n'empêche rien : Plume cherchera encore.
fn remember(app: &AppHandle, memory: &Remembered) {
    let Some(path) = memory_path(app) else {
        return;
    };
    if let (Some(dir), Ok(json)) = (path.parent(), serde_json::to_vec(memory)) {
        let _ = fs::create_dir_all(dir);
        let _ = fs::write(path, json);
    }
}

/// Android, au démarrage : la nouvelle version trouvée lors de la dernière recherche, si elle est
/// toujours plus récente que la version installée, s'affiche sans attendre la prochaine recherche.
fn restore(app: &AppHandle) {
    let current = app.package_info().version.to_string();
    let found = recall(app).and_then(|memory| memory.version).and_then(|version| newer_version(&version, &current));
    if let Some(state) = app.try_state::<AppState>() {
        if state.set_update(found) {
            notify(app);
        }
    }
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
        assert_eq!(read_release(&release, "1.1.0", None), Some("9.0.0".into()));
        let draft = Release { tag_name: "v9.0.0".into(), draft: true, prerelease: false, assets: vec![] };
        assert_eq!(read_release(&draft, "1.1.0", None), None);
        let beta = Release { tag_name: "v9.0.0".into(), draft: false, prerelease: true, assets: vec![] };
        assert_eq!(read_release(&beta, "1.1.0", None), None);
    }

    #[test]
    fn android_seulement_une_release_avec_l_apk() {
        let json = r#"{ "tag_name": "v9.0.0", "assets": [{ "name": "Plume_x64-setup.exe", "size": 1 }] }"#;
        let windows_only: Release = serde_json::from_str(json).unwrap();
        assert_eq!(read_release(&windows_only, "1.2.0", None), Some("9.0.0".into()));
        assert_eq!(read_release(&windows_only, "1.2.0", Some(ANDROID_APK)), None);
        let json = r#"{ "tag_name": "v9.0.0", "assets": [{ "name": "Plume_x64-setup.exe" }, { "name": "Plume_android.apk" }] }"#;
        let both: Release = serde_json::from_str(json).unwrap();
        assert_eq!(read_release(&both, "1.2.0", Some(ANDROID_APK)), Some("9.0.0".into()));
        assert_eq!(read_release(&both, "9.0.0", Some(ANDROID_APK)), None);
    }

    #[test]
    fn mac_seulement_une_release_avec_le_dmg() {
        let json = r#"{ "tag_name": "v9.0.0", "assets": [{ "name": "Plume_x64-setup.exe" }, { "name": "Plume_android.apk" }] }"#;
        let without_mac: Release = serde_json::from_str(json).unwrap();
        assert_eq!(read_release(&without_mac, "1.2.0", Some(MAC_DMG)), None);
        let json = r#"{ "tag_name": "v9.0.0", "assets": [{ "name": "Plume_x64-setup.exe" }, { "name": "Plume_mac.dmg" }] }"#;
        let with_mac: Release = serde_json::from_str(json).unwrap();
        assert_eq!(read_release(&with_mac, "1.2.0", Some(MAC_DMG)), Some("9.0.0".into()));
        assert_eq!(read_release(&with_mac, "9.0.0", Some(MAC_DMG)), None);
    }

    #[test]
    fn fichier_exige_selon_le_systeme() {
        // Windows n'exige aucun fichier : rien ne change pour lui.
        let expected = if cfg!(target_os = "android") {
            Some(ANDROID_APK)
        } else if cfg!(target_os = "macos") {
            Some(MAC_DMG)
        } else {
            None
        };
        assert_eq!(needed_file(), expected);
    }

    #[test]
    fn android_une_recherche_par_jour_au_plus() {
        let day = CHECK_EVERY;
        assert!(!is_due(1_000_000, 1_000_000, day));
        assert!(!is_due(1_000_000, 1_000_000 + 86_399, day));
        assert!(is_due(1_000_000, 1_000_000 + 86_400, day));
        // L'horloge du téléphone a reculé : on cherche plutôt que d'attendre des jours.
        assert!(is_due(1_000_000, 999_000, day));
    }

    #[test]
    fn android_memoire_de_la_derniere_recherche() {
        let memory = Remembered { checked_at: 1_765_000_000, version: Some("1.3.0".into()) };
        let json = serde_json::to_string(&memory).unwrap();
        assert_eq!(json, r#"{"checked_at":1765000000,"version":"1.3.0"}"#);
        assert_eq!(serde_json::from_str::<Remembered>(&json).unwrap(), memory);
        let up_to_date: Remembered = serde_json::from_str(r#"{"checked_at":1,"version":null}"#).unwrap();
        assert_eq!(up_to_date.version, None);
        assert!(serde_json::from_str::<Remembered>("n'importe quoi").is_err());
    }

    #[test]
    fn adresses_fixes_vers_le_depot_de_plume() {
        assert!(LATEST_RELEASE_API.starts_with("https://api.github.com/repos/Joaonino91/plume/"));
        assert!(RELEASE_PAGE.starts_with("https://github.com/Joaonino91/plume/"));
        assert_eq!(ANDROID_APK_URL, format!("https://github.com/Joaonino91/plume/releases/latest/download/{ANDROID_APK}"));
        assert_eq!(MAC_DMG_URL, format!("https://github.com/Joaonino91/plume/releases/latest/download/{MAC_DMG}"));
    }
}
