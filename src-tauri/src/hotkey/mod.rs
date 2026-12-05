//! Détection du double Ctrl + C, par un hook clavier.
//!
//! Ce fichier ne dépend pas du système : la logique se teste sans Windows.
//! La partie propre à Windows (hook clavier, presse-papiers, premier plan) est dans `windows.rs`,
//! celle propre au Mac dans `macos.rs` (⌘ y joue le rôle de Ctrl : ⌘ + C + C).
//! Le hook ne regarde que les touches Ctrl et C. Toutes les autres passent sans être lues.

use std::{
    sync::atomic::{AtomicBool, AtomicU32, Ordering},
    time::{Duration, Instant},
};

#[cfg(windows)]
pub mod windows;
#[cfg(target_os = "macos")]
pub mod macos;

/// Marque posée par Plume sur les touches qu'il simule lui-même (Ctrl + C du raccourci de secours,
/// Ctrl + V de Remplacer), pour que le hook les ignore. Les autres touches simulées (clavier visuel
/// de Windows, par exemple) restent prises en compte.
pub const PLUME_INPUT_MARKER: usize = 0x504C_554D; // « PLUM »

static PAUSED: AtomicBool = AtomicBool::new(false);
static DELAY_MS: AtomicU32 = AtomicU32::new(500);

/// Met la détection en pause (menu de la zone de notification).
pub fn set_paused(paused: bool) {
    PAUSED.store(paused, Ordering::Relaxed);
}

pub fn is_paused() -> bool {
    PAUSED.load(Ordering::Relaxed)
}

/// Délai maximum entre les deux C (réglage de 300 à 800 ms).
pub fn set_delay_ms(ms: u32) {
    DELAY_MS.store(ms, Ordering::Relaxed);
}

pub fn delay() -> Duration {
    Duration::from_millis(u64::from(DELAY_MS.load(Ordering::Relaxed)))
}

/// Les deux seules touches que Plume regarde.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    C,
    Ctrl,
}

/// Ce que le détecteur conclut d'un événement clavier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Nothing,
    /// Premier appui sur C avec Ctrl : on attend le second.
    FirstPress,
    /// Second appui dans le délai : c'est un Ctrl + C + C.
    DoubleCopy,
}

/// Un appui ou un relâchement de Ctrl ou de C.
#[derive(Debug, Clone, Copy)]
pub struct KeyEvent {
    pub key: Key,
    /// `true` : la touche est enfoncée (ou répétée si on la garde). `false` : elle est relâchée.
    pub down: bool,
    pub at: Instant,
    /// Ctrl est enfoncé.
    pub ctrl_held: bool,
    /// Shift, Alt ou Win est enfoncé.
    pub other_modifiers: bool,
    /// Touche simulée par Plume lui-même.
    pub from_plume: bool,
}

/// Reconnaît Ctrl + C + C : deux appuis distincts sur C en gardant Ctrl, dans le délai.
/// Le C doit être relâché entre les deux : une touche maintenue (appuis en rafale) ne compte qu'une fois.
#[derive(Debug, Default)]
pub struct Detector {
    c_down: bool,
    last_press: Option<Instant>,
}

impl Detector {
    pub const fn new() -> Self {
        Self { c_down: false, last_press: None }
    }

