use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};
// Sur Mac, la popup se place en points (LogicalPosition), voir `place_near_cursor`.
#[cfg(all(desktop, not(target_os = "macos")))]
use tauri::{PhysicalPosition, PhysicalSize};

use crate::state::AppState;

/// Étiquette de l'unique fenêtre de Plume (voir tauri.conf.json).
pub const MAIN: &str = "main";

/// Décalage entre le curseur et la popup, et marge minimale avec le bord de l'écran.
#[cfg_attr(not(desktop), allow(dead_code))]
const CURSOR_OFFSET: f64 = 14.0;
#[cfg_attr(not(desktop), allow(dead_code))]
const SCREEN_MARGIN: f64 = 8.0;

/// Les vues de l'interface : premier lancement, popup et réglages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum View {
    Onboarding,
    Popup,
    Settings,
}

/// Texte capturé par Ctrl + C + C, envoyé à l'interface. `None` : rien n'a été copié, ou le texte
/// est privé (`private` : marqué « à ne pas garder » par l'app d'origine, Plume ne l'a pas lu).
#[cfg(desktop)]
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Capture {
    text: Option<String>,
    private: bool,
}

/// Affiche la fenêtre sur la vue demandée (clic sur l'icône, menu de la zone de notification…).
/// Sans clé valide, c'est toujours l'écran de premier lancement.
pub fn show(app: &AppHandle, requested: View) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let view = if state.key_status().saved { requested } else { View::Onboarding };
    state.set_view(view);
    let _ = app.emit_to(MAIN, "plume://view", view);

    if let Some(window) = app.get_webview_window(MAIN) {
        state.mark_shown();
        #[cfg(desktop)]
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Ouvre la popup à côté de la souris avec le texte capturé, et lui donne le focus.
#[cfg(desktop)]
pub fn show_capture(app: &AppHandle, text: Option<String>, private: bool) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    if !state.key_status().saved {
        show(app, View::Onboarding);
        return;
    }
    let Some(window) = app.get_webview_window(MAIN) else {
        return;
    };
    state.set_view(View::Popup);
    place_near_cursor(app, &window);
    let _ = app.emit_to(MAIN, "plume://capture", Capture { text, private });
    state.mark_shown();
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();

    // Windows refuse parfois le premier plan à une app qui tourne en fond : on insiste.
    #[cfg(windows)]
    if let Ok(hwnd) = window.hwnd() {
        std::thread::sleep(std::time::Duration::from_millis(40));
        crate::hotkey::windows::bring_to_front(hwnd.0 as isize);
    }
}

/// Cache la fenêtre et annule la demande à l'IA en cours. Plume reste dans la zone de notification.
pub fn hide(app: &AppHandle) {
    if let Some(state) = app.try_state::<AppState>() {
        state.cancel_job();
    }
    if let Some(window) = app.get_webview_window(MAIN) {
        // Android : pas de fenêtre à cacher, on quitte l'écran de Plume (retour à l'app d'origine).
        #[cfg(target_os = "android")]
        crate::android::leave(&window);
        #[cfg(desktop)]
        let _ = window.hide();
    }
}

/// Crée l'unique fenêtre de Plume, cachée, pour qu'elle s'ouvre instantanément.
/// `rounded` : fenêtre transparente, coins de 16 px et ombre dessinés par l'interface.
/// Sinon : coins et ombre de Windows 11.
///
/// Une fenêtre normale, présente dans la barre des tâches
/// quand elle est ouverte et pas « toujours au premier plan ». Un clic ailleurs la fait passer
/// derrière ; la barre des tâches la ramène. La croix et Échap la cachent dans la zone de notification.
#[cfg(desktop)]
pub fn create(app: &AppHandle, rounded: bool) -> tauri::Result<WebviewWindow> {
    // La fenêtre arrondie a une marge transparente de 12 px autour du contenu, pour l'ombre.
    let pad = if rounded { 24.0 } else { 0.0 };
    tauri::WebviewWindowBuilder::new(app, MAIN, tauri::WebviewUrl::App("index.html".into()))
        .title("Plume")
        .inner_size(520.0 + pad, 580.0 + pad)
        .min_inner_size(420.0 + pad, 460.0 + pad)
        .resizable(true)
        .maximizable(false)
        // Un clic sur son bouton dans la barre des tâches la réduit, un autre la ramène.
        .minimizable(true)
        .decorations(false)
        .shadow(!rounded)
        .transparent(rounded)
        .always_on_top(false)
        .skip_taskbar(false)
        .visible(false)
        .center()
        // La fenêtre ne quitte jamais l'interface de Plume, même après une erreur future.
        .on_navigation(is_app_url)
        .build()
}

