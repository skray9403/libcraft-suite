package io.github.skray9403.libcraft

import android.graphics.Bitmap
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import java.nio.ByteBuffer

object NativeBridge {
    init {
        runCatching { System.loadLibrary("libcraft_core") }
    }

    external fun engineVersion(): String
    external fun pdfPageCount(pdfBytes: ByteArray): Int
    external fun renderPdfPage(pdfBytes: ByteArray, pageIndex: Int, scale: Float): ByteArray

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
}
