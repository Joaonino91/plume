<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/readme/banniere-sombre.png">
    <img src=".github/readme/banniere-claire.png" alt="Plume" width="360">
  </picture>
</p>

<p align="center">
  <b>Traduis et corrige n'importe quel texte, dans n'importe quelle app, avec l'IA de ton choix.</b><br>
  Gratuit et open source, pour Windows 10 et 11, pour Mac (puce Apple) et pour Android.
</p>

<p align="center">
  <b>Nouveau dans la 1.2.0 : Plume arrive sur Mac et Android.</b>
</p>

<p align="center">
  <b>Télécharger Plume</b> pour
  <a href="#installer"><b>Windows</b></a>,
  <a href="#sur-mac"><b>Mac</b></a> ou
  <a href="#sur-android"><b>Android</b></a>
  &nbsp;·&nbsp;
  <a href="https://plumetext.com/fr/#essayer"><b>L'essayer en ligne</b></a>
  &nbsp;·&nbsp;
  <a href="README.md">Read in English</a>
</p>

<p align="center">
  <img src=".github/readme/traduire-fr.png" alt="Plume traduit un message en anglais" width="400">
  &nbsp;
  <img src=".github/readme/reecrire-fr.png" alt="Plume corrige un texte et montre les changements" width="400">
</p>

## Comment ça marche

1. Sélectionne un texte, dans n'importe quelle app : un mail, une discussion, une page web, un document.
2. Fais **Ctrl + C + C** : garde Ctrl enfoncé et appuie deux fois sur C.
3. Plume s'ouvre à côté de ta souris avec la traduction ou une version corrigée.
4. Clique sur **Remplacer** pour recoller le résultat à la place du texte d'origine, ou **Copie-le**.

Sur Mac, c'est pareil avec **⌘ + C + C** ([en savoir plus](#sur-mac)).

Sur Android, sélectionne un texte et touche **Traduire avec Plume** ou **Corriger avec Plume** dans le menu qui s'affiche ([en savoir plus](#sur-android)).

## Ce que fait Plume

