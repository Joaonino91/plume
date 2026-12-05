package io.github.joaonino91.plume

import android.os.Bundle
import androidx.activity.enableEdgeToEdge

/** L'écran de Plume ouvert par son icône : on y colle son texte à la main. */
class MainActivity : TauriActivity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    PlumeScreens.opening(this, savedInstanceState)
    super.onCreate(savedInstanceState)
    PlumeScreens.fitSystemBars(this)
  }
}
