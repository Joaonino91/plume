<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/readme/banniere-sombre.png">
    <img src=".github/readme/banniere-claire.png" alt="Plume" width="360">
  </picture>
</p>

<p align="center">
  <b>Traduis et corrige n'importe quel texte, dans n'importe quelle app, avec l'IA de ton choix.</b><br>
  Gratuit et open source, pour Windows 10 et 11.
</p>

<p align="center">
  <a href="https://github.com/Joaonino91/plume/releases/latest"><b>Télécharger Plume</b></a>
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

## Ce que fait Plume

- **Traduire** : Auto (vers la langue de ton Windows, ou vers l'anglais si le texte y est déjà), ou vers le français, l'anglais, l'espagnol, le portugais, l'italien, l'allemand, le néerlandais, l'indonésien, le malais, le chinois simplifié, le japonais, le coréen ou l'arabe.
- **Réécrire** : Corriger, Améliorer, Pro, Décontracté, Plus court, ou ta propre consigne. **Voir les changements** surligne ce qui a changé, mot à mot.
- **Ton IA, ta clé** : Claude, ChatGPT, Gemini, Mistral, Grok ou DeepSeek, avec trois modèles chacune (Rapide, Équilibré, Max).
- **Tes règles d'écriture**, ajoutées à chaque demande. Par défaut : pas de tiret cadratin, garde mon style naturel.
- Le résultat s'affiche au fil de l'écriture. Tu peux le modifier, le copier, le recoller avec **Remplacer** ou recommencer avec **Relancer** (Ctrl + Entrée).
- Thème clair, sombre ou celui du système, six couleurs d'accent et quelques fonds en dégradé doux.
- Interface en français, anglais, espagnol, allemand et italien.
- Plume te prévient quand une nouvelle version sort (tu peux couper ça dans les réglages).
- Léger : l'installateur pèse environ 2,5 Mo. Plume utilise WebView2, déjà présent dans Windows.

## Installer

Envie de voir avant d'installer ? [Essaie Plume en ligne](https://plumetext.com/fr/#essayer), directement dans ton navigateur : sans installation, sans clé, gratuit.

1. Télécharge `Plume_x64-setup.exe` dans la [dernière version](https://github.com/Joaonino91/plume/releases/latest).
2. Lance-le. Plume s'installe pour ton compte Windows seulement, sans droits d'administrateur.
3. Windows peut afficher un écran bleu « Windows a protégé votre ordinateur » (SmartScreen), parce que Plume n'est pas signé. Clique sur **Informations complémentaires**, puis sur **Exécuter quand même**. Pour vérifier le fichier avant, lis [Antivirus et SmartScreen](#antivirus-et-smartscreen).

Sur Windows 10, l'installateur télécharge WebView2 s'il manque.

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

## Tes données

Plume n'a pas de serveur. Ton texte part directement de ton PC vers l'IA de ton choix, et seulement quand tu lances une traduction ou une réécriture. C'est la politique de confidentialité de ce fournisseur qui s'y applique.

Ça concerne l'app. L'essai en ligne de plumetext.com marche autrement : ton texte passe par le serveur du site, qui le transmet à Mistral AI et ne le garde pas. [En savoir plus](https://plumetext.com/fr/mentions-legales.html#essai)

<p align="center">
  <img src=".github/readme/accueil-fr.png" alt="L'écran d'accueil de Plume, qui explique ce qu'il fait avec tes données" width="400">
</p>

- **Réseau** : Plume se connecte à l'API de l'IA de ton choix, à une adresse fixe de la liste [`src-tauri/src/providers.rs`](src-tauri/src/providers.rs), et à GitHub pour savoir s'il existe une nouvelle version (point suivant). Aucune télémétrie, aucune statistique.
- **Mises à jour** : une minute après le démarrage, puis une fois par jour au plus, Plume demande à GitHub le numéro de la dernière version publiée, à une adresse fixe (`api.github.com/repos/Joaonino91/plume/releases/latest`). Rien d'autre n'est envoyé : ni ton texte, ni ta clé, ni tes réglages, ni le numéro de ta version. Comme pour n'importe quelle page web, GitHub voit ton adresse IP. S'il y a une nouvelle version, Plume le signale dans la popup et dans le menu de son icône. Il n'installe rien tout seul : « Télécharger » ouvre la page de la nouvelle version. Pour arrêter, décoche « Me prévenir quand une nouvelle version de Plume sort » dans les réglages. Le code est dans [`src-tauri/src/update.rs`](src-tauri/src/update.rs).
- **Langue de ton texte** : en Traduire, Plume la reconnaît sur ton PC (alphabet, mots courants). Quand il n'y arrive pas, souvent pour un mot seul, il demande d'abord à la même IA de quelle langue il s'agit, puis il traduit. Le code est dans [`src-tauri/src/language.rs`](src-tauri/src/language.rs).
- **Clés API** : une par IA, rangée dans le Gestionnaire d'identification de Windows. Jamais dans un fichier, jamais dans les journaux, jamais affichée en entier (seulement les 4 derniers caractères). L'interface ne reçoit jamais la clé : tous les appels à l'API partent du cœur Rust de Plume. Tu peux supprimer une clé dans les réglages.
- **Réglages** : un fichier JSON dans `%APPDATA%\io.github.joaonino91.plume\`, sans aucune clé.
- **Clavier** : pour repérer Ctrl + C + C dans toutes les apps, Plume utilise un hook clavier bas niveau de Windows (`SetWindowsHookExW` avec `WH_KEYBOARD_LL`). Avec ce type de hook, Windows fait passer chaque touche par Plume. Plume compare seulement le code de la touche avec Ctrl et C : toutes les autres touches sont ignorées et transmises aussitôt. Quand Ctrl ou C bouge, Plume regarde aussi si Shift, Alt ou Win sont enfoncés, pour laisser tranquilles les raccourcis comme Ctrl + Shift + C. Plume ne bloque jamais une touche et n'en enregistre, garde ni envoie aucune. Le code est dans [`src-tauri/src/hotkey/`](src-tauri/src/hotkey/).
- **Presse-papiers** : Plume le lit seulement après Ctrl + C + C ou le raccourci de secours. Il y écrit quand tu cliques sur Copier ou Remplacer. Avec l'option « Remettre l'ancien presse-papiers après Remplacer », le résultat de passage reste hors de l'historique (Win + V) et du presse-papiers cloud.
- **Remplacer** : Plume met le résultat dans le presse-papiers, ramène la fenêtre d'où vient le texte et envoie Ctrl + V. Les touches que Plume envoie lui-même sont marquées, pour ne jamais le déclencher.

## Limites

- **Apps lancées en administrateur** : Windows empêche une app normale d'envoyer des touches à une app lancée en administrateur. Plume ne peut pas y recoller : il copie le résultat et te dit de faire Ctrl + V. Ctrl + C + C peut aussi ne pas marcher dans ces apps. Copie ton texte, ouvre Plume depuis son icône et colle-le.
- **Windows seulement** pour l'instant.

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
  src/hotkey/        détection de Ctrl + C + C
  src/paste_back/    Remplacer
  src/providers.rs   les IA et leurs adresses
  src/ai.rs          appels aux API, en streaming
  src/language.rs    langue du texte, langue cible d'Auto
  src/prompts.rs     consignes envoyées à l'IA
  src/secrets.rs     clés API dans le coffre-fort de Windows
  src/update.rs      recherche d'une nouvelle version sur GitHub
```

## Ajouter une langue à l'interface

1. Copie `src/i18n/fr.json` (la référence) ou `src/i18n/en.json` en `src/i18n/<code>.json`, par exemple `pt.json`, et traduis les valeurs. Garde les clés et les `{variables}` telles quelles.
2. Ajoute une ligne dans `src/i18n/languages.json`, par exemple `{ "code": "pt", "name": "Português" }`.
3. Lance `npm test` : il vérifie que ton fichier a exactement les mêmes clés.

Ton : direct et informel (tutoiement), phrases courtes, pas de tiret cadratin. Les noms de touches suivent l'usage local (Strg + C + C en allemand). Ne traduis pas « Plume » ni « Joaonino91 ». Plus de détails dans [CONTRIBUTING.md](CONTRIBUTING.md).

## Sécurité

Pour signaler une faille, lis [SECURITY.md](SECURITY.md). Merci de ne pas ouvrir d'issue publique pour ça.

## Licence

[MIT](LICENSE), par Joaonino91.

Plume utilise la police [Figtree](https://github.com/erikdkennedy/figtree) (SIL Open Font License 1.1, voir [`src/assets/fonts/OFL.txt`](src/assets/fonts/OFL.txt)) et est construit avec [Tauri](https://tauri.app).