- **Traduire** : Auto (vers la langue de ton Windows, ou vers l'anglais si le texte y est déjà), ou vers le français, l'anglais, l'espagnol, le portugais, l'italien, l'allemand, le néerlandais, l'indonésien, le malais, le chinois simplifié, le japonais, le coréen ou l'arabe.
- **Réécrire** : Corriger, Améliorer, Pro, Décontracté, Plus court, ou ta propre consigne. **Voir les changements** surligne ce qui a changé, mot à mot.
- **Ton IA, ta clé** : Claude, ChatGPT, Gemini, Mistral, Grok ou DeepSeek, avec trois modèles chacune (Rapide, Équilibré, Max).
- **Tes règles d'écriture**, ajoutées à chaque demande. Par défaut : pas de tiret cadratin, garde mon style naturel.
- Le résultat s'affiche au fil de l'écriture. Tu peux le modifier, le copier, le recoller avec **Remplacer** ou recommencer avec **Relancer** (Ctrl + Entrée).
- Thème clair, sombre ou celui du système, six couleurs d'accent et quelques fonds en dégradé doux.
- **Sur Mac** aussi, avec ⌘ + C + C et une icône dans la barre des menus.
- **Sur Android** aussi : Plume apparaît dans le menu de sélection de texte et dans Partager, et s'ouvre dans une carte par-dessus ton app.
- Interface en français, anglais, espagnol, allemand et italien.
- Plume te prévient quand une nouvelle version sort (tu peux couper ça dans les réglages).
- Léger : l'installateur pèse environ 2,5 Mo. Plume utilise WebView2, déjà présent dans Windows.

## Installer

Envie de voir avant d'installer ? [Essaie Plume en ligne](https://plumetext.com/fr/#essayer), directement dans ton navigateur : sans installation, sans clé, gratuit.

1. Télécharge `Plume_x64-setup.exe` dans la [dernière version](https://github.com/Joaonino91/plume/releases/latest).
2. Lance-le. Plume s'installe pour ton compte Windows seulement, sans droits d'administrateur.
3. Windows peut afficher un écran bleu « Windows a protégé votre ordinateur » (SmartScreen), parce que Plume n'est pas signé. Clique sur **Informations complémentaires**, puis sur **Exécuter quand même**. Pour vérifier le fichier avant, lis [Antivirus et SmartScreen](#antivirus-et-smartscreen).

Sur Windows 10, l'installateur télécharge WebView2 s'il manque.

Sur Mac ou sur Android, lis plus bas : [Sur Mac](#sur-mac), [Sur Android](#sur-android).

## Premier lancement

Plume te demande trois choses avant tout le reste :

1. **Choisis ton IA.**
2. **Crée une clé API** chez ton fournisseur. Le bouton ouvre la bonne page :

   | IA | Fournisseur | Où créer une clé |
   |---|---|---|
   | Claude | Anthropic | [platform.claude.com](https://platform.claude.com/settings/keys) |
   | ChatGPT | OpenAI | [platform.openai.com](https://platform.openai.com/settings/organization/api-keys) |
   | Gemini | Google | [aistudio.google.com](https://aistudio.google.com/apikey) |
   | Mistral | Mistral AI | [console.mistral.ai](https://console.mistral.ai/api-keys) |
   | Grok | xAI | [console.x.ai](https://console.x.ai) |
   | DeepSeek | DeepSeek | [platform.deepseek.com](https://platform.deepseek.com/api_keys) |

3. **Colle ta clé** et clique sur **Tester et enregistrer**. Plume la vérifie avec une demande gratuite (la liste des modèles du fournisseur), puis la range dans le coffre-fort de Windows.

L'API se paie à l'usage, à part des abonnements comme ChatGPT Plus ou Claude Pro. Un texte court coûte en général très peu, mais regarde les prix de ton fournisseur. Rapide est le modèle le moins cher, Max écrit le mieux.

## Au quotidien

- **Ctrl + C + C** marche dans toutes les apps. Les deux C doivent arriver en moins de 500 ms (réglable de 300 à 800 ms) et le C doit être relâché entre les deux : un seul Ctrl + C, même maintenu, n'ouvre jamais Plume.
- **Raccourci de secours** : Alt + Shift + T (modifiable). Plume copie la sélection à ta place et s'ouvre.
- **Échap** ou la croix masquent Plume. Il reste dans la zone de notification, en bas à droite de l'écran. Pour le quitter, fais un clic droit sur son icône.
- **Textes longs** : au-delà de 5 000 caractères (réglable), Plume n'envoie rien tout seul. Clique sur **Lancer** quand tu es prêt. Aucun document n'est envoyé (ni payé) par erreur.
- **Mets en pause** Ctrl + C + C depuis le menu de l'icône.

## Sur Mac

Pour les Mac à puce Apple (M1 et plus récents), sous macOS 11 ou plus récent. Pas de version pour les Mac Intel. La marche à suivre est aussi sur [plumetext.com](https://plumetext.com/fr/mac.html).

**Installer**

Plume pour Mac n'est pas notarisé par Apple : la notarisation coûte 99 $ par an et affiche le nom légal du développeur. macOS bloque donc Plume au premier lancement. Le code est public : tu peux vérifier ce qu'il fait, ou le compiler toi-même.

1. Télécharge `Plume_mac.dmg` dans la [dernière version](https://github.com/Joaonino91/plume/releases/latest), ouvre-le et glisse Plume dans le dossier Applications. Ouvre-le bien depuis Applications, pas depuis le `.dmg`.
2. macOS refuse de l'ouvrir et dit qu'il n'a pas pu le vérifier. Clique sur **Terminé**.
3. Ouvre **Réglages Système > Confidentialité et sécurité** et descends tout en bas. Clique sur **Ouvrir quand même** à côté de Plume (le bouton reste environ une heure), confirme, puis tape ton mot de passe de session.
4. Plume s'ouvre. Choisis ton IA et colle ta clé. Si macOS demande si Plume peut utiliser ton Trousseau, tape ton mot de passe et choisis **Toujours autoriser**.
5. Donne les deux autorisations que macOS exige, avec les boutons **Autoriser** de Plume :
   - **Surveillance de l'entrée**, pour reconnaître ⌘ + C + C. Plume ignore toutes les touches sauf ⌘ et C, et n'en garde aucune (détails plus bas).
   - **Accessibilité**, pour Remplacer et le raccourci de secours : Plume envoie ⌘ + V (ou ⌘ + C) à ton app. Facultatif : sans elle, Remplacer copie le résultat et tu le colles toi-même.

   Si macOS propose de quitter et rouvrir Plume, accepte. Tant qu'une autorisation manque, Plume s'ouvre sur ses réglages, où elles sont en haut.
6. Si macOS te demande si Plume peut lire le presse-papiers, choisis **Toujours autoriser** : Plume lit le texte que tu viens de copier, seulement après ⌘ + C + C.

Si macOS dit que Plume est « endommagé » et ne propose pas **Ouvrir quand même**, tape dans le Terminal `xattr -dr com.apple.quarantine /Applications/Plume.app`, puis rouvre Plume.

**Nouvelles versions** : depuis la 1.2.5, Plume te prévient quand une nouvelle version sort, dans sa popup et dans le menu de son icône. **Télécharger** télécharge le nouveau `Plume_mac.dmg` : ouvre-le et remplace Plume dans Applications. Tes réglages et tes clés restent. Comme Plume n'est pas signé par Apple, macOS ne reconnaît pas la nouvelle version comme la même app : refais l'étape 3. Si ⌘ + C + C ou Remplacer ne marchent plus, retire Plume des listes Surveillance de l'entrée et Accessibilité avec le bouton −, puis clique à nouveau sur **Autoriser** dans Plume.

**Au quotidien**

- Comme sur Windows, avec ⌘ à la place de Ctrl : **⌘ + C + C**, et **⌘ + Entrée** pour Relancer. Raccourci de secours : **⌥ + ⇧ + T**.
- Plume vit dans la barre des menus, en haut à droite de l'écran, sans icône dans le Dock. Son menu permet de mettre ⌘ + C + C en pause, d'ouvrir les réglages ou de quitter Plume.

**Ce qui change par rapport à Windows**

- **Clavier** : pour repérer ⌘ + C + C dans toutes les apps, Plume utilise une écoute du clavier en lecture seule de macOS (`CGEventTap`), d'où l'autorisation Surveillance de l'entrée. macOS fait passer chaque touche par cette écoute. Plume compare seulement le code de la touche avec ⌘ et C : toutes les autres touches sont ignorées. Quand ⌘ ou C bouge, Plume regarde aussi si ⇧, ⌥ ou ⌃ sont enfoncés. En lecture seule, l'écoute ne peut ni bloquer ni modifier une touche, et Plume n'en enregistre, garde ni envoie aucune. Le code est dans [`src-tauri/src/hotkey/macos.rs`](src-tauri/src/hotkey/macos.rs).
- **Mots de passe** : comme sur Windows, ⌘ + C + C et le raccourci de secours ne font rien dans 1Password, Bitwarden, KeePassXC, MacPass, Keeper, l'app Mots de passe d'Apple et Trousseau d'accès. Plume les reconnaît à leur identifiant, au déclenchement, sans rien garder ni envoyer. Partout, il ne lit pas un texte marqué comme privé (`org.nspasteboard.ConcealedType`), comme le font certaines apps de mots de passe. La liste est dans [`src-tauri/src/hotkey/macos.rs`](src-tauri/src/hotkey/macos.rs).
- **Remplacer** : Plume met le résultat dans le presse-papiers, ramène l'app d'où vient le texte et envoie ⌘ + V, seulement si cette app est bien revenue au premier plan. Sinon Plume ne colle rien et te le dit : le résultat reste copié. Les touches que Plume envoie lui-même sont marquées, pour ne jamais le déclencher. Avec « Remettre l'ancien presse-papiers après Remplacer », le résultat de passage est marqué pour rester hors de l'historique des gestionnaires de presse-papiers qui suivent la convention de nspasteboard.org.
- Quelques apps ignorent les touches simulées (machines virtuelles, bureau à distance) : Remplacer n'y colle pas, et le résultat reste copié.
- **Clés API** dans le Trousseau de macOS. **Réglages** dans `~/Library/Application Support/io.github.joaonino91.plume/`, sans aucune clé.
- Le `.dmg` est compilé par GitHub Actions ([`mac.yml`](.github/workflows/mac.yml)), avec une simple signature « ad hoc », sans certificat Apple.

## Sur Android

Pour les téléphones sous Android 7 ou plus récent, avec un processeur ARM 64 bits (presque tous les téléphones vendus depuis 2017). Le voir en action sur [plumetext.com](https://plumetext.com/fr/android.html).

**Installer**

1. Sur ton téléphone, télécharge `Plume_android.apk` dans la [dernière version](https://github.com/Joaonino91/plume/releases/latest).
2. Ouvre-le. La première fois, Android te demande d'autoriser ton navigateur ou l'app Fichiers à installer des apps inconnues : autorise-le, puis touche **Installer**.
3. Plume n'est pas sur Google Play : Play Protect peut le vérifier avant de l'installer.

Les nouvelles versions s'installent par-dessus l'ancienne : tes réglages et tes clés restent. Quand une nouvelle version sort, Plume le signale en haut de sa carte : touche **Télécharger**, puis ouvre l'APK téléchargé pour l'installer.

**Au quotidien**

- Sélectionne un texte dans n'importe quelle app, puis touche **Traduire avec Plume** ou **Corriger avec Plume** dans le menu qui s'affiche. Certaines apps les rangent derrière ⋮.
- Plume s'ouvre dans une carte en bas de l'écran, par-dessus ton app, et se lance tout de suite, comme sur Windows. Tu peux passer de Traduire à Réécrire, et choisir une langue ou un mode.
- **Remplacer** met le résultat à la place de ton texte quand tu l'as sélectionné dans un champ modifiable, comme un message en cours d'écriture. Ailleurs, sur une page web par exemple, utilise **Copier** ou **Partager**.
- Les flèches en haut de la carte ouvrent Plume en plein écran. Touche en dehors de la carte pour la fermer.
- Tu peux aussi envoyer un texte à Plume depuis le menu **Partager** de n'importe quelle app.

**Ce qui change par rapport à Windows**

- Plume demande seulement l'accès à Internet. Il ne lit jamais le clavier ni le presse-papiers : ton texte vient du menu de sélection ou de Partager. Il écrit dans le presse-papiers seulement quand tu touches Copier.
- **Remplacer** rend le résultat à l'app par le menu de sélection d'Android : pas de touches simulées, pas de presse-papiers.
- Tes clés API sont chiffrées avec une clé gardée dans le Keystore d'Android, dans l'espace privé de Plume. La sauvegarde d'Android et le transfert vers un nouveau téléphone sont coupés pour Plume : sur un nouveau téléphone, tu entres à nouveau ta clé.
- L'APK est compilé par GitHub Actions ([`android.yml`](.github/workflows/android.yml)) et signé avec la clé de Plume. L'empreinte SHA-256 de son certificat est `C6:0A:4E:BE:3E:48:4D:BF:2F:13:CF:97:D3:4A:C0:D4:1E:9F:21:12:D3:E4:79:0A:6F:A8:A3:F9:D5:15:16:D2`.

## Tes données

Plume n'a pas de serveur. Ton texte part directement de ton ordinateur ou de ton téléphone vers l'IA de ton choix, et seulement quand tu lances une traduction ou une réécriture. C'est la politique de confidentialité de ce fournisseur qui s'y applique.

Ça concerne l'app. L'essai en ligne de plumetext.com marche autrement : ton texte passe par le serveur du site, qui le transmet à Mistral AI et ne le garde pas. [En savoir plus](https://plumetext.com/fr/mentions-legales.html#essai)

<p align="center">
  <img src=".github/readme/accueil-fr.png" alt="L'écran d'accueil de Plume, qui explique ce qu'il fait avec tes données" width="400">
</p>

- **Réseau** : Plume se connecte à l'API de l'IA de ton choix, à une adresse fixe de la liste [`src-tauri/src/providers.rs`](src-tauri/src/providers.rs), et à GitHub pour savoir s'il existe une nouvelle version (point suivant). Aucune télémétrie, aucune statistique.
- **Mises à jour** : une minute après le démarrage (sur Android, quelques secondes après l'ouverture de Plume), puis une fois par jour au plus, Plume demande à GitHub le numéro de la dernière version publiée, à une adresse fixe (`api.github.com/repos/Joaonino91/plume/releases/latest`). Rien d'autre n'est envoyé : ni ton texte, ni ta clé, ni tes réglages, ni le numéro de ta version. Comme pour n'importe quelle page web, GitHub voit ton adresse IP. S'il y a une nouvelle version, Plume le signale dans la popup et dans le menu de son icône, ou en haut de sa carte sur Android. Il n'installe rien tout seul : « Télécharger » ouvre la page de la nouvelle version (sur Android, il télécharge l'APK, et sur Mac le `.dmg`, que tu installes ensuite). Android ferme Plume quand tu ne t'en sers pas : là, Plume note la date et le résultat de sa dernière recherche dans un petit fichier, à côté de ses réglages. Pour arrêter, décoche « Me prévenir quand une nouvelle version de Plume sort » dans les réglages. Le code est dans [`src-tauri/src/update.rs`](src-tauri/src/update.rs). Sur Mac, Plume le fait depuis la 1.2.5.
- **Langue de ton texte** : en Traduire, Plume la reconnaît sur ton PC (alphabet, mots courants). Quand il n'y arrive pas, souvent pour un mot seul, il demande d'abord à la même IA de quelle langue il s'agit, puis il traduit. Le code est dans [`src-tauri/src/language.rs`](src-tauri/src/language.rs).
- **Clés API** : une par IA, rangée dans le Gestionnaire d'identification de Windows. Jamais dans un fichier, jamais dans les journaux, jamais affichée en entier (seulement les 4 derniers caractères). L'interface ne reçoit jamais la clé : tous les appels à l'API partent du cœur Rust de Plume. Tu peux supprimer une clé dans les réglages.
- **Réglages** : un fichier JSON dans `%APPDATA%\io.github.joaonino91.plume\`, sans aucune clé.
- **Clavier** : pour repérer Ctrl + C + C dans toutes les apps, Plume utilise un hook clavier bas niveau de Windows (`SetWindowsHookExW` avec `WH_KEYBOARD_LL`). Avec ce type de hook, Windows fait passer chaque touche par Plume. Plume compare seulement le code de la touche avec Ctrl et C : toutes les autres touches sont ignorées et transmises aussitôt. Quand Ctrl ou C bouge, Plume regarde aussi si Shift, Alt ou Win sont enfoncés, pour laisser tranquilles les raccourcis comme Ctrl + Shift + C. Plume ne bloque jamais une touche et n'en enregistre, garde ni envoie aucune. Le code est dans [`src-tauri/src/hotkey/`](src-tauri/src/hotkey/).
- **Presse-papiers** : Plume le lit seulement après Ctrl + C + C ou le raccourci de secours. Il ne lit pas un texte que l'app d'origine a marqué comme privé (formats `ExcludeClipboardContentFromMonitorProcessing` et `Clipboard Viewer Ignore`), comme le font certaines apps de mots de passe : la popup le dit, et rien n'est envoyé. Plume écrit dans le presse-papiers quand tu cliques sur Copier ou Remplacer. Avec l'option « Remettre l'ancien presse-papiers après Remplacer », le résultat de passage reste hors de l'historique (Win + V) et du presse-papiers cloud.
- **Apps de mots de passe** : dans KeePass, KeePassXC, Bitwarden, 1Password, Enpass, NordPass, Keeper, Dashlane et le Gestionnaire de mots de passe de Google, Ctrl + C + C et le raccourci de secours ne font rien. Pour les reconnaître, Plume regarde au déclenchement le nom de l'app au premier plan et le titre de sa fenêtre, sans rien garder ni envoyer. Une extension de navigateur (Bitwarden dans Chrome, par exemple) n'est pas reconnue : seule la marque « privé » de son texte, si elle la pose, protège ce qu'elle copie. La liste est dans [`src-tauri/src/exceptions.rs`](src-tauri/src/exceptions.rs).
- **Remplacer** : Plume met le résultat dans le presse-papiers, ramène la fenêtre d'où vient le texte et envoie Ctrl + V, seulement si cette fenêtre est bien revenue au premier plan. Sinon Plume ne colle rien et te le dit : le résultat reste copié. Les touches que Plume envoie lui-même sont marquées, pour ne jamais le déclencher.

## Limites

- **Apps lancées en administrateur** : Windows empêche une app normale d'envoyer des touches à une app lancée en administrateur. Plume ne peut pas y recoller : il copie le résultat et te dit de faire Ctrl + V. Ctrl + C + C peut aussi ne pas marcher dans ces apps. Copie ton texte, ouvre Plume depuis son icône et colle-le.
- **Windows, Mac (puce Apple) et Android** pour l'instant.

## Antivirus et SmartScreen

Plume n'est pas signé : un certificat coûte plusieurs centaines d'euros par an. C'est pour ça que SmartScreen te prévient la première fois.

Une app non signée qui surveille le clavier et lit le presse-papiers peut aussi ressembler à un logiciel espion pour certains antivirus : une fausse alerte peut arriver. Pour vérifier :

- Les versions publiées sont compilées par GitHub Actions à partir du code de ce dépôt ([`release.yml`](.github/workflows/release.yml)).
- Envoie l'installateur sur [VirusTotal](https://www.virustotal.com) avant de le lancer.
- Ou compile Plume toi-même (ci-dessous).

Si Microsoft Defender signale Plume, [ouvre une issue](https://github.com/Joaonino91/plume/issues) : les fausses alertes sont signalées à Microsoft.

## Le compiler toi-même

Il te faut Windows 10 ou 11, [Rust](https://rustup.rs), les [outils de compilation C++ de Microsoft](https://visualstudio.microsoft.com/visual-cpp-build-tools/) (« Développement Desktop en C++ ») et [Node.js LTS](https://nodejs.org).

```powershell
git clone https://github.com/Joaonino91/plume.git
cd plume
npm ci
npm run tauri dev
```

Pour fabriquer l'installateur :

```powershell
npm run tauri build -- --bundles nsis
```

Il arrive dans `src-tauri/target/release/bundle/nsis/`.

**Mac** : le `.dmg` est compilé sur GitHub par [`mac.yml`](.github/workflows/mac.yml). Sur un Mac à puce Apple avec [Rust](https://rustup.rs), [Node.js LTS](https://nodejs.org) et les outils de développement d'Apple (`xcode-select --install`) : `npm ci`, puis `npm run tauri build -- --bundles app,dmg`.

**Android** : l'APK est compilé sur GitHub par [`android.yml`](.github/workflows/android.yml) (Java 21, SDK et NDK d'Android, cible Rust `aarch64-linux-android`). Ses étapes montrent comment le compiler toi-même, avec ta propre clé de signature.

**Mode démo** : `npm run dev`, puis ouvre <http://localhost:1420> dans un navigateur. L'interface tourne toute seule, avec des textes d'exemple, sans clé ni appel à une IA. Des paramètres choisissent ce qui s'affiche, par exemple `?view=settings&lang=de&theme=dark` (`view` : popup, settings, onboarding ; `tab` : translate, rewrite ; `theme` : light, dark, system).

**Tests** :

```powershell
npm test
cd src-tauri
cargo test
```

`npm test` vérifie le diff mot à mot et que tous les fichiers de traduction ont les mêmes clés. `cargo test` vérifie les consignes envoyées à l'IA, la détection de Ctrl + C + C, le streaming, le nettoyage du résultat et les erreurs de l'API.

### Organisation du code

```
src/                 interface (HTML, CSS, TypeScript, Vite)
  i18n/              langues de l'interface
  lib/               diff, appels au cœur Rust
  views/             popup, réglages, premier lancement
src-tauri/           cœur Rust (Tauri 2)
  src/hotkey/        détection de Ctrl + C + C (⌘ + C + C sur Mac)
  src/paste_back/    Remplacer
  src/providers.rs   les IA et leurs adresses
  src/ai.rs          appels aux API, en streaming
  src/language.rs    langue du texte, langue cible d'Auto
  src/prompts.rs     consignes envoyées à l'IA
  src/secrets.rs     clés API dans le coffre-fort de Windows ou le Trousseau de macOS
  src/update.rs      recherche d'une nouvelle version sur GitHub
  src/android.rs     Android : texte reçu, Remplacer, Partager
  gen/android/       projet Android (menu de sélection, carte)
```

## Ajouter une langue à l'interface

1. Copie `src/i18n/fr.json` (la référence) ou `src/i18n/en.json` en `src/i18n/<code>.json`, par exemple `pt.json`, et traduis les valeurs. Garde les clés et les `{variables}` telles quelles.
2. Ajoute une ligne dans `src/i18n/languages.json`, par exemple `{ "code": "pt", "name": "Português" }`.
3. Pour le menu de sélection d'Android, copie `src-tauri/gen/android/app/src/main/res/values-fr/menu.xml` en `values-<code>/menu.xml`, avec les mêmes textes que `menu.translate` et `menu.fix` de ton fichier.
4. Lance `npm test` : il vérifie que ton fichier a exactement les mêmes clés, et les textes du menu d'Android.

Ton : direct et informel (tutoiement), phrases courtes, pas de tiret cadratin. Les noms de touches suivent l'usage local (Strg + C + C en allemand). Ne traduis pas « Plume » ni « Joaonino91 ». Plus de détails dans [CONTRIBUTING.md](CONTRIBUTING.md).

## Sécurité

Pour signaler une faille, lis [SECURITY.md](SECURITY.md). Merci de ne pas ouvrir d'issue publique pour ça.

## Licence

[MIT](LICENSE), par Joaonino91.

Plume utilise la police [Figtree](https://github.com/erikdkennedy/figtree) (SIL Open Font License 1.1, voir [`src/assets/fonts/OFL.txt`](src/assets/fonts/OFL.txt)) et est construit avec [Tauri](https://tauri.app).
