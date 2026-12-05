package io.github.joaonino91.plume

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.view.View
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg
class TextArgs {
  lateinit var text: String
}

@InvokeArg
class ColorArgs {
  /** `#RRGGBB` ou `#AARRGGBB`. Rien : transparent. */
  var color: String? = null
}

/**
 * Le pont entre le cœur Rust de Plume (android.rs) et Android : texte reçu d'une autre app,
 * presse-papiers, Partager, retour du résultat à l'app d'origine et sortie de l'écran de Plume.
 */
@TauriPlugin
class PlumePlugin(activity: Activity) : Plugin(activity) {
  private val appContext: Context = activity.applicationContext

  /** Le texte reçu par l'écran qui affiche Plume, une seule fois. Rien si l'écran vient de l'icône. */
  @Command
  fun takeSharedText(invoke: Invoke) {
    val screen = invoke.activity as? ProcessTextActivity
    val result = JSObject()
    val text = screen?.takeIncoming()
    if (screen != null && text != null) {
      result.put("text", text.toString())
      result.put("canReplace", screen.canReplace)
      result.put("action", screen.action)
    }
    invoke.resolve(result)
  }

  /**
   * Couleur des bandes derrière les barres d'Android (heure, navigation), laissées libres par
   * PlumeScreens.fitSystemBars : le voile autour de la carte, ou le fond de Plume en plein écran.
   */
  @Command
  fun paint(invoke: Invoke) {
    val args = invoke.parseArgs(ColorArgs::class.java)
    val color = args.color?.let { runCatching { Color.parseColor(it) }.getOrNull() } ?: Color.TRANSPARENT
    invoke.activity?.findViewById<View>(android.R.id.content)?.setBackgroundColor(color)
    invoke.resolve()
  }

  /** Partager : ouvre le menu Partager d'Android avec le résultat, sans Plume dans la liste. */
  @Command
  fun share(invoke: Invoke) {
    val args = invoke.parseArgs(TextArgs::class.java)
    val screen = invoke.activity
    if (screen == null) {
      invoke.reject("noTarget")
      return
    }
    val send = Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, args.text)
    val chooser = Intent.createChooser(send, null)
      .putExtra(Intent.EXTRA_EXCLUDE_COMPONENTS, arrayOf(ComponentName(screen, ProcessTextActivity::class.java)))
    screen.startActivity(chooser)
    invoke.resolve()
  }

  /** Copier : met le résultat dans le presse-papiers. */
  @Command
  fun copy(invoke: Invoke) {
    val args = invoke.parseArgs(TextArgs::class.java)
    val clipboard = appContext.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
    clipboard.setPrimaryClip(ClipData.newPlainText("Plume", args.text))
    invoke.resolve()
  }

  /** Remplacer : renvoie le résultat à l'app d'origine, qui le met à la place de la sélection. */
  @Command
  fun replace(invoke: Invoke) {
    val args = invoke.parseArgs(TextArgs::class.java)
    val screen = invoke.activity as? ProcessTextActivity
    if (screen == null || !screen.canReplace) {
      invoke.reject("noTarget")
      return
    }
    screen.setResult(Activity.RESULT_OK, Intent().putExtra(Intent.EXTRA_PROCESS_TEXT, args.text))
    screen.finish()
    invoke.resolve()
  }

  /** Échap ou la croix : retour à l'app d'origine, ou à l'écran d'accueil si Plume a été ouvert par son icône. */
  @Command
  fun leave(invoke: Invoke) {
    when (val screen = invoke.activity) {
      is ProcessTextActivity -> screen.finish()
      null -> {}
      else -> screen.moveTaskToBack(true)
    }
    invoke.resolve()
  }
}
