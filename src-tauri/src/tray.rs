//! Icône de Plume dans la zone de notification.
//! Clic gauche : ouvrir Plume. Clic droit : Ouvrir, Mettre la détection en pause, Réglages, Quitter,
//! et « Télécharger Plume x.y.z » en haut quand une nouvelle version est publiée.

use tauri::{
    image::Image,
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager,
};

use crate::{
    i18n,
    state::AppState,
    window::{self, View, MAIN},
};

const TRAY_ID: &str = "plume";

/// Icônes dessinées pour la zone de notification (`outils/icones/notification.cjs`) : la plume est plus
/// grosse dans l'hexagone, et la fente disparaît à 16 px, où elle ne faisait qu'une tache.
const TRAY_ICONS: [(u32, &[u8]); 7] = [
    (16, include_bytes!("../icons/tray/plume-16.png")),
    (20, include_bytes!("../icons/tray/plume-20.png")),
    (24, include_bytes!("../icons/tray/plume-24.png")),
    (28, include_bytes!("../icons/tray/plume-28.png")),
    (32, include_bytes!("../icons/tray/plume-32.png")),
    (40, include_bytes!("../icons/tray/plume-40.png")),
    (48, include_bytes!("../icons/tray/plume-48.png")),
];

/// Taille de l'icône pour une mise à l'échelle donnée : 16 px à 100 %, 20 px à 125 %, 24 px à 150 %…
/// Plume prend l'image de cette taille (ou la suivante) au lieu de laisser Windows réduire une grande image.
fn tray_size(scale: f64) -> u32 {
    let wanted = (16.0 * scale).round() as u32;
    TRAY_ICONS
        .iter()
        .map(|(size, _)| *size)
        .find(|size| *size >= wanted)
        .unwrap_or(TRAY_ICONS[TRAY_ICONS.len() - 1].0)
}

/// La barre des tâches principale est sur l'écran principal : c'est sa mise à l'échelle qui compte.
fn tray_icon(app: &AppHandle) -> Option<Image<'static>> {
    let scale = app
        .primary_monitor()
        .ok()
        .flatten()
        .map(|monitor| monitor.scale_factor())
        .unwrap_or(1.0);
    let size = tray_size(scale);
    let (_, bytes) = TRAY_ICONS.iter().find(|(s, _)| *s == size)?;
    Image::from_bytes(bytes).ok()
}

fn lang(app: &AppHandle) -> String {
    app.try_state::<AppState>()
        .map(|state| state.ui_lang())
        .unwrap_or_else(|| i18n::FALLBACK.to_string())
}

fn is_paused(app: &AppHandle) -> bool {
    app.try_state::<AppState>().is_some_and(|state| state.is_paused())
}

fn tooltip(app: &AppHandle) -> String {
    let key = if is_paused(app) { "tray.tooltipPaused" } else { "tray.tooltipActive" };
    i18n::t(&lang(app), key)
}

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let lang = lang(app);
    let open = MenuItem::with_id(app, "open", i18n::t(&lang, "tray.open"), true, None::<&str>)?;
    let pause = CheckMenuItem::with_id(app, "pause", i18n::t(&lang, "tray.pause"), true, is_paused(app), None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", i18n::t(&lang, "tray.settings"), true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", i18n::t(&lang, "tray.quit"), true, None::<&str>)?;
    // Nouvelle version sur GitHub : « Télécharger Plume 1.2.0 », en haut du menu.
    let update = app.try_state::<AppState>().and_then(|state| state.update());
    if let Some(version) = update {
        let label = i18n::t(&lang, "tray.update").replace("{version}", &version);
        let download = MenuItem::with_id(app, "update", label, true, None::<&str>)?;
        let update_separator = PredefinedMenuItem::separator(app)?;
        return Menu::with_items(app, &[&download, &update_separator, &open, &pause, &settings, &separator, &quit]);
    }
    Menu::with_items(app, &[&open, &pause, &settings, &separator, &quit])
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let menu = build_menu(app)?;
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(tooltip(app))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => window::show(app, View::Popup),
            "pause" => toggle_pause(app),
            "settings" => window::show(app, View::Settings),
            "update" => {
                let _ = crate::update::open_page(app);
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                window::show(tray.app_handle(), View::Popup);
            }
        });
    if let Some(icon) = tray_icon(app) {
        builder = builder.icon(icon);
    }
    builder.build(app)?;
    Ok(())
}

/// Met à jour le menu et l'infobulle (langue de l'interface, détection en pause).
pub fn refresh(app: &AppHandle) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        if let Ok(menu) = build_menu(app) {
            let _ = tray.set_menu(Some(menu));
        }
        let _ = tray.set_tooltip(Some(tooltip(app)));
    }
}

fn toggle_pause(app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    if !state.key_status().saved {
        // Sans clé, rien d'autre que l'écran de premier lancement.
        window::show(app, View::Onboarding);
        refresh(app);
        return;
    }
    let paused = !state.is_paused();
    state.set_paused(paused);
    let _ = app.emit_to(MAIN, "plume://paused", paused);
    refresh(app);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_taille_de_l_icone_suit_la_mise_a_l_echelle() {
        assert_eq!(tray_size(1.0), 16);
        assert_eq!(tray_size(1.25), 20);
        assert_eq!(tray_size(1.5), 24);
        assert_eq!(tray_size(1.75), 28);
        assert_eq!(tray_size(2.0), 32);
        assert_eq!(tray_size(2.25), 40);
        assert_eq!(tray_size(3.0), 48);
        assert_eq!(tray_size(4.0), 48);
    }

    #[test]
    fn chaque_icone_est_un_png_de_la_bonne_taille() {
        for (size, bytes) in TRAY_ICONS {
            let image = Image::from_bytes(bytes).expect("PNG lisible");
            assert_eq!((image.width(), image.height()), (size, size));
        }
    }
}
