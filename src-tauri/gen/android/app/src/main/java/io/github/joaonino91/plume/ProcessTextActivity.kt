package io.github.joaonino91.plume

import android.content.Intent
import android.os.Bundle
import androidx.activity.enableEdgeToEdge

/**
 * L'écran de Plume ouvert depuis une autre app : « Traduire avec Plume » ou « Corriger avec Plume »
 * dans le menu qui s'affiche quand on sélectionne un texte (deux alias de cet écran dans le
 * manifeste), ou Plume dans le menu Partager. Fenêtre transparente : l'interface dessine une carte
 * en bas de l'écran, et l'app d'origine reste visible derrière.
 * Quand le texte sélectionné est modifiable, l'app d'origine attend le résultat : Remplacer le
 * lui renvoie (PlumePlugin.replace), et elle le met à la place de la sélection.
 */
class ProcessTextActivity : TauriActivity() {
  /** Texte reçu, rendu une seule fois à l'interface. */
  private var incoming: CharSequence? = null

  /** L'app d'origine attend le résultat (menu de sélection, texte modifiable). */
  var canReplace = false
    private set

  /** Ce que l'utilisateur a choisi : « translate », « fix » (entrées du menu) ou « share » (Partager). */
  var action = "share"
    private set

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    readIntent(intent)
    PlumeScreens.opening(this, savedInstanceState)
    super.onCreate(savedInstanceState)
    PlumeScreens.fitSystemBars(this)
  }

  private fun readIntent(intent: Intent) {
    when (intent.action) {
      Intent.ACTION_PROCESS_TEXT -> {
        incoming = intent.getCharSequenceExtra(Intent.EXTRA_PROCESS_TEXT)
        val readOnly = intent.getBooleanExtra(Intent.EXTRA_PROCESS_TEXT_READONLY, false)
        // Une app qui attend le résultat a ouvert Plume « pour un résultat » : callingActivity est connue.
        canReplace = !readOnly && callingActivity != null
        // L'entrée du menu touchée : le nom de l'alias (manifeste) arrive avec le texte.
        action = if (intent.component?.className?.endsWith(".FixWithPlume") == true) "fix" else "translate"
      }
      Intent.ACTION_SEND -> {
        incoming = intent.getCharSequenceExtra(Intent.EXTRA_TEXT)
        canReplace = false
        action = "share"
      }
    }
  }

  fun takeIncoming(): CharSequence? {
    val text = incoming
    incoming = null
    return text
  }
}
