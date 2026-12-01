package io.github.skray9403.libcraft

import android.graphics.Bitmap
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import org.json.JSONObject
import java.nio.ByteBuffer

data class WordDocStats(
    val words: Int,
    val chars: Int,
    val paragraphs: Int,
    val headings: Int,
)

object NativeBridge {
    init {
        runCatching { System.loadLibrary("libcraft_core") }
    }

    external fun engineVersion(): String
    external fun pdfPageCount(pdfBytes: ByteArray): Int
    external fun renderPdfPage(pdfBytes: ByteArray, pageIndex: Int, scale: Float): ByteArray
    external fun wordParseDocx(docxBytes: ByteArray, title: String): String
    external fun wordBuildDocx(title: String, markedText: String): ByteArray
    external fun wordStatsJson(markedText: String): String

    fun safeEngineVersion(): String =
        runCatching { engineVersion() }.getOrElse { "libcraft-core (preview)" }

    fun safePdfPageCount(pdfBytes: ByteArray): Int =
        runCatching { pdfPageCount(pdfBytes) }.getOrElse { -1 }

    fun renderPdfBitmap(pdfBytes: ByteArray, pageIndex: Int, scale: Float = 1.6f): ImageBitmap? {
        val packed = runCatching { renderPdfPage(pdfBytes, pageIndex, scale) }.getOrNull() ?: return null
        if (packed.size < 8) return null
        val buf = ByteBuffer.wrap(packed)
        val w = buf.int
        val h = buf.int
        if (w <= 0 || h <= 0 || packed.size < 8 + w * h * 4) return null
        val bmp = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
        bmp.copyPixelsFromBuffer(ByteBuffer.wrap(packed, 8, w * h * 4))
        return bmp.asImageBitmap()
    }

    fun safeParseDocx(docxBytes: ByteArray, title: String): String? {
        val text = runCatching { wordParseDocx(docxBytes, title) }.getOrNull()
        return if (text.isNullOrEmpty()) null else text
    }

    fun safeBuildDocx(title: String, markedText: String): ByteArray? {
        val bytes = runCatching { wordBuildDocx(title, markedText) }.getOrNull()
        return if (bytes == null || bytes.isEmpty()) null else bytes
    }

    fun safeWordStats(markedText: String): WordDocStats {
        val raw = runCatching { wordStatsJson(markedText) }.getOrNull()
        if (!raw.isNullOrBlank()) {
            runCatching {
                val obj = JSONObject(raw)
                return WordDocStats(
                    words = obj.optInt("words", 0),
                    chars = obj.optInt("chars", 0),
                    paragraphs = obj.optInt("paragraphs", 0),
                    headings = obj.optInt("headings", 0),
                )
            }
        }
        val lines = markedText.lines()
        val words = markedText.trim().split(Regex("\\s+")).count { it.isNotEmpty() }
        val headings = lines.count { it.startsWith("#") }
        return WordDocStats(words, markedText.length, lines.size, headings)
    }
}
