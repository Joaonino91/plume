package io.github.joaonino91.plume

import android.app.Activity
import android.os.Bundle
import android.view.View
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import java.lang.ref.WeakReference

/**
 * Les écrans de Plume : l'activité principale (icône) et ProcessTextActivity (menu de sélection,
 * Partager).
 */
object PlumeScreens {
  private var current: WeakReference<Activity>? = null

  /**
   * Un seul écran de Plume à la fois. Quand un nouveau s'ouvre, l'ancien se ferme et la fenêtre
   * de Plume passe au nouveau (android.rs, côté Rust). À appeler avant `super.onCreate`.
   */
  fun opening(activity: Activity, savedInstanceState: Bundle?) {
    val previous = current?.get()
    current = WeakReference(activity)
    // Un écran recréé par Android garde sa fenêtre : rien à fermer.
    if (savedInstanceState == null && previous != null && previous !== activity && !previous.isFinishing) {
      previous.finish()
    }
  }

  /**
   * Plume ne passe ni sous les barres d'Android (heure, boutons de navigation) ni sous le clavier.
   * À appeler après `super.onCreate`.
   */
  fun fitSystemBars(activity: Activity) {
    val content = activity.findViewById<View>(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
      val bars = insets.getInsets(
        WindowInsetsCompat.Type.systemBars() or
          WindowInsetsCompat.Type.displayCutout() or
          WindowInsetsCompat.Type.ime(),
      )
      view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
      WindowInsetsCompat.CONSUMED
    }
  }
}
