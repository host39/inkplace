package com.host39.inkspace

import android.app.Activity
import android.net.Uri
import android.net.http.SslError
import android.util.Base64
import android.webkit.SslErrorHandler
import android.webkit.WebView
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Channel
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.security.cert.CertificateException
import java.security.cert.X509Certificate

@InvokeArg
class WatchArgs {
  lateinit var refused: Channel
}

@InvokeArg
class TrustedArgs {
  /** With the port when it is not the usual one. */
  lateinit var host: String

  /** DER, Base64. */
  lateinit var certificate: String
}

@InvokeArg
class TrustArgs {
  var trusted: Array<TrustedArgs> = emptyArray()
}

/**
 * Answers for the WebView when Android does not accept a certificate. It goes on only when the
 * person trusted exactly this certificate for exactly this host. Anything else ends the connection
 * and is reported to the app (`packages/native/src/platform/android.rs`).
 */
object Certificates {
  @Volatile private var trusted = emptyMap<String, ByteArray>()
  @Volatile private var refused: Channel? = null

  fun watch(channel: Channel) {
    refused = channel
  }

  fun trust(entries: Array<TrustedArgs>) {
    trusted = entries.associate { it.host to Base64.decode(it.certificate, Base64.DEFAULT) }
  }

  /** Called by the WebViewClient (`apps/apk/.cargo/config.toml`). */
  fun decide(handler: SslErrorHandler, error: SslError) {
    val certificate = error.certificate.x509Certificate
    val host = Uri.parse(error.url).run { if (port == -1 || port == 443) host else "$host:$port" }
    if (certificate != null && isCurrent(certificate) && isTrusted(host, certificate)) {
      handler.proceed()
      return
    }
    handler.cancel()
    if (certificate != null) {
      val report = JSObject()
      report.put("url", error.url)
      report.put("certificate", Base64.encodeToString(certificate.encoded, Base64.NO_WRAP))
      refused?.send(report)
    }
  }

  private fun isTrusted(host: String?, certificate: X509Certificate) =
    trusted[host]?.contentEquals(certificate.encoded) == true

  private fun isCurrent(certificate: X509Certificate) = try {
    certificate.checkValidity()
    true
  } catch (_: CertificateException) {
    false
  }
}

@TauriPlugin
class CertificatesPlugin(private val activity: Activity) : Plugin(activity) {
  private var webView: WebView? = null

  override fun load(webView: WebView) {
    this.webView = webView
  }

  @Command
  fun watch(invoke: Invoke) {
    Certificates.watch(invoke.parseArgs(WatchArgs::class.java).refused)
    invoke.resolve()
  }

  @Command
  fun trust(invoke: Invoke) {
    Certificates.trust(invoke.parseArgs(TrustArgs::class.java).trusted)
    activity.runOnUiThread {
      // The WebView remembers its answers for a while.
      webView?.clearSslPreferences()
      invoke.resolve()
    }
  }
}