/// L'adresse de l'interface de Plume : `tauri://localhost` sur Mac, `http://tauri.localhost` sur
/// Windows, et le serveur de Vite pendant le développement. Toute autre adresse est refusée.
#[cfg_attr(not(desktop), allow(dead_code))]
fn is_app_url(url: &tauri::Url) -> bool {
    let dev_server = cfg!(dev) && (url.scheme(), url.host_str(), url.port()) == ("http", Some("localhost"), Some(1420));
    dev_server
        || matches!(
            (url.scheme(), url.host_str(), url.port()),
            ("tauri", Some("localhost"), None) | ("http" | "https", Some("tauri.localhost"), None)
        )
}

/// Android : la fenêtre occupe le premier écran de Plume ouvert (voir android.rs pour les suivants).
#[cfg(target_os = "android")]
pub fn create(app: &AppHandle, _rounded: bool) -> tauri::Result<WebviewWindow> {
    crate::android::create_window(app, None)
}

/// Place la fenêtre près du curseur, sur l'écran du curseur, en tenant compte de sa mise à l'échelle.
#[cfg(all(desktop, not(target_os = "macos")))]
fn place_near_cursor(app: &AppHandle, window: &WebviewWindow) {
    let Ok(cursor) = app.cursor_position() else {
        return;
    };
    let monitor = app
        .monitor_from_point(cursor.x, cursor.y)
        .ok()
        .flatten()
        .or_else(|| window.current_monitor().ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten());
    let Some(monitor) = monitor else {
        return;
    };
    let Ok(size) = window.outer_size() else {
        return;
    };
    let scale = monitor.scale_factor();
    let current_scale = window.scale_factor().unwrap_or(scale);
    // Taille qu'aura la fenêtre sur l'écran du curseur (Windows la recalcule si la mise à l'échelle change).
    let wanted = (
        f64::from(size.width) / current_scale * scale,
        f64::from(size.height) / current_scale * scale,
    );
    let work = monitor.work_area();
    let area = Area {
        x: f64::from(work.position.x),
        y: f64::from(work.position.y),
        width: f64::from(work.size.width),
        height: f64::from(work.size.height),
    };
    let placed = place_near(cursor.x, cursor.y, wanted, area, scale);
    let _ = window.set_position(PhysicalPosition::new(placed.x.round() as i32, placed.y.round() as i32));
    if placed.width < wanted.0 || placed.height < wanted.1 {
        // Écran trop petit : on réduit la fenêtre pour qu'elle reste entièrement visible.
        let _ = window.set_size(PhysicalSize::new(placed.width.round() as u32, placed.height.round() as u32));
    }
}

/// Sur Mac, tout se calcule en points (pixels logiques), comme macOS : Tauri donne la position
/// de la souris multipliée par l'échelle de l'écran principal, et celle de chaque écran multipliée
/// par sa propre échelle. Avec deux écrans d'échelles différentes, mélanger ces chiffres placerait
/// la popup au mauvais endroit : on repasse donc chacun en points avec sa propre échelle.
#[cfg(target_os = "macos")]
fn place_near_cursor(app: &AppHandle, window: &WebviewWindow) {
    use tauri::{LogicalPosition, LogicalSize, Monitor};

    let Ok(cursor) = app.cursor_position() else {
        return;
    };
    let primary_scale = app.primary_monitor().ok().flatten().map_or(1.0, |m| m.scale_factor());
    let (x, y) = (cursor.x / primary_scale, cursor.y / primary_scale);
    let in_points = |monitor: &Monitor| {
        let scale = monitor.scale_factor();
        let (position, size) = (monitor.position(), monitor.size());
        let work = monitor.work_area();
        let screen = Area {
            x: f64::from(position.x) / scale,
            y: f64::from(position.y) / scale,
            width: f64::from(size.width) / scale,
            height: f64::from(size.height) / scale,
        };
        let work = Area {
            x: f64::from(work.position.x) / scale,
            y: f64::from(work.position.y) / scale,
            width: f64::from(work.size.width) / scale,
            height: f64::from(work.size.height) / scale,
        };
        (screen, work)
    };
    let screens: Vec<(Area, Area)> = app.available_monitors().unwrap_or_default().iter().map(in_points).collect();
    let Some(&(_, work)) = screens
        .iter()
        .find(|(screen, _)| x >= screen.x && x < screen.x + screen.width && y >= screen.y && y < screen.y + screen.height)
        .or_else(|| screens.first())
    else {
        return;
    };
    let Ok(size) = window.outer_size() else {
        return;
    };
    let scale = window.scale_factor().unwrap_or(primary_scale);
    let wanted = (f64::from(size.width) / scale, f64::from(size.height) / scale);
    let placed = place_near(x, y, wanted, work, 1.0);
    let _ = window.set_position(LogicalPosition::new(placed.x, placed.y));
    if placed.width < wanted.0 || placed.height < wanted.1 {
        // Écran trop petit : on réduit la fenêtre pour qu'elle reste entièrement visible.
        let _ = window.set_size(LogicalSize::new(placed.width, placed.height));
    }
}

