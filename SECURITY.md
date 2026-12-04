# Security

## Report a vulnerability

Please don't open a public issue for a security problem. Use GitHub's private report instead: go to the **Security** tab of this repository, then click **Report a vulnerability**. Only the maintainer sees it.

Useful details: your Windows version, Plume's version (shown at the bottom of the settings), what you did and what happened.

Things that matter most for Plume:

- an API key that leaves the Windows vault, shows up in full, in a file, in the logs or in the interface;
- a network connection to anything other than the API of the chosen AI and the daily update check on GitHub (`src-tauri/src/update.rs`), or that check sending anything about the user;
- a key other than Ctrl and C being read, stored or sent;
- text sent to an AI without the user starting a translation or a rewrite;
- a way for web content or a copied text to run code in Plume.

Plume is maintained in spare time: you'll get an answer as soon as possible, usually within a few days.

## Signaler une faille

Merci de ne pas ouvrir d'issue publique pour un problème de sécurité. Utilise plutôt le signalement privé de GitHub : onglet **Security** de ce dépôt, puis **Report a vulnerability**. Seul le mainteneur le voit.

Indique ta version de Windows, celle de Plume (affichée en bas des réglages), ce que tu as fait et ce qui s'est passé. Tu auras une réponse dès que possible, en général sous quelques jours.
