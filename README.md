<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/readme/banniere-sombre.png">
    <img src=".github/readme/banniere-claire.png" alt="Plume" width="360">
  </picture>
</p>

<p align="center">
  <b>Translate and fix any text, in any app, with the AI you choose.</b><br>
  Free and open source, for Windows 10 and 11, and for Android.
</p>

<p align="center">
  <a href="https://github.com/Joaonino91/plume/releases/latest"><b>Download Plume</b></a>
  &nbsp;·&nbsp;
  <a href="https://plumetext.com/#try"><b>Try it online</b></a>
  &nbsp;·&nbsp;
  <a href="README.fr.md">Lire en français</a>
</p>

<p align="center">
  <img src=".github/readme/traduire-en.png" alt="Plume translating a message into French" width="400">
  &nbsp;
  <img src=".github/readme/reecrire-en.png" alt="Plume fixing a text, with the changes highlighted" width="400">
</p>

## How it works

1. Select some text, in any app: an email, a chat, a web page, a document.
2. Press **Ctrl + C + C**: hold Ctrl and tap C twice.
3. Plume opens next to your mouse with the translation or a corrected version.
4. Click **Replace** to paste the result in place of the original text, or **Copy** it.

On Android, select some text and tap **Translate with Plume** or **Fix with Plume** in the menu that appears ([more](#on-android)).

## Features

- **Translate**: Auto (into your Windows language, or into English if the text is already in it), or into French, English, Spanish, Portuguese, Italian, German, Dutch, Indonesian, Malay, Simplified Chinese, Japanese, Korean or Arabic.
- **Rewrite**: Fix, Improve, Pro, Casual, Shorter, or your own instruction. **Show changes** highlights what changed, word by word.
- **Your AI, your key**: Claude, ChatGPT, Gemini, Mistral, Grok or DeepSeek, with three models each (Fast, Balanced, Max).
- **Your writing rules**, added to every request. By default: no em dash, keep my natural style.
- The result appears as it's written. You can edit it, copy it, paste it back with **Replace** or start again with **Retry** (Ctrl + Enter).
- Light, dark or system theme, six accent colors and a few soft gradient backgrounds.
- **On Android** too: Plume shows up in the text selection menu and in Share, and opens in a card over your app.
- Interface in English, French, Spanish, German and Italian.
- Plume lets you know when a new version is out (you can turn this off in the settings).
- Small: the installer weighs about 2.5 MB. Plume uses WebView2, already part of Windows.

## Install

Want to see it first? [Try Plume online](https://plumetext.com/#try), right in your browser: no install, no key, free.

1. Download `Plume_x64-setup.exe` from the [latest release](https://github.com/Joaonino91/plume/releases/latest).
2. Run it. Plume installs for your Windows account only, without admin rights.
3. Windows may show a blue "Windows protected your PC" screen (SmartScreen), because Plume isn't code-signed. Click **More info**, then **Run anyway**. See [Antivirus and SmartScreen](#antivirus-and-smartscreen) to check the file first.

On Windows 10, the installer downloads WebView2 if it's missing.

On Android, see [below](#on-android).

## First launch

Plume asks for three things before anything else:

1. **Choose your AI.**
2. **Create an API key** at your provider. The button opens the right page:

   | AI | Provider | Where to create a key |
   |---|---|---|
   | Claude | Anthropic | [platform.claude.com](https://platform.claude.com/settings/keys) |
   | ChatGPT | OpenAI | [platform.openai.com](https://platform.openai.com/settings/organization/api-keys) |
   | Gemini | Google | [aistudio.google.com](https://aistudio.google.com/apikey) |
   | Mistral | Mistral AI | [console.mistral.ai](https://console.mistral.ai/api-keys) |
   | Grok | xAI | [console.x.ai](https://console.x.ai) |
   | DeepSeek | DeepSeek | [platform.deepseek.com](https://platform.deepseek.com/api_keys) |

3. **Paste your key** and click **Test and save**. Plume checks it with a free request (the list of the provider's models), then stores it in the Windows vault.

The API is billed by usage, separately from subscriptions like ChatGPT Plus or Claude Pro. A short text usually costs very little, but check your provider's prices. Fast is the cheapest model, Max writes the best.

## Everyday use

- **Ctrl + C + C** works in any app. The two Cs must come within 500 ms (adjustable from 300 to 800 ms), and C must be released in between: a single Ctrl + C, even held down, never opens Plume.
- **Backup shortcut**: Alt + Shift + T (you can change it). Plume copies the selection for you and opens.
- **Escape** or the cross hides Plume. It stays in the notification area, at the bottom right of the screen. To quit, right-click its icon.
- **Long texts**: past 5,000 characters (adjustable), Plume doesn't send anything on its own. Click **Start** when you're ready. No document gets sent, and billed, by mistake.
- **Pause** Ctrl + C + C from the icon's menu.

## On Android

For phones running Android 7 or later, with a 64-bit ARM processor (almost every phone sold since 2017). See it in action on [plumetext.com](https://plumetext.com/android.html).

**Install**

1. On your phone, download `Plume_android.apk` from the [latest release](https://github.com/Joaonino91/plume/releases/latest).
2. Open it. The first time, Android asks you to allow your browser or Files app to install unknown apps: allow it, then tap **Install**.
3. Plume isn't on Google Play, so Play Protect may check it before installing.

New versions install over the old one: your settings and keys stay. When a new version is out, Plume says so at the top of its card: tap **Download**, then open the downloaded APK to install it.

**Everyday use**

- Select some text in any app, then tap **Translate with Plume** or **Fix with Plume** in the menu that appears. Some apps put them behind ⋮.
- Plume opens in a card at the bottom of the screen, over your app, and starts right away, as on Windows. You can switch between Translate and Rewrite, and pick a language or a mode.
- **Replace** puts the result in place of your text when you selected it in a field you can edit, like a message you're writing. Elsewhere, on a web page for example, use **Copy** or **Share**.
- The arrows at the top of the card open Plume full screen. Tap outside the card to close it.
- You can also send a text to Plume from any app's **Share** menu.

**What's different from Windows**

- Plume only asks for the Internet permission. It never reads the keyboard or the clipboard: your text comes from the selection menu or from Share. It writes to the clipboard only when you tap Copy.
- **Replace** hands the result back to the app through Android's selection menu: no simulated keys, no clipboard.
- Your API keys are encrypted with a key kept in the Android Keystore, in Plume's private storage. Android backup and the transfer to a new phone are turned off for Plume: on a new phone, you enter your key again.
- The APK is built by GitHub Actions ([`android.yml`](.github/workflows/android.yml)) and signed with Plume's own key. Its SHA-256 certificate fingerprint is `C6:0A:4E:BE:3E:48:4D:BF:2F:13:CF:97:D3:4A:C0:D4:1E:9F:21:12:D3:E4:79:0A:6F:A8:A3:F9:D5:15:16:D2`.

## Your data

Plume has no server. Your text goes straight from your PC or phone to the AI you chose, and only when you start a translation or a rewrite. That provider's privacy policy applies to it.

This is about the app. The online trial on plumetext.com is different: your text goes through the site's server, which passes it to Mistral AI and doesn't keep it. [Details](https://plumetext.com/legal.html#trial)

<p align="center">
  <img src=".github/readme/accueil-en.png" alt="Plume's welcome screen, which explains what it does with your data" width="400">
</p>

- **Network**: Plume connects to the API of the AI you chose, at a fixed address listed in [`src-tauri/src/providers.rs`](src-tauri/src/providers.rs), and to GitHub to find out whether a new version is out (next point). No telemetry, no analytics.
- **Updates**: one minute after startup (on Android, a few seconds after Plume opens), then at most once a day, Plume asks GitHub for the number of the latest published version, at a fixed address (`api.github.com/repos/Joaonino91/plume/releases/latest`). Nothing else is sent: not your text, not your key, not your settings, not your version number. As with any web page, GitHub sees your IP address. If there's a new version, Plume says so in the popup and in its icon's menu, or at the top of its card on Android. It never installs anything on its own: "Download" opens the new version's page (on Android, it downloads the APK, which you then install). Android closes Plume when you're not using it, so there Plume notes the date and result of its last check in a small file next to its settings. To stop it, untick "Let me know when a new version of Plume is out" in the settings. The code is in [`src-tauri/src/update.rs`](src-tauri/src/update.rs).
- **Language of your text**: in Translate, Plume recognizes it on your PC (alphabet, common words). When it can't, often for a single word, it first asks the same AI which language it is, then translates. The code is in [`src-tauri/src/language.rs`](src-tauri/src/language.rs).
- **API keys**: one per AI, stored in the Windows Credential Manager. Never in a file, never in the logs, never shown in full (only the last 4 characters). The interface never receives the key: every API call is made by Plume's Rust core. You can delete a key in the settings.
- **Settings**: a JSON file in `%APPDATA%\io.github.joaonino91.plume\`, without any key.
- **Keyboard**: to catch Ctrl + C + C in every app, Plume uses a Windows low-level keyboard hook (`SetWindowsHookExW` with `WH_KEYBOARD_LL`). With this kind of hook, Windows passes every key press to Plume. Plume only compares the key code with Ctrl and C: every other key is ignored and passed on at once. When Ctrl or C moves, Plume also checks whether Shift, Alt or Win are held, to leave shortcuts like Ctrl + Shift + C alone. Plume never blocks a key, and never records, stores or sends one. The code is in [`src-tauri/src/hotkey/`](src-tauri/src/hotkey/).
- **Clipboard**: Plume reads it only after Ctrl + C + C or the backup shortcut. It writes to it when you click Copy or Replace. With "Restore the previous clipboard after Replace" on, the temporary result stays out of the clipboard history (Win + V) and the cloud clipboard.
- **Replace**: Plume puts the result on the clipboard, brings back the window the text came from and sends Ctrl + V. The keys Plume sends itself are marked, so they never trigger Plume.

## Limits

- **Apps running as administrator**: Windows doesn't let a normal app send keys to an app running as administrator. Plume can't paste there: it copies the result and tells you to press Ctrl + V. Ctrl + C + C may not work in those apps either. Copy your text, open Plume from its icon and paste it in.
- **Windows and Android** for now.

## Antivirus and SmartScreen

Plume isn't code-signed: a certificate costs several hundred euros a year. That's why SmartScreen warns you the first time.

An unsigned app that watches the keyboard and reads the clipboard can also look like spyware to some antivirus engines, so a false alarm can happen. To check:

- Releases are built by GitHub Actions from the code in this repository ([`release.yml`](.github/workflows/release.yml)).
- Upload the installer to [VirusTotal](https://www.virustotal.com) before running it.
- Or build Plume yourself (below).

If Microsoft Defender flags Plume, please [open an issue](https://github.com/Joaonino91/plume/issues): false positives get reported to Microsoft.

## Build it yourself

You need Windows 10 or 11, [Rust](https://rustup.rs), the [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) ("Desktop development with C++") and [Node.js LTS](https://nodejs.org).

```powershell
git clone https://github.com/Joaonino91/plume.git
cd plume
npm ci
npm run tauri dev
```

To build the installer:

```powershell
npm run tauri build -- --bundles nsis
```

It lands in `src-tauri/target/release/bundle/nsis/`.

**Android**: the APK is built on GitHub by [`android.yml`](.github/workflows/android.yml) (Java 21, Android SDK and NDK, Rust target `aarch64-linux-android`). Its steps show how to build it yourself, with your own signing key.

**Demo mode**: `npm run dev`, then open <http://localhost:1420> in a browser. The interface runs on its own, with sample texts, without any key or AI call. Parameters let you pick what to show, for example `?view=settings&lang=de&theme=dark` (`view`: popup, settings, onboarding; `tab`: translate, rewrite; `theme`: light, dark, system).

**Tests**:

```powershell
npm test
cd src-tauri
cargo test
```

`npm test` checks the word-by-word diff and that every translation file has the same keys. `cargo test` checks the prompts, the Ctrl + C + C detection, the streaming, the clean-up of the result and the API errors.

### Project layout

```
src/                 interface (HTML, CSS, TypeScript, Vite)
  i18n/              interface languages
  lib/               diff, calls to the Rust core
  views/             popup, settings, first launch
src-tauri/           Rust core (Tauri 2)
  src/hotkey/        Ctrl + C + C detection
  src/paste_back/    Replace
  src/providers.rs   the AIs and their addresses
  src/ai.rs          API calls, with streaming
  src/language.rs    language of the text, target of Auto
  src/prompts.rs     instructions sent to the AI
  src/secrets.rs     API keys in the Windows vault
  src/update.rs      new version check on GitHub
  src/android.rs     Android: text received, Replace, Share
  gen/android/       Android project (selection menu, card)
```

## Add an interface language

1. Copy `src/i18n/fr.json` (the reference) or `src/i18n/en.json` to `src/i18n/<code>.json`, for example `pt.json`, and translate the values. Keep the keys and the `{placeholders}` as they are.
2. Add a line to `src/i18n/languages.json`, for example `{ "code": "pt", "name": "Português" }`.
3. For the Android selection menu, copy `src-tauri/gen/android/app/src/main/res/values-fr/menu.xml` to `values-<code>/menu.xml`, with the same texts as `menu.translate` and `menu.fix` in your file.
4. Run `npm test`: it checks that your file has exactly the same keys, and the Android menu texts.

Tone: direct and informal (like "tu" in French), short sentences, no em dash. Key names follow local usage (Strg + C + C in German). Don't translate "Plume" or "Joaonino91". More in [CONTRIBUTING.md](CONTRIBUTING.md).

## Security

To report a security issue, read [SECURITY.md](SECURITY.md). Please don't open a public issue for it.

## License

[MIT](LICENSE), by Joaonino91.

Plume uses the [Figtree](https://github.com/erikdkennedy/figtree) font (SIL Open Font License 1.1, see [`src/assets/fonts/OFL.txt`](src/assets/fonts/OFL.txt)) and is built with [Tauri](https://tauri.app).
