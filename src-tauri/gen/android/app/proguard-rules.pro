# Add project specific ProGuard rules here.
# You can control the set of applied configuration files using the
# proguardFiles setting in build.gradle.
#
# For more details, see
#   http://developer.android.com/guide/developing/tools/proguard.html

# If your project uses WebView with JS, uncomment the following
# and specify the fully qualified class name to the JavaScript interface
# class:
#-keepclassmembers class fqcn.of.javascript.interface.for.webview {
#   public *;
#}

# Uncomment this to preserve the line number information for
# debugging stack traces.
#-keepattributes SourceFile,LineNumberTable

# If you keep the line number information, uncomment this to
# hide the original source file name.
#-renamesourcefileattribute SourceFile

# Plume : Tauri trouve les commandes du plugin Kotlin et lit leurs arguments par réflexion.
# Les règles de Tauri le font déjà, celles-ci gardent Plume à l'abri d'un changement de leur côté.
-keepattributes RuntimeVisibleAnnotations
-keep class io.github.joaonino91.plume.PlumePlugin { *; }
-keep class io.github.joaonino91.plume.TextArgs { *; }
-keep class io.github.joaonino91.plume.ColorArgs { *; }
