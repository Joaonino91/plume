# Contributing to Plume

Thanks for your help! *Le français suit plus bas.*

## Report a bug or suggest an idea

Open an [issue](https://github.com/Joaonino91/plume/issues/new/choose). For a bug, give your Windows version, Plume's version (at the bottom of the settings), the AI you use, the app you copied from and what happened. **Never paste your API key**, not even part of it.

For a security problem, follow [SECURITY.md](SECURITY.md) instead.

## Translate the interface

The interface texts live in `src/i18n/`, one file per language. French (`fr.json`) is the reference.

- **New language**: copy `fr.json` or `en.json` to `src/i18n/<code>.json` (an ISO 639-1 code, like `pt` or `nl`), translate the values, then add a line to `src/i18n/languages.json`. Nothing else to change: the interface and the tray menu pick it up.
- **Fix a translation**: edit the file and open a pull request.
- Keep the keys, the `{placeholders}` and the line breaks (`\n`) as they are.
- Tone: direct and informal, short sentences, no em dash. Key names follow local usage (Strg + C + C in German). Don't translate "Plume" or "Joaonino91".
- German and other long languages: check that the labels fit with the demo mode (`npm run dev`, then <http://localhost:1420/?lang=de>, try `view=settings` and `view=onboarding` too).
- Run `npm test`: it checks that every file has exactly the same keys.

The translation target languages (Translate tab) are a separate list, in `src-tauri/src/prompts.rs` and `src-tauri/src/settings.rs`.

## Change the code

1. Build it: see "Build it yourself" in the [README](README.md).
2. Run the tests before you open a pull request: `npm test`, `npm run build` (it also checks the types) and `cargo test` in `src-tauri`.
3. Keep pull requests small, one change at a time. Comments in the code are in French, English is welcome too.

A few rules are part of what Plume promises its users. A pull request that breaks one won't be merged:

- **No telemetry, no analytics.** Plume only connects to the API of the AI the user chose, at a fixed address in `src-tauri/src/providers.rs`, and at most once a day to GitHub to check for a new version (`src-tauri/src/update.rs`: it asks for the latest version number and sends nothing about the user; it can be turned off in the settings).
- **API keys never leave the Rust core.** No Tauri command returns a key: only "a key is saved" and its last 4 characters. Keys live in the Windows vault, never in a file or a log.
- **The keyboard is never spied on.** The hook only looks at Ctrl and C, never blocks a key and never records, stores or sends one.
- **Text is sent only when the user starts a translation or a rewrite**, and never on its own above the length limit.
- **No text written into the code**: every interface string goes in the `src/i18n/` files, in all languages.
- **The interface talks about Plume, not about an AI.** The translation files never name one: AI and provider names come only from `src-tauri/src/providers.rs`, where the user needs them (AI picker, key creation, credits). A test checks it.

## Contribuer à Plume

Merci pour ton aide !

- **Un bug, une idée** : ouvre une [issue](https://github.com/Joaonino91/plume/issues/new/choose). Pour un bug, indique ta version de Windows, celle de Plume (en bas des réglages), l'IA utilisée, l'app d'où vient le texte et ce qui s'est passé. **Ne colle jamais ta clé API**, même en partie.
- **Une faille de sécurité** : suis [SECURITY.md](SECURITY.md).
- **Traduire l'interface** : copie `src/i18n/fr.json` (la référence) en `src/i18n/<code>.json`, traduis les valeurs et ajoute une ligne dans `src/i18n/languages.json`. Garde les clés, les `{variables}` et les sauts de ligne. Ton direct et informel, phrases courtes, pas de tiret cadratin. Lance `npm test` pour vérifier les clés.
- **Modifier le code** : lance `npm test`, `npm run build` et `cargo test` (dans `src-tauri`) avant d'ouvrir une pull request. Les règles ci-dessus (pas de télémétrie, la clé ne quitte jamais le cœur Rust, le clavier n'est jamais espionné, aucun texte en dur) s'appliquent à toutes les contributions.