/// Un rectangle à l'écran, en pixels physiques (en points sur Mac).
#[cfg_attr(not(desktop), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Calcule la place de la popup : à 14 px en bas à droite du curseur, de l'autre côté du curseur
/// si elle déborde, et toujours entièrement dans la zone de travail de l'écran (barre des tâches exclue).
#[cfg_attr(not(desktop), allow(dead_code))]
pub fn place_near(cursor_x: f64, cursor_y: f64, size: (f64, f64), work: Area, scale: f64) -> Area {
    let offset = CURSOR_OFFSET * scale;
    let margin = SCREEN_MARGIN * scale;
    let width = size.0.min(work.width - 2.0 * margin).max(1.0);
    let height = size.1.min(work.height - 2.0 * margin).max(1.0);
    let left = work.x + margin;
    let top = work.y + margin;
    let right = work.x + work.width - margin;
    let bottom = work.y + work.height - margin;

    let mut x = cursor_x + offset;
    if x + width > right {
        x = cursor_x - offset - width;
    }
    let mut y = cursor_y + offset;
    if y + height > bottom {
        y = cursor_y - offset - height;
    }
    Area {
        x: x.min(right - width).max(left),
        y: y.min(bottom - height).max(top),
        width,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Area = Area { x: 0.0, y: 0.0, width: 1920.0, height: 1040.0 };
    const POPUP: (f64, f64) = (520.0, 580.0);

    fn inside(placed: Area, work: Area) -> bool {
        placed.x >= work.x
            && placed.y >= work.y
            && placed.x + placed.width <= work.x + work.width
            && placed.y + placed.height <= work.y + work.height
    }

    #[test]
    fn en_bas_a_droite_du_curseur() {
        let p = place_near(400.0, 300.0, POPUP, SCREEN, 1.0);
        assert_eq!((p.x, p.y), (414.0, 314.0));
    }

    #[test]
    fn de_l_autre_cote_pres_du_bord_droit_et_du_bas() {
        let p = place_near(1800.0, 1000.0, POPUP, SCREEN, 1.0);
        assert_eq!((p.x, p.y), (1800.0 - 14.0 - 520.0, 1000.0 - 14.0 - 580.0));
        assert!(inside(p, SCREEN));
    }

    #[test]
    fn toujours_dans_l_ecran() {
        for (x, y) in [(0.0, 0.0), (1919.0, 0.0), (0.0, 1039.0), (1919.0, 1039.0), (960.0, 520.0), (10.0, 600.0)] {
            assert!(inside(place_near(x, y, POPUP, SCREEN, 1.0), SCREEN), "débordement au curseur {x},{y}");
        }
    }

    #[test]
    fn deuxieme_ecran_a_gauche_avec_coordonnees_negatives() {
        let left_screen = Area { x: -2560.0, y: -200.0, width: 2560.0, height: 1400.0 };
        let p = place_near(-100.0, 0.0, POPUP, left_screen, 1.0);
        assert!(inside(p, left_screen));
        assert!(p.x + p.width <= -100.0 - 14.0, "doit passer à gauche du curseur");
    }

    #[test]
    fn mise_a_l_echelle_a_150_pourcent() {
        let size = (520.0 * 1.5, 580.0 * 1.5);
        let p = place_near(100.0, 100.0, size, SCREEN, 1.5);
        assert_eq!((p.x, p.y), (100.0 + 21.0, 100.0 + 21.0));
        assert!(inside(place_near(1900.0, 1000.0, size, SCREEN, 1.5), SCREEN));
    }

    #[test]
    fn la_fenetre_reste_sur_l_interface_de_plume() {
        let url = |s: &str| tauri::Url::parse(s).unwrap();
        assert!(is_app_url(&url("http://tauri.localhost/index.html")));
        assert!(is_app_url(&url("https://tauri.localhost/")));
        assert!(is_app_url(&url("tauri://localhost/index.html")));
        for other in [
            "https://example.com/",
            "http://tauri.localhost.example.com/",
            "http://tauri.localhost:8080/",
            "https://evil.tauri.localhost/",
            "file:///C:/Windows/",
            "javascript:alert(1)",
            "data:text/html,<p>",
            "about:blank",
        ] {
            assert!(!is_app_url(&url(other)), "{other}");
        }
    }

    #[test]
    fn ecran_trop_petit_la_popup_retrecit() {
        let small = Area { x: 0.0, y: 0.0, width: 683.0, height: 350.0 };
        let p = place_near(300.0, 200.0, (1040.0, 1160.0), small, 2.0);
        assert!(inside(p, small));
        assert!(p.height < 1160.0);
    }
}