    pub fn on_key(&mut self, event: KeyEvent, delay: Duration) -> Outcome {
        if event.from_plume {
            return Outcome::Nothing;
        }
        match (event.key, event.down) {
            (Key::C, true) => {
                if self.c_down {
                    // Touche maintenue : Windows renvoie des appuis en rafale, jamais comptés.
                    return Outcome::Nothing;
                }
                self.c_down = true;
                if !event.ctrl_held || event.other_modifiers {
                    self.last_press = None;
                    return Outcome::Nothing;
                }
                match self.last_press {
                    Some(previous) if event.at.saturating_duration_since(previous) <= delay => {
                        // On repart de zéro : un triple C ne compte pas deux fois.
                        self.last_press = None;
                        Outcome::DoubleCopy
                    }
                    _ => {
                        self.last_press = Some(event.at);
                        Outcome::FirstPress
                    }
                }
            }
            (Key::C, false) => {
                self.c_down = false;
                Outcome::Nothing
            }
            (Key::Ctrl, false) => {
                // Ctrl relâché entre les deux C : ce n'est plus un Ctrl + C + C.
                self.last_press = None;
                Outcome::Nothing
            }
            (Key::Ctrl, true) => Outcome::Nothing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DELAY: Duration = Duration::from_millis(500);

    /// Petit scénario : chaque étape est (millisecondes depuis le début, touche, enfoncée).
    struct Scenario {
        detector: Detector,
        start: Instant,
        ctrl: bool,
        others: bool,
        from_plume: bool,
    }

    impl Scenario {
        fn new() -> Self {
            Self { detector: Detector::new(), start: Instant::now(), ctrl: false, others: false, from_plume: false }
        }

        fn key(&mut self, ms: u64, key: Key, down: bool) -> Outcome {
            if key == Key::Ctrl {
                self.ctrl = down;
            }
            let event = KeyEvent {
                key,
                down,
                at: self.start + Duration::from_millis(ms),
                ctrl_held: self.ctrl,
                other_modifiers: self.others,
                from_plume: self.from_plume,
            };
            self.detector.on_key(event, DELAY)
        }

        /// Appui puis relâchement de C, 60 ms plus tard.
        fn tap_c(&mut self, ms: u64) -> Outcome {
            let outcome = self.key(ms, Key::C, true);
            self.key(ms + 60, Key::C, false);
            outcome
        }
    }

    #[test]
    fn ctrl_c_c_rapide_est_reconnu() {
        let mut s = Scenario::new();
        s.key(0, Key::Ctrl, true);
        assert_eq!(s.tap_c(100), Outcome::FirstPress);
        assert_eq!(s.tap_c(300), Outcome::DoubleCopy);
    }

    #[test]
    fn un_seul_ctrl_c_ne_declenche_rien() {
        let mut s = Scenario::new();
        s.key(0, Key::Ctrl, true);
        assert_eq!(s.tap_c(100), Outcome::FirstPress);
        s.key(300, Key::Ctrl, false);
    }

    #[test]
    fn ctrl_c_maintenu_longtemps_ne_declenche_rien() {
        let mut s = Scenario::new();
        s.key(0, Key::Ctrl, true);
        assert_eq!(s.key(100, Key::C, true), Outcome::FirstPress);
        // Appuis en rafale pendant 2 secondes : tous ignorés.
        for ms in (600..2_100).step_by(33) {
            assert_eq!(s.key(ms, Key::C, true), Outcome::Nothing);
        }
        s.key(2_100, Key::C, false);
    }

    #[test]
    fn deux_ctrl_c_trop_espaces_ne_declenchent_rien() {
        let mut s = Scenario::new();
        s.key(0, Key::Ctrl, true);
        assert_eq!(s.tap_c(100), Outcome::FirstPress);
        assert_eq!(s.tap_c(700), Outcome::FirstPress);
    }

    #[test]
    fn le_delai_est_respecte_a_la_milliseconde() {
        let mut s = Scenario::new();
        s.key(0, Key::Ctrl, true);
        s.tap_c(100);
        assert_eq!(s.tap_c(600), Outcome::DoubleCopy);
        let mut s = Scenario::new();
        s.key(0, Key::Ctrl, true);
        s.tap_c(100);
        assert_eq!(s.tap_c(601), Outcome::FirstPress);
    }

    #[test]
    fn ctrl_relache_entre_les_deux_c_ne_declenche_rien() {
        let mut s = Scenario::new();
        s.key(0, Key::Ctrl, true);
        s.tap_c(100);
        s.key(200, Key::Ctrl, false);
        s.key(250, Key::Ctrl, true);
        assert_eq!(s.tap_c(300), Outcome::FirstPress);
    }

    #[test]
    fn avec_shift_alt_ou_win_rien_ne_se_passe() {
        let mut s = Scenario::new();
        s.others = true;
        s.key(0, Key::Ctrl, true);
        assert_eq!(s.tap_c(100), Outcome::Nothing);
        assert_eq!(s.tap_c(300), Outcome::Nothing);
    }

    #[test]
    fn c_sans_ctrl_ne_compte_pas() {
        let mut s = Scenario::new();
        assert_eq!(s.tap_c(100), Outcome::Nothing);
        assert_eq!(s.tap_c(300), Outcome::Nothing);
    }

    #[test]
    fn les_touches_simulees_par_plume_sont_ignorees() {
        let mut s = Scenario::new();
        s.from_plume = true;
        s.key(0, Key::Ctrl, true);
        assert_eq!(s.tap_c(100), Outcome::Nothing);
        assert_eq!(s.tap_c(300), Outcome::Nothing);
    }

    #[test]
    fn un_triple_c_ne_declenche_qu_une_fois() {
        let mut s = Scenario::new();
        s.key(0, Key::Ctrl, true);
        assert_eq!(s.tap_c(100), Outcome::FirstPress);
        assert_eq!(s.tap_c(250), Outcome::DoubleCopy);
        assert_eq!(s.tap_c(400), Outcome::FirstPress);
    }

    #[test]
    fn le_delai_se_regle() {
        set_delay_ms(800);
        assert_eq!(delay(), Duration::from_millis(800));
        set_delay_ms(500);
    }
}
