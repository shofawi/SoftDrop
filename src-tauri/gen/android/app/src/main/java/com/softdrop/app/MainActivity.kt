package com.softdrop.app

import android.Manifest
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.ApplicationInfo
import android.content.pm.PackageManager
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.drawable.Drawable
import android.net.Uri
import android.net.wifi.WifiManager
import android.os.Build
import android.os.Bundle
import android.provider.DocumentsContract
import android.provider.OpenableColumns
import android.provider.Settings
import android.util.Base64
import android.view.View
import android.view.ViewGroup
import android.webkit.JavascriptInterface
import android.webkit.MimeTypeMap
import android.webkit.WebView
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.ActivityResultLauncher
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.content.ContextCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import org.json.JSONArray
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.FileInputStream
import java.io.FileOutputStream
import java.net.Inet4Address
import java.net.NetworkInterface
import java.util.concurrent.Executors
import java.util.zip.CRC32
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream

class MainActivity : TauriActivity() {
  private var lastTopDp: Int = 0
  private var lastBottomDp: Int = 0
  private var attachedWebView: WebView? = null
  private var hostKeepAlive: Boolean = false
  private var hostSubtitle: String = "SoftDrop host is running"
  private var activeTransfers: Int = 0
  private var askedNotifPerm: Boolean = false
  private val pendingSharesLock = Any()
  private val pendingShares = mutableListOf<JSONObject>()

  private val bgExecutor = Executors.newSingleThreadExecutor()
  private lateinit var folderPickerLauncher: ActivityResultLauncher<Uri?>
  private lateinit var notifPermLauncher: ActivityResultLauncher<String>

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()

    folderPickerLauncher = registerForActivityResult(
      ActivityResultContracts.OpenDocumentTree()
    ) { uri ->
      if (uri != null) {
        try {
          val flags = Intent.FLAG_GRANT_READ_URI_PERMISSION or
            Intent.FLAG_GRANT_WRITE_URI_PERMISSION
          contentResolver.takePersistableUriPermission(uri, flags)
          val prefs = getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
          prefs.edit().putString(KEY_SAVE_TREE_URI, uri.toString()).apply()
          val label = formatTreeUriLabel(uri)
          notifyFolderPicked(uri.toString(), label)
        } catch (e: Exception) {
          notifyFolderPicked("", "", e.message ?: "Could not grant folder permission")
        }
      } else {
        notifyFolderPicked("", "", "")
      }
    }

    notifPermLauncher = registerForActivityResult(
      ActivityResultContracts.RequestPermission()
    ) { _ -> }

    super.onCreate(savedInstanceState)

    val root: View = findViewById(android.R.id.content)
    ViewCompat.setOnApplyWindowInsetsListener(root) { view, insets ->
      val bars = insets.getInsets(
        WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout()
      )
      val density = resources.displayMetrics.density.coerceAtLeast(1f)
      lastTopDp = (bars.top / density + 0.5f).toInt()
      lastBottomDp = (bars.bottom / density + 0.5f).toInt()
      view.setPadding(0, 0, 0, 0)
      pushInsetsToWebView()
      view.postDelayed({ pushInsetsToWebView() }, 600)
      insets
    }

