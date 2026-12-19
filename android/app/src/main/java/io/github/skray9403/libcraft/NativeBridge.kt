package io.github.skray9403.libcraft

import android.graphics.Bitmap
import androidx.annotation.Keep
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import org.json.JSONArray
import org.json.JSONObject
import java.nio.ByteBuffer

data class WordDocStats(
    val words: Int,
    val chars: Int,
    val paragraphs: Int,
    val headings: Int,
)

data class GridState(
    val title: String,
    val rows: List<List<String>>,
    val evaluated: List<List<String>>,
)

data class FigNodeInfo(
    val id: String,
    val name: String,
    val kind: String,
    val x: Float,
    val y: Float,
    val width: Float,
    val height: Float,
    val fillHex: String,
    val cornerRadius: Float,
)

data class FigSceneState(
    val rawJson: String,
    val title: String,
    val pageName: String,
    val width: Float,
    val height: Float,
    val nodes: List<FigNodeInfo>,
)

@Keep
object NativeBridge {
    init {
        runCatching { System.loadLibrary("libcraft_core") }
    }

    private external fun engineVersion(): String

    // LibPDF (hayro)
    private external fun pdfPageCount(pdfBytes: ByteArray): Int
    private external fun renderPdfPage(pdfBytes: ByteArray, pageIndex: Int, scale: Float): ByteArray

    // LibWord (OOXML .docx + PDF export)
    private external fun wordParseDocx(docxBytes: ByteArray, title: String): String
    private external fun wordBuildDocx(title: String, markedText: String): ByteArray
    private external fun wordBuildPdf(title: String, markedText: String): ByteArray
    private external fun wordStatsJson(markedText: String): String

    // LibGrid (.xlsx / .csv + Calc Engine)
    private external fun gridSampleJson(): String
    private external fun gridEvalJson(rawGridJson: String): String
    private external fun gridOpenXlsx(xlsxBytes: ByteArray, title: String): String
    private external fun gridOpenCsv(csvText: String, title: String): String
    private external fun gridBuildXlsx(rawGridJson: String): ByteArray

    // LibFig (.figcraft + tiny-skia)
    private external fun figSampleJson(): String
    private external fun figParseArchive(figBytes: ByteArray, title: String): String
    private external fun figRenderPage(figJson: String, selectedIdx: Int, scale: Float): ByteArray

    fun safeEngineVersion(): String =
        runCatching { engineVersion() }.getOrElse { "libcraft-core (preview)" }

    fun safePdfPageCount(pdfBytes: ByteArray): Int =
        runCatching { pdfPageCount(pdfBytes) }.getOrElse { -1 }

    fun renderPdfBitmap(pdfBytes: ByteArray, pageIndex: Int, scale: Float = 1.6f): ImageBitmap? =
        decodePackedRgba(runCatching { renderPdfPage(pdfBytes, pageIndex, scale) }.getOrNull())

    fun safeParseDocx(docxBytes: ByteArray, title: String): String? {
        val text = runCatching { wordParseDocx(docxBytes, title) }.getOrNull()
        return if (text.isNullOrEmpty()) null else text
    }

    fun safeBuildDocx(title: String, markedText: String): ByteArray? {
        val bytes = runCatching { wordBuildDocx(title, markedText) }.getOrNull()
        return if (bytes == null || bytes.isEmpty()) null else bytes
    }

