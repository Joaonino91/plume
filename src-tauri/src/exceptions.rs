//! Apps de mots de passe : dans ces apps, Ctrl + C + C et le raccourci de secours ne font rien.
//! Plume ne lit pas le presse-papiers et n'ouvre rien, pour qu'un mot de passe affiché en clair
//! ne parte pas à l'IA par erreur.
//!
//! Au déclenchement seulement, Plume regarde le nom de l'exe et le titre de la fenêtre au premier
//! plan. Ils restent sur le PC : rien n'est gardé ni envoyé.

/// Un nom en « .exe » vise une app ; un autre texte, un bout du titre de la fenêtre (pour les
/// gestionnaires de mots de passe qui sont des pages web).
const PASSWORD_APPS: &[&str] = &[
    "keepass.exe",
    "keepassxc.exe",
    "bitwarden.exe",
    "1password.exe",
    "enpass.exe",
    "nordpass.exe",
    "keeperpasswordmanager.exe",
    "Dashlane",
    "Google Password Manager",
    "Gestionnaire de mots de passe Google",
    "Gestor de contraseñas de Google",
    "Google Passwortmanager",
    "Gestore delle password di Google",
];

/// L'app au premier plan est-elle une app de mots de passe ? `exe` : le nom de son exe
/// (« KeePass.exe »), `title` : le titre de sa fenêtre. Sans tenir compte des majuscules.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn is_password_app(exe: Option<&str>, title: Option<&str>) -> bool {
    let exe = exe.map(str::to_lowercase);
    let title = title.map(str::to_lowercase);
    PASSWORD_APPS.iter().map(|entry| entry.to_lowercase()).any(|entry| {
        if entry.ends_with(".exe") {
            exe.as_deref() == Some(entry.as_str())
        } else {
            title.as_deref().is_some_and(|title| title.contains(&entry))
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apps_de_mots_de_passe_reconnues() {
        assert!(is_password_app(Some("KeePass.exe"), Some("Base.kdbx - KeePass")));
        assert!(is_password_app(Some("Bitwarden.exe"), None));
        assert!(is_password_app(Some("1Password.exe"), Some("1Password")));
        // Le gestionnaire de Google est une page de Chrome : c'est le titre qui compte.
        assert!(is_password_app(Some("chrome.exe"), Some("Gestionnaire de mots de passe Google - Google Chrome")));
        assert!(is_password_app(Some("msedge.exe"), Some("Google Password Manager - Profil 1 - Microsoft Edge")));
    }

    #[test]
    fn les_autres_apps_ne_sont_pas_touchees() {
        assert!(!is_password_app(Some("chrome.exe"), Some("Boîte de réception - Gmail - Google Chrome")));
        assert!(!is_password_app(Some("notepad.exe"), Some("Sans titre - Bloc-notes")));
        assert!(!is_password_app(Some("WINWORD.EXE"), Some("Document1 - Word")));
        // Un nom d'exe doit être exact : « keepass.exe.bak » ou « mykeepass.exe » ne comptent pas.
        assert!(!is_password_app(Some("mykeepass.exe"), None));
        assert!(!is_password_app(None, None));
    }
}