    handleShareIntent(intent)
  }

  override fun onNewIntent(intent: Intent) {
    super.onNewIntent(intent)
    setIntent(intent)
    handleShareIntent(intent)
  }

  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    attachedWebView = webView
    webView.addJavascriptInterface(AndroidBridge(), "SoftDropAndroid")
    pushInsetsToWebView()
  }

  override fun onWindowFocusChanged(hasFocus: Boolean) {
    super.onWindowFocusChanged(hasFocus)
    if (hasFocus) {
      pushInsetsToWebView()
      evalJs("window.__softdropNetworkResumed && window.__softdropNetworkResumed();")
    }
  }

  override fun onResume() {
    super.onResume()
    pushInsetsToWebView()
    evalJs("window.__softdropNetworkResumed && window.__softdropNetworkResumed();")
  }

  override fun onDestroy() {
    bgExecutor.shutdownNow()
    TransferService.stop(this)
    super.onDestroy()
  }

  private fun findWebView(view: View): WebView? {
    if (attachedWebView != null) return attachedWebView
    if (view is WebView) return view
    if (view is ViewGroup) {
      for (i in 0 until view.childCount) {
        val found = findWebView(view.getChildAt(i))
        if (found != null) return found
      }
    }
    return null
  }

  private fun evalJs(script: String) {
    runOnUiThread {
      val root = findViewById<View>(android.R.id.content) ?: return@runOnUiThread
      val webView = attachedWebView ?: findWebView(root) ?: return@runOnUiThread
      webView.evaluateJavascript(script, null)
    }
  }

  private fun pushInsetsToWebView() {
    val root: View = findViewById(android.R.id.content) ?: return
    root.post {
      val webView = findWebView(root) ?: return@post
      val js =
        "document.documentElement.style.setProperty('--safe-top','${lastTopDp}px');" +
        "document.documentElement.style.setProperty('--safe-bottom','${lastBottomDp}px');"
      webView.evaluateJavascript(js, null)
    }
  }

  private fun maybeRequestNotificationPermission() {
    if (askedNotifPerm) return
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
      val granted = ContextCompat.checkSelfPermission(
        this,
        Manifest.permission.POST_NOTIFICATIONS
      ) == PackageManager.PERMISSION_GRANTED
      if (!granted) {
        askedNotifPerm = true
        runOnUiThread {
          try {
            notifPermLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
          } catch (_: Exception) {
          }
        }
      }
    }
  }

  private fun getValidSavedTreeUri(): Uri? {
    val prefs = getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    val raw = prefs.getString(KEY_SAVE_TREE_URI, null) ?: return null
    val uri = Uri.parse(raw)
    val hasPerm = contentResolver.persistedUriPermissions.any { perm ->
      perm.uri == uri && perm.isWritePermission
    }
    return if (hasPerm) uri else null
  }

  private fun formatTreeUriLabel(uri: Uri): String {
    return try {
      val docId = DocumentsContract.getTreeDocumentId(uri)
      val parts = docId.split(":", limit = 2)
      val volume = parts.getOrNull(0).orEmpty()
      val rel = parts.getOrNull(1).orEmpty().trim('/')
      val rootLabel = when {
        volume.equals("primary", ignoreCase = true) -> "Internal"
        volume.isNotEmpty() -> "SD Card ($volume)"
        else -> "Selected folder"
      }
      if (rel.isNotEmpty()) {
        "$rootLabel / ${rel.replace("/", " / ")}"
      } else {
        rootLabel
      }
    } catch (_: Exception) {
      uri.lastPathSegment ?: "Selected folder"
    }
  }

  private fun notifyFolderPicked(uri: String, label: String, error: String = "") {
    val payload = JSONObject().apply {
      put("uri", uri)
      put("label", label)
      put("error", error)
    }.toString()
    evalJs("window.__softdropFolderPicked && window.__softdropFolderPicked($payload);")
  }

  private fun queryUriDisplayName(uri: Uri): String {
    var name = ""
    try {
      contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
        if (c.moveToFirst()) {
          val idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME)
          if (idx >= 0) name = c.getString(idx).orEmpty().trim()
        }
      }
    } catch (_: Exception) {
    }
    if (name.isBlank()) {
      name = uri.lastPathSegment?.substringAfterLast('/')?.substringAfterLast(':')?.trim().orEmpty()
    }
    if (name.isBlank()) name = "shared_file"
    if (!name.contains('.')) {
      val mime = try { contentResolver.getType(uri) } catch (_: Exception) { null }
      val ext = mime?.let { MimeTypeMap.getSingleton().getExtensionFromMimeType(it) }
      if (!ext.isNullOrBlank()) name = "$name.$ext"
    }
    return name
  }

  private fun stageSharedUris(uris: List<Uri>) {
    if (uris.isEmpty()) return
    bgExecutor.execute {
      val outDir = File(cacheDir, "shared_incoming").apply { mkdirs() }
      var added = 0
      val buf = ByteArray(128 * 1024)
      for (uri in uris) {
        try {
          val displayName = queryUriDisplayName(uri)
          val safeName = displayName.replace(Regex("[^A-Za-z0-9._ -]+"), "_").ifBlank { "shared_file" }
          val outFile = File(outDir, "${System.currentTimeMillis()}_${added}_$safeName")
          contentResolver.openInputStream(uri)?.use { input ->
            FileOutputStream(outFile).use { output ->
              var read: Int
              while (input.read(buf).also { read = it } != -1) {
                output.write(buf, 0, read)
              }
            }
          } ?: continue

          val item = JSONObject().apply {
            put("kind", "file")
            put("path", outFile.absolutePath)
            put("name", displayName)
            put("deleteAfter", true)
          }
          synchronized(pendingSharesLock) {
            pendingShares.add(item)
          }
          added += 1
        } catch (_: Exception) {
        }
      }
      if (added > 0) {
        evalJs("window.__softdropSharedIncoming && window.__softdropSharedIncoming();")
      }
    }
  }

  @Suppress("DEPRECATION")
  private fun handleShareIntent(intent: Intent?) {
    if (intent == null) return
    val action = intent.action ?: return
    if (action == Intent.ACTION_SEND) {
      val streamUri = intent.getParcelableExtra<Uri>(Intent.EXTRA_STREAM)
      if (streamUri != null) {
        intent.action = null
        stageSharedUris(listOf(streamUri))
      } else {
        val sharedText = intent.getStringExtra(Intent.EXTRA_TEXT)?.trim().orEmpty()
        if (sharedText.isNotEmpty()) {
          intent.action = null
          synchronized(pendingSharesLock) {
            pendingShares.add(
              JSONObject().apply {
                put("kind", "text")
                put("text", sharedText)
              }
            )
          }
          evalJs("window.__softdropSharedIncoming && window.__softdropSharedIncoming();")
        }
      }
    } else if (action == Intent.ACTION_SEND_MULTIPLE) {
      val uris = intent.getParcelableArrayListExtra<Uri>(Intent.EXTRA_STREAM).orEmpty()
      if (uris.isNotEmpty()) {
        intent.action = null
        stageSharedUris(uris)
      }
    }
  }

  private fun drawableToDataUrl(drawable: Drawable): String {
    return try {
      val size = 56
      val bmp = Bitmap.createBitmap(size, size, Bitmap.Config.ARGB_8888)
      val canvas = Canvas(bmp)
      drawable.setBounds(0, 0, size, size)
      drawable.draw(canvas)
      val bos = ByteArrayOutputStream()
      bmp.compress(Bitmap.CompressFormat.PNG, 85, bos)
      bmp.recycle()
      "data:image/png;base64," + Base64.encodeToString(bos.toByteArray(), Base64.NO_WRAP)
    } catch (_: Exception) {
      ""
    }
  }

  private fun sanitizeApkBaseName(raw: String): String {
    val cleaned = raw.replace(Regex("[^A-Za-z0-9._ -]+"), "_").trim()
    return if (cleaned.isBlank()) "App" else cleaned.replace(Regex("\\s+"), "_")
  }

  private fun writeStoredZipEntry(zos: ZipOutputStream, entryName: String, file: File) {
    val crc = CRC32()
    val buf = ByteArray(128 * 1024)
    FileInputStream(file).use { fis ->
      var read: Int
      while (fis.read(buf).also { read = it } != -1) {
        crc.update(buf, 0, read)
      }
    }
    val entry = ZipEntry(entryName).apply {
      method = ZipEntry.STORED
      size = file.length()
      compressedSize = file.length()
      this.crc = crc.value
    }
    zos.putNextEntry(entry)
    FileInputStream(file).use { fis ->
      var read: Int
      while (fis.read(buf).also { read = it } != -1) {
        zos.write(buf, 0, read)
      }
    }
    zos.closeEntry()
  }

  inner class AndroidBridge {
    @JavascriptInterface
    fun pickFolder() {
      runOnUiThread {
        try {
          folderPickerLauncher.launch(null)
        } catch (e: Exception) {
          notifyFolderPicked("", "", e.message ?: "Could not open folder picker")
        }
      }
    }

    @JavascriptInterface
    fun getSavedFolderJson(): String {
      val uri = getValidSavedTreeUri()
      val obj = JSONObject()
      if (uri != null) {
        obj.put("uri", uri.toString())
        obj.put("label", formatTreeUriLabel(uri))
      } else {
        obj.put("uri", "")
        obj.put("label", "")
      }
      return obj.toString()
    }

    @JavascriptInterface
    fun clearSavedFolder() {
      val prefs = getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
      prefs.edit().remove(KEY_SAVE_TREE_URI).apply()
    }

    @JavascriptInterface
    fun createFileInSavedFolder(fileName: String, mimeType: String): String {
      val treeUri = getValidSavedTreeUri() ?: return ""
      return try {
        val treeDocId = DocumentsContract.getTreeDocumentId(treeUri)
        val parentDocUri = DocumentsContract.buildDocumentUriUsingTree(treeUri, treeDocId)
        val safeMime = if (mimeType.isBlank()) "application/octet-stream" else mimeType
        val created = DocumentsContract.createDocument(
          contentResolver,
          parentDocUri,
          safeMime,
          fileName
        )
        created?.toString() ?: ""
      } catch (_: Exception) {
        ""
      }
    }

    @JavascriptInterface
    fun updateTransferNotification(activeCount: Int, title: String, detail: String, percent: Int) {
      activeTransfers = activeCount.coerceAtLeast(0)
      if (activeTransfers > 0) {
        maybeRequestNotificationPermission()
        TransferService.startOrUpdate(this@MainActivity, title, detail, percent)
      } else if (hostKeepAlive) {
        TransferService.startOrUpdate(
          this@MainActivity,
          "SoftDrop Host active",
          hostSubtitle,
          TransferService.PROGRESS_NONE
        )
      } else {
        TransferService.stop(this@MainActivity)
      }
    }

    @JavascriptInterface
    fun setHostKeepAlive(active: Boolean, subtitle: String) {
      hostKeepAlive = active
      if (subtitle.isNotBlank()) hostSubtitle = subtitle
      if (activeTransfers > 0) return
      if (active) {
        maybeRequestNotificationPermission()
        TransferService.startOrUpdate(
          this@MainActivity,
          "SoftDrop Host active",
          hostSubtitle,
          TransferService.PROGRESS_NONE
        )
      } else {
        TransferService.stop(this@MainActivity)
      }
    }

    @JavascriptInterface
    fun loadInstalledApps(includeSystem: Boolean) {
      bgExecutor.execute {
        try {
          val pm = packageManager
          val apps = pm.getInstalledApplications(PackageManager.GET_META_DATA)
          val items = ArrayList<JSONObject>()

          for (info in apps) {
            val isSystem = (info.flags and ApplicationInfo.FLAG_SYSTEM) != 0
            if (isSystem && !includeSystem) continue
            val srcPath = info.publicSourceDir ?: continue
            val baseFile = File(srcPath)
            if (!baseFile.exists() || !baseFile.canRead()) continue

            val splits = info.splitPublicSourceDirs?.filter { File(it).canRead() }.orEmpty()
            var totalSize = baseFile.length()
            for (sp in splits) {
              totalSize += File(sp).length()
            }

            val label = try {
              pm.getApplicationLabel(info)?.toString()?.trim().orEmpty()
            } catch (_: Exception) {
              ""
            }.ifBlank { info.packageName }

            val versionName = try {
              @Suppress("DEPRECATION")
              pm.getPackageInfo(info.packageName, 0)?.versionName.orEmpty()
            } catch (_: Exception) {
              ""
            }

            val iconUrl = try {
              drawableToDataUrl(pm.getApplicationIcon(info))
            } catch (_: Exception) {
              ""
            }

            items.add(
              JSONObject().apply {
                put("packageName", info.packageName)
                put("name", label)
                put("version", versionName)
                put("size", totalSize)
                put("isSplit", splits.isNotEmpty())
                put("splitCount", splits.size + 1)
                put("icon", iconUrl)
              }
            )
          }

          items.sortBy { it.optString("name").lowercase() }
          val arr = JSONArray()
          for (obj in items) arr.put(obj)
          val payload = JSONObject().apply {
            put("apps", arr)
            put("error", "")
          }.toString()
          evalJs("window.__softdropAppsLoaded && window.__softdropAppsLoaded($payload);")
        } catch (e: Exception) {
          val payload = JSONObject().apply {
            put("apps", JSONArray())
            put("error", e.message ?: "Could not list installed apps")
          }.toString()
          evalJs("window.__softdropAppsLoaded && window.__softdropAppsLoaded($payload);")
        }
      }
    }

    @JavascriptInterface
    fun prepareAppForUpload(packageName: String) {
      bgExecutor.execute {
        try {
          val pm = packageManager
          val info = pm.getApplicationInfo(packageName, 0)
          val basePath = info.publicSourceDir
            ?: throw IllegalStateException("APK file is not readable")
          val baseFile = File(basePath)
          if (!baseFile.exists() || !baseFile.canRead()) {
            throw IllegalStateException("APK file is not readable")
          }

          val label = pm.getApplicationLabel(info)?.toString()?.trim().orEmpty()
            .ifBlank { packageName }
          val versionName = try {
            @Suppress("DEPRECATION")
            pm.getPackageInfo(packageName, 0)?.versionName.orEmpty()
          } catch (_: Exception) {
            ""
          }
          val safeBase = sanitizeApkBaseName(
            if (versionName.isNotBlank()) "${label}_v${versionName}" else label
          )
          val iconUrl = try {
            drawableToDataUrl(pm.getApplicationIcon(info))
          } catch (_: Exception) {
            ""
          }
          val splits = info.splitPublicSourceDirs?.map { File(it) }
            ?.filter { it.exists() && it.canRead() }.orEmpty()

          val result = if (splits.isEmpty()) {
            JSONObject().apply {
              put("path", baseFile.absolutePath)
              put("name", "$safeBase.apk")
              put("deleteAfter", false)
              put("icon", iconUrl)
              put("error", "")
            }
          } else {
            val outDir = File(cacheDir, "apk_share").apply { mkdirs() }
            val outFile = File(outDir, "$safeBase.apks")
            ZipOutputStream(FileOutputStream(outFile)).use { zos ->
              writeStoredZipEntry(zos, "base.apk", baseFile)
              for (sp in splits) {
                writeStoredZipEntry(zos, sp.name, sp)
              }
            }
            JSONObject().apply {
              put("path", outFile.absolutePath)
              put("name", "$safeBase.apks")
              put("deleteAfter", true)
              put("icon", iconUrl)
              put("error", "")
            }
          }
          evalJs("window.__softdropAppPrepared && window.__softdropAppPrepared($result);")
        } catch (e: Exception) {
          val payload = JSONObject().apply {
            put("path", "")
            put("name", "")
            put("deleteAfter", false)
            put("error", e.message ?: "Could not prepare APK")
          }.toString()
          evalJs("window.__softdropAppPrepared && window.__softdropAppPrepared($payload);")
        }
      }
    }

    @JavascriptInterface
    fun getNetworkStatusJson(): String {
      val wifiEnabled = try {
        val wm = applicationContext.getSystemService(Context.WIFI_SERVICE) as? WifiManager
        wm?.isWifiEnabled == true
      } catch (_: Exception) {
        false
      }

      var hasLanIp = false
      try {
        val ifaces = NetworkInterface.getNetworkInterfaces()
        while (ifaces != null && ifaces.hasMoreElements()) {
          val iface = ifaces.nextElement()
          if (!iface.isUp || iface.isLoopback) continue
          val n = iface.name.lowercase()
          if (n.startsWith("rmnet") || n.startsWith("ccmni") || n.startsWith("pdp") || n.startsWith("dummy")) {
            continue
          }
          val addrs = iface.inetAddresses
          while (addrs.hasMoreElements()) {
            val addr = addrs.nextElement()
            if (addr is Inet4Address && !addr.isLoopbackAddress && !addr.isLinkLocalAddress) {
              hasLanIp = true
              break
            }
          }
          if (hasLanIp) break
        }
      } catch (_: Exception) {
      }

      return JSONObject().apply {
        put("wifiEnabled", wifiEnabled)
        put("hasLanIp", hasLanIp)
      }.toString()
    }

    @JavascriptInterface
    fun openWifiPanel() {
      runOnUiThread {
        try {
          val intent = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            Intent(Settings.Panel.ACTION_WIFI)
          } else {
            Intent(Settings.ACTION_WIFI_SETTINGS)
          }
          startActivity(intent)
        } catch (_: Exception) {
          try {
            startActivity(Intent(Settings.ACTION_WIFI_SETTINGS))
          } catch (_: Exception) {
          }
        }
      }
    }

    @JavascriptInterface
    fun takePendingSharesJson(): String {
      val arr = JSONArray()
      synchronized(pendingSharesLock) {
        for (item in pendingShares) {
          arr.put(item)
        }
        pendingShares.clear()
      }
      return arr.toString()
    }

    @JavascriptInterface
    fun openExternalUrl(url: String) {
      val trimmed = url.trim()
      if (!trimmed.startsWith("https://") && !trimmed.startsWith("http://")) return
      runOnUiThread {
        try {
          val intent = Intent(Intent.ACTION_VIEW, Uri.parse(trimmed)).apply {
            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
          }
          startActivity(intent)
        } catch (_: Exception) {
        }
      }
    }

    @JavascriptInterface
    fun openHotspotSettings() {
      runOnUiThread {
        val candidates = listOf(
          Intent().setComponent(ComponentName("com.android.settings", "com.android.settings.TetherSettings")),
          Intent("android.settings.TETHER_SETTINGS"),
          Intent(Settings.ACTION_WIRELESS_SETTINGS)
        )
        for (intent in candidates) {
          try {
            startActivity(intent)
            return@runOnUiThread
          } catch (_: Exception) {
          }
        }
      }
    }
  }

  companion object {
    private const val PREFS_NAME = "softdrop_prefs"
    private const val KEY_SAVE_TREE_URI = "save_tree_uri"
  }
}