    fun safeBuildPdf(title: String, markedText: String): ByteArray? {
        val bytes = runCatching { wordBuildPdf(title, markedText) }.getOrNull()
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

    fun safeGridSample(): GridState =
        parseGridJson(runCatching { gridSampleJson() }.getOrNull()) ?: fallbackGrid()

    fun safeGridEval(title: String, rows: List<List<String>>): GridState {
        val payload = encodeGridPayload(title, rows)
        return parseGridJson(runCatching { gridEvalJson(payload) }.getOrNull())
            ?: GridState(title, rows, rows)
    }

    fun safeGridOpenXlsx(bytes: ByteArray, title: String): GridState? =
        parseGridJson(runCatching { gridOpenXlsx(bytes, title) }.getOrNull())

    fun safeGridOpenCsv(csvText: String, title: String): GridState? =
        parseGridJson(runCatching { gridOpenCsv(csvText, title) }.getOrNull())

    fun safeGridBuildXlsx(title: String, rows: List<List<String>>): ByteArray? {
        val payload = encodeGridPayload(title, rows)
        val bytes = runCatching { gridBuildXlsx(payload) }.getOrNull()
        return if (bytes == null || bytes.isEmpty()) null else bytes
    }

    fun safeFigSample(): FigSceneState =
        parseFigJson(runCatching { figSampleJson() }.getOrNull()) ?: fallbackFig()

    fun safeFigOpenArchive(bytes: ByteArray, title: String): FigSceneState? =
        parseFigJson(runCatching { figParseArchive(bytes, title) }.getOrNull())

    fun renderFigBitmap(sceneJson: String, selectedIdx: Int, scale: Float = 1.8f): ImageBitmap? =
        decodePackedRgba(runCatching { figRenderPage(sceneJson, selectedIdx, scale) }.getOrNull())

    private fun decodePackedRgba(packed: ByteArray?): ImageBitmap? {
        if (packed == null || packed.size < 8) return null
        val buf = ByteBuffer.wrap(packed)
        val w = buf.int
        val h = buf.int
        if (w <= 0 || h <= 0 || w > 16384 || h > 16384) return null
        val byteCount = w.toLong() * h.toLong() * 4L
        if (byteCount > (Int.MAX_VALUE - 8).toLong() || packed.size.toLong() < 8L + byteCount) return null
        val bmp = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
        bmp.copyPixelsFromBuffer(ByteBuffer.wrap(packed, 8, byteCount.toInt()))
        return bmp.asImageBitmap()
    }

    private fun encodeGridPayload(title: String, rows: List<List<String>>): String {
        val obj = JSONObject()
        obj.put("title", title)
        val arr = JSONArray()
        rows.forEach { r ->
            val rArr = JSONArray()
            r.forEach { rArr.put(it) }
            arr.put(rArr)
        }
        obj.put("rows", arr)
        return obj.toString()
    }

    private fun parseGridJson(raw: String?): GridState? {
        if (raw.isNullOrBlank()) return null
        return runCatching {
            val obj = JSONObject(raw)
            val title = obj.optString("title", "Workbook.xlsx")
            val rows = parse2dArray(obj.getJSONArray("rows"))
            val eval = parse2dArray(obj.getJSONArray("evaluated"))
            GridState(title, rows, eval)
        }.getOrNull()
    }

    private fun parse2dArray(arr: JSONArray): List<List<String>> =
        List(arr.length()) { r ->
            val row = arr.getJSONArray(r)
            List(row.length()) { c -> row.optString(c, "") }
        }

    private fun parseFigJson(raw: String?): FigSceneState? {
        if (raw.isNullOrBlank()) return null
        return runCatching {
            val obj = JSONObject(raw)
            val title = obj.optString("title", "Design.figcraft")
            val pageName = obj.optString("page_name", "Page 1")
            val width = obj.optDouble("width", 390.0).toFloat()
            val height = obj.optDouble("height", 620.0).toFloat()
            val nArr = obj.optJSONArray("nodes") ?: JSONArray()
            val nodes = List(nArr.length()) { i ->
                val n = nArr.getJSONObject(i)
                FigNodeInfo(
                    id = n.optString("id", "n$i"),
                    name = n.optString("name", "Layer $i"),
                    kind = n.optString("kind", "RECTANGLE"),
                    x = n.optDouble("x", 0.0).toFloat(),
                    y = n.optDouble("y", 0.0).toFloat(),
                    width = n.optDouble("width", 100.0).toFloat(),
                    height = n.optDouble("height", 40.0).toFloat(),
                    fillHex = n.optString("fill_hex", "#D7AEFB"),
                    cornerRadius = n.optDouble("corner_radius", 8.0).toFloat(),
                )
            }
            FigSceneState(raw, title, pageName, width, height, nodes)
        }.getOrNull()
    }

    private fun fallbackGrid(): GridState {
        val rows = listOf(
            listOf("Category", "Owner", "Budget", "Status"),
            listOf("Cloud CI", "Infra", "1200", "On Track"),
            listOf("Design Ops", "Studio", "2400", "Active"),
            listOf("Total", "All", "=SUM(C2:C3)", "Under Budget"),
        )
        val eval = listOf(
            listOf("Category", "Owner", "Budget", "Status"),
            listOf("Cloud CI", "Infra", "1200", "On Track"),
            listOf("Design Ops", "Studio", "2400", "Active"),
            listOf("Total", "All", "3600", "Under Budget"),
        )
        return GridState("Q4_Budget_2026.xlsx", rows, eval)
    }

    private fun fallbackFig(): FigSceneState = FigSceneState(
        rawJson = "",
        title = "Mobile App UI.figcraft",
        pageName = "Home Screen (390×620)",
        width = 390f,
        height = 620f,
        nodes = listOf(
            FigNodeInfo("n1", "Top Floating Pill Chrome", "FRAME", 20f, 26f, 350f, 46f, "#FFFFFF", 23f),
            FigNodeInfo("n2", "Hero Feature Card", "RECTANGLE", 20f, 92f, 350f, 184f, "#E9D2FD", 22f),
        ),
    )
}
