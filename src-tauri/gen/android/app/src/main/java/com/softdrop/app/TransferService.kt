package com.softdrop.app

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.wifi.WifiManager
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import androidx.core.app.NotificationCompat
import androidx.core.content.ContextCompat

class TransferService : Service() {
  private var wakeLock: PowerManager.WakeLock? = null
  private var wifiLock: WifiManager.WifiLock? = null

  override fun onCreate() {
    super.onCreate()
    ensureChannel()
    acquireLocks()
  }

  override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
    val title = intent?.getStringExtra(EXTRA_TITLE) ?: "SoftDrop active"
    val detail = intent?.getStringExtra(EXTRA_DETAIL) ?: "Keeping transfers running"
    val progress = intent?.getIntExtra(EXTRA_PROGRESS, -1) ?: -1

    val notification = buildNotification(title, detail, progress)
    try {
      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
        startForeground(
          NOTIFICATION_ID,
          notification,
          ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC
        )
      } else {
        startForeground(NOTIFICATION_ID, notification)
      }
    } catch (_: Exception) {
      // Avoid crash if foreground start is restricted by OEM battery policy
    }

    return START_NOT_STICKY
  }

  override fun onDestroy() {
    releaseLocks()
    super.onDestroy()
  }

  override fun onBind(intent: Intent?): IBinder? = null

  private fun ensureChannel() {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      val nm = getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager ?: return
      val existing = nm.getNotificationChannel(CHANNEL_ID)
      if (existing == null) {
        val channel = NotificationChannel(
          CHANNEL_ID,
          "SoftDrop Transfers",
          NotificationManager.IMPORTANCE_LOW
        ).apply {
          description = "Keeps active SoftDrop uploads, downloads, and host sessions running"
          setShowBadge(false)
        }
        nm.createNotificationChannel(channel)
      }
    }
  }

  private fun buildNotification(title: String, detail: String, progress: Int): Notification {
    val openIntent = Intent(this, MainActivity::class.java).apply {
      flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
    }
    val piFlags = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.M) {
      PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
    } else {
      PendingIntent.FLAG_UPDATE_CURRENT
    }
    val pending = PendingIntent.getActivity(this, 0, openIntent, piFlags)

    val builder = NotificationCompat.Builder(this, CHANNEL_ID)
      .setSmallIcon(R.mipmap.ic_launcher)
      .setContentTitle(title)
      .setContentText(detail)
      .setContentIntent(pending)
      .setOngoing(true)
      .setOnlyAlertOnce(true)
      .setSilent(true)
      .setCategory(NotificationCompat.CATEGORY_PROGRESS)
      .setPriority(NotificationCompat.PRIORITY_LOW)

    if (progress in 0..100) {
      builder.setProgress(100, progress, false)
    } else if (progress == PROGRESS_INDETERMINATE) {
      builder.setProgress(0, 0, true)
    }

    return builder.build()
  }

  @Suppress("DEPRECATION")
  private fun acquireLocks() {
    try {
      val pm = getSystemService(Context.POWER_SERVICE) as? PowerManager
      if (pm != null && wakeLock == null) {
        wakeLock = pm.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "SoftDrop::TransferWakeLock").apply {
          setReferenceCounted(false)
          acquire(60 * 60 * 1000L)
        }
      }
    } catch (_: Exception) {
    }

    try {
      val wm = applicationContext.getSystemService(Context.WIFI_SERVICE) as? WifiManager
      if (wm != null && wifiLock == null) {
        val mode = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
          WifiManager.WIFI_MODE_FULL_LOW_LATENCY
        } else {
          WifiManager.WIFI_MODE_FULL_HIGH_PERF
        }
        wifiLock = wm.createWifiLock(mode, "SoftDrop::TransferWifiLock").apply {
          setReferenceCounted(false)
          acquire()
        }
      }
    } catch (_: Exception) {
    }
  }

  private fun releaseLocks() {
    try {
      if (wakeLock?.isHeld == true) wakeLock?.release()
    } catch (_: Exception) {
    }
    wakeLock = null

    try {
      if (wifiLock?.isHeld == true) wifiLock?.release()
    } catch (_: Exception) {
    }
    wifiLock = null
  }

  companion object {
    private const val CHANNEL_ID = "softdrop_transfers"
    private const val NOTIFICATION_ID = 5331
    private const val EXTRA_TITLE = "title"
    private const val EXTRA_DETAIL = "detail"
    private const val EXTRA_PROGRESS = "progress"
    const val PROGRESS_NONE = -2
    const val PROGRESS_INDETERMINATE = -1

    fun startOrUpdate(context: Context, title: String, detail: String, progress: Int) {
      val intent = Intent(context, TransferService::class.java).apply {
        putExtra(EXTRA_TITLE, title)
        putExtra(EXTRA_DETAIL, detail)
        putExtra(EXTRA_PROGRESS, progress)
      }
      try {
        ContextCompat.startForegroundService(context, intent)
      } catch (_: Exception) {
        try {
          context.startService(intent)
        } catch (_: Exception) {
        }
      }
    }

    fun stop(context: Context) {
      try {
        context.stopService(Intent(context, TransferService::class.java))
      } catch (_: Exception) {
      }
    }
  }
}
