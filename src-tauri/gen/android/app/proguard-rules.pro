# Keep Tauri plugins, CameraX, and Google MLKit Barcode Scanner classes intact
-keep class app.tauri.** { *; }
-keep class com.softdrop.app.** { *; }
-keep class androidx.camera.** { *; }
-keep class com.google.mlkit.** { *; }
-keep class com.google.android.gms.** { *; }
-keepattributes *Annotation*,Signature,InnerClasses,EnclosingMethod
