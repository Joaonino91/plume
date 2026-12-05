package io.github.joaonino91.plume

import android.content.Intent
import android.os.Bundle
import androidx.activity.enableEdgeToEdge

/**
 * L'écran de Plume ouvert depuis une autre app : « Plume » dans le menu qui s'affiche quand on
 * sélectionne un texte, ou Plume dans le menu Partager. Il s'ouvre par-dessus l'app d'origine.
 * Quand le texte sélectionné est modifiable, l'app d'origine attend le résultat : Remplacer le
 * lui renvoie (PlumePlugin.replace), et elle le met à la place de la sélection.
 */
class ProcessTextActivity : TauriActivity() {
  /** Texte reçu, rendu une seule fois à l'interface. */
  private var incoming: CharSequence? = null

  /** L'app d'origine attend le résultat (menu de sélection, texte modifiable). */
  var canReplace = false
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
      }
      Intent.ACTION_SEND -> {
        incoming = intent.getCharSequenceExtra(Intent.EXTRA_TEXT)
        canReplace = false
      }
    }
  }

  fun takeIncoming(): CharSequence? {
    val text = incoming
    incoming = null
    return text
  }
}
