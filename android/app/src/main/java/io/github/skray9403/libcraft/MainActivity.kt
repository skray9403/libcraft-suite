package io.github.skray9403.libcraft

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.PredictiveBackHandler
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Image
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.graphics.ImageBitmap
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.ChevronRight
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.ExpandMore
import androidx.compose.material.icons.rounded.FormatSize
import androidx.compose.material.icons.rounded.Layers
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.input.TextFieldValue
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.withStyle
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.heading
import androidx.compose.runtime.produceState
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.layout.heightIn
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch
import kotlin.math.min
import kotlin.math.pow

enum class SuiteApp(
    val label: String,
    val docTitle: String,
    val tabs: Pair<String, String>,
    val inspectorTitle: String,
    val actionIcon: ImageVector,
    val accentLight: Color,
    val accentSoftLight: Color,
    val accentDark: Color,
    val accentSoftDark: Color,
) {
    LibWord(
        label = "LibWord",
        docTitle = "Open Studio Handbook",
        tabs = "Read" to "Format",
        inspectorTitle = "Format & Outline",
        actionIcon = Icons.Rounded.FormatSize,
        accentLight = Color(0xFF1A73E8),
        accentSoftLight = Color(0xFFD3E3FD),
        accentDark = Color(0xFFA8C7FA),
        accentSoftDark = Color(0xFF0842A0),
    ),
    LibGrid(
        label = "LibGrid",
        docTitle = "Q4_Budget_2026",
        tabs = "Sheet" to "Format",
        inspectorTitle = "Cell & Pivot",
        actionIcon = Icons.Rounded.FormatSize,
        accentLight = Color(0xFF188038),
        accentSoftLight = Color(0xFFCEEAD6),
        accentDark = Color(0xFF81C995),
        accentSoftDark = Color(0xFF0F5223),
    ),
    LibPDF(
        label = "LibPDF",
        docTitle = "Architecture_Spec.pdf",
        tabs = "Read" to "Annotate",
        inspectorTitle = "Pages & OCR",
        actionIcon = Icons.Rounded.Layers,
        accentLight = Color(0xFFD93025),
        accentSoftLight = Color(0xFFFAD2CF),
        accentDark = Color(0xFFF28B82),
        accentSoftDark = Color(0xFF8C1D18),
    ),
    LibFig(
        label = "LibFig",
        docTitle = "Mobile App UI",
        tabs = "Canvas" to "Layers",
        inspectorTitle = "Design Inspector",
        actionIcon = Icons.Rounded.PlayArrow,
        accentLight = Color(0xFF8430CE),
        accentSoftLight = Color(0xFFE9D2FD),
        accentDark = Color(0xFFD7AEFB),
        accentSoftDark = Color(0xFF561D8A),
    ),
}

enum class DockRoute { Root, Search, Inspector, Settings }

@Immutable
data class DockSpec(
    val leftW: Float,
    val leftGap: Float,
    val centerW: Float,
    val rightGap: Float,
    val rightW: Float,
    val leftIconMorph: Float,
)

private fun dockSpecFor(route: DockRoute): DockSpec = when (route) {
    DockRoute.Root -> DockSpec(0f, 0f, 263f, 9f, 52f, 0f)
    DockRoute.Search -> DockSpec(52f, 8f, 204f, 8f, 52f, 1f)
    DockRoute.Inspector -> DockSpec(52f, 8f, 204f, 8f, 52f, 0f)
    DockRoute.Settings -> DockSpec(52f, 8f, 264f, 0f, 0f, 0f)
}

private fun lerpF(a: Float, b: Float, t: Float): Float = a + (b - a) * t

private fun lerpDockSpec(cur: DockSpec, prev: DockSpec, p: Float): DockSpec = DockSpec(
    leftW = lerpF(cur.leftW, prev.leftW, p),
    leftGap = lerpF(cur.leftGap, prev.leftGap, p),
    centerW = lerpF(cur.centerW, prev.centerW, p),
    rightGap = lerpF(cur.rightGap, prev.rightGap, p),
    rightW = lerpF(cur.rightW, prev.rightW, p),
    leftIconMorph = lerpF(cur.leftIconMorph, prev.leftIconMorph, p),
)

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            var activeApp by remember { mutableStateOf(SuiteApp.LibWord) }
            val dark = isSystemInDarkTheme()
            val scheme = if (dark) {
                darkColorScheme(
                    primary = activeApp.accentDark,
                    primaryContainer = activeApp.accentSoftDark,
                    onPrimaryContainer = Color(0xFFE8F0FE),
                    surface = Color(0xFF131314),
                    surfaceContainerLowest = Color(0xFF0E0E0F),
                    surfaceContainer = Color(0xFF1E1F22),
                    surfaceContainerHigh = Color(0xFF282A2C),
                    onSurface = Color(0xFFE3E3E3),
                    onSurfaceVariant = Color(0xFF9AA0A6),
                    outlineVariant = Color(0xFF333537),
                )
            } else {
                lightColorScheme(
                    primary = activeApp.accentLight,
                    primaryContainer = activeApp.accentSoftLight,
                    onPrimaryContainer = Color(0xFF0B1C33),
                    surface = Color(0xFFFFFFFF),
                    surfaceContainerLowest = Color(0xFFF1F3F4),
                    surfaceContainer = Color(0xFFF1F4F9),
                    surfaceContainerHigh = Color(0xFFE4EAF3),
                    onSurface = Color(0xFF1F1F1F),
                    onSurfaceVariant = Color(0xFF5F6368),
                    outlineVariant = Color(0xFFDADCE0),
                )
            }

            MaterialTheme(colorScheme = scheme) {
                LibCraftSuiteRoot(
                    activeApp = activeApp,
                    onSelectApp = { activeApp = it },
                )
            }
        }
    }
}

@Composable
fun LibCraftSuiteRoot(
    activeApp: SuiteApp,
    onSelectApp: (SuiteApp) -> Unit,
) {
    var route by remember { mutableStateOf(DockRoute.Root) }
    var rootTab by remember { mutableIntStateOf(0) }
    var searchQuery by remember { mutableStateOf("") }
    var menuOpen by remember { mutableStateOf(false) }
    var subMenuOpen by remember { mutableStateOf(false) }

    // Per-app interactive state
    var docsBold by remember { mutableStateOf(false) }
    var docsItalic by remember { mutableStateOf(false) }
    var docsCenter by remember { mutableStateOf(false) }
    var wordTitle by remember { mutableStateOf("Open Studio Handbook.docx") }
    var wordPreview by remember { mutableStateOf(false) }
    var wordField by remember {
        mutableStateOf(
            TextFieldValue(
                """# The Open Studio Handbook
## 1. Why share a studio?
Every Thursday evening the old print shop on Alder Street fills with people who make things. **LibWord** reads and writes real *.docx* OOXML files with __inline rich styles__ via libcraft-core.
### What we agree on
- Leave every workbench cleaner than you found it.
- Label shared tools, inks, and paper stock clearly.
## 2. Membership & Editing
Select any text and tap **B**, *I*, or __U__ in the Format pill, toggle Preview to see live rich typography, or tap Save .docx."""
            )
        )
    }
    var gridState by remember { mutableStateOf(NativeBridge.safeGridSample()) }
    var gridRow by remember { mutableIntStateOf(4) }
    var gridCol by remember { mutableIntStateOf(2) }
    val gridCell = "${'A' + gridCol}${gridRow + 1}"
    var gridFormulaInput by remember {
        mutableStateOf(gridState.rows.getOrNull(4)?.getOrNull(2) ?: "=SUM(C2:C4)")
    }
    var pdfHighlight by remember { mutableStateOf(true) }
    var pdfBytes by remember { mutableStateOf<ByteArray?>(null) }
    var pdfPageCount by remember { mutableIntStateOf(0) }
    var pdfPageIndex by remember { mutableIntStateOf(0) }
    var pdfBitmap by remember { mutableStateOf<ImageBitmap?>(null) }
    var pdfName by remember { mutableStateOf<String?>(null) }
    var figTool by remember { mutableStateOf("Move") }
    var figScene by remember { mutableStateOf(NativeBridge.safeFigSample()) }
    var figSel by remember { mutableIntStateOf(1) }
    var figBitmap by remember { mutableStateOf<ImageBitmap?>(null) }
    var zoom by remember { mutableFloatStateOf(1f) }

    // 1:1 Predictive Back state hoisted at root
    var backProgress by remember { mutableFloatStateOf(0f) }
    var backDir by remember { mutableFloatStateOf(1f) }

    val rootScroll = rememberScrollState()
    val snackbar = remember { SnackbarHostState() }
    val scope = rememberCoroutineScope()
    val context = LocalContext.current
    fun showMsg(msg: String) {
        scope.launch { snackbar.showSnackbar(msg) }
    }

    fun loadPdfPage(bytes: ByteArray, index: Int) {
        scope.launch {
            val bmp = withContext(Dispatchers.IO) {
                NativeBridge.renderPdfBitmap(bytes, index, 1.6f)
            }
            if (bmp != null) {
                pdfPageIndex = index
                pdfBitmap = bmp
            } else {
                showMsg("Could not render page ${index + 1}")
            }
        }
    }

    val openPdfLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri != null) {
            scope.launch {
                val bytes = withContext(Dispatchers.IO) {
                    context.contentResolver.openInputStream(uri)?.use { it.readBytes() }
                }
                if (bytes != null) {
                    val count = withContext(Dispatchers.IO) { NativeBridge.safePdfPageCount(bytes) }
                    if (count > 0) {
                        pdfBytes = bytes
                        pdfPageCount = count
                        pdfName = uri.lastPathSegment?.substringAfterLast('/') ?: "Document.pdf"
                        onSelectApp(SuiteApp.LibPDF)
                        route = DockRoute.Root
                        loadPdfPage(bytes, 0)
                        showMsg("Opened PDF ($count pages)")
                    } else {
                        showMsg("Invalid or unsupported PDF")
                    }
                }
            }
        }
    }

    val openDocxLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri != null) {
            scope.launch {
                val bytes = withContext(Dispatchers.IO) {
                    context.contentResolver.openInputStream(uri)?.use { it.readBytes() }
                }
                if (bytes != null) {
                    val fname = uri.lastPathSegment?.substringAfterLast('/') ?: "Document.docx"
                    val parsed = withContext(Dispatchers.IO) {
                        NativeBridge.safeParseDocx(bytes, fname)
                    }
                    if (parsed != null) {
                        wordTitle = fname
                        wordField = TextFieldValue(parsed)
                        onSelectApp(SuiteApp.LibWord)
                        route = DockRoute.Root
                        showMsg("Opened $fname")
                    } else {
                        showMsg("Could not parse .docx file")
                    }
                }
            }
        }
    }

    val saveDocxLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.CreateDocument(
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        ),
    ) { uri ->
        if (uri != null) {
            scope.launch {
                val ok = withContext(Dispatchers.IO) {
                    val bytes = NativeBridge.safeBuildDocx(wordTitle, wordField.text) ?: return@withContext false
                    context.contentResolver.openOutputStream(uri)?.use { it.write(bytes) } != null
                }
                showMsg(if (ok) "Saved $wordTitle" else "Failed to save .docx")
            }
        }
    }

    val exportWordPdfLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.CreateDocument("application/pdf"),
    ) { uri ->
        if (uri != null) {
            scope.launch {
                val ok = withContext(Dispatchers.IO) {
                    val bytes = NativeBridge.safeBuildPdf(wordTitle, wordField.text) ?: return@withContext false
                    context.contentResolver.openOutputStream(uri)?.use { it.write(bytes) } != null
                }
                showMsg(if (ok) "Exported PDF" else "Failed to export PDF")
            }
        }
    }

    val openGridLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri != null) {
            scope.launch {
                val bytes = withContext(Dispatchers.IO) {
                    context.contentResolver.openInputStream(uri)?.use { it.readBytes() }
                }
                if (bytes != null) {
                    val fname = uri.lastPathSegment?.substringAfterLast('/') ?: "Workbook.xlsx"
                    val loaded = withContext(Dispatchers.IO) {
                        if (fname.endsWith(".csv", ignoreCase = true) || !bytes.take(2).equals(listOf(0x50.toByte(), 0x4B.toByte()))) {
                            NativeBridge.safeGridOpenCsv(bytes.decodeToString(), fname)
                        } else {
                            NativeBridge.safeGridOpenXlsx(bytes, fname)
                        }
                    }
                    if (loaded != null) {
                        gridState = loaded
                        gridRow = 0
                        gridCol = 0
                        gridFormulaInput = loaded.rows.firstOrNull()?.firstOrNull().orEmpty()
                        onSelectApp(SuiteApp.LibGrid)
                        route = DockRoute.Root
                        showMsg("Opened $fname (${loaded.rows.size} rows)")
                    } else {
                        showMsg("Could not parse spreadsheet")
                    }
                }
            }
        }
    }

    val saveGridLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.CreateDocument(
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        ),
    ) { uri ->
        if (uri != null) {
            scope.launch {
                val ok = withContext(Dispatchers.IO) {
                    val bytes = NativeBridge.safeGridBuildXlsx(gridState.title, gridState.rows) ?: return@withContext false
                    context.contentResolver.openOutputStream(uri)?.use { it.write(bytes) } != null
                }
                showMsg(if (ok) "Saved ${gridState.title}" else "Failed to save .xlsx")
            }
        }
    }

    val openFigLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri != null) {
            scope.launch {
                val bytes = withContext(Dispatchers.IO) {
                    context.contentResolver.openInputStream(uri)?.use { it.readBytes() }
                }
                if (bytes != null) {
                    val fname = uri.lastPathSegment?.substringAfterLast('/') ?: "Design.figcraft"
                    val parsed = withContext(Dispatchers.IO) {
                        NativeBridge.safeFigOpenArchive(bytes, fname)
                    }
                    if (parsed != null) {
                        figScene = parsed
                        figSel = 0
                        onSelectApp(SuiteApp.LibFig)
                        route = DockRoute.Root
                        showMsg("Opened $fname (${parsed.nodes.size} layers)")
                    } else {
                        showMsg("Could not parse .figcraft file")
                    }
                }
            }
        }
    }

    LaunchedEffect(figScene.rawJson, figSel) {
        if (figScene.rawJson.isNotEmpty()) {
            val bmp = withContext(Dispatchers.IO) {
                NativeBridge.renderFigBitmap(figScene.rawJson, figSel, 1.8f)
            }
            if (bmp != null) figBitmap = bmp
        }
    }

    fun applyGridCellValue(r: Int, c: Int, newVal: String) {
        val title = gridState.title
        val updatedRows = gridState.rows.mapIndexed { ri, row ->
            if (ri == r) row.mapIndexed { ci, cell -> if (ci == c) newVal else cell } else row
        }
        gridFormulaInput = newVal
        scope.launch {
            gridState = withContext(Dispatchers.Default) {
                NativeBridge.safeGridEval(title, updatedRows)
            }
        }
    }

    PredictiveBackHandler(enabled = route != DockRoute.Root) { events ->
        try {
            events.collect { ev ->
                backProgress = ev.progress.coerceIn(0f, 1f)
                backDir = if (ev.swipeEdge == 0) 1f else -1f
            }
            route = DockRoute.Root
            backProgress = 0f
        } catch (_: CancellationException) {
            backProgress = 0f
        }
    }

    val canvasBg = MaterialTheme.colorScheme.surfaceContainerLowest
    val isRootScrolled = route == DockRoute.Root && rootScroll.value > 70

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(canvasBg),
    ) {
        // Live Root Underlay during Predictive Back scrub (p > 0.002)
        if (route != DockRoute.Root && backProgress > 0.002f) {
            val eased = 1f - (1f - backProgress).pow(1.45f)
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .graphicsLayer {
                        translationX = -backDir * (1f - eased) * 16.dp.toPx()
                        val sc = 0.94f + eased * 0.06f
                        scaleX = sc
                        scaleY = sc
                        alpha = 0.72f + eased * 0.28f
                    },
            ) {
                RootWorkspaceContent(
                    activeApp = activeApp,
                    wordTitle = wordTitle,
                    wordField = wordField,
                    wordPreview = wordPreview,
                    onToggleWordPreview = {},
                    onWordFieldChange = {},
                    onOpenDocx = {},
                    onSaveDocx = {},
                    onExportWordPdf = {},
                    docsBold = docsBold,
                    docsItalic = docsItalic,
                    docsCenter = docsCenter,
                    gridState = gridState,
                    gridRow = gridRow,
                    gridCol = gridCol,
                    gridFormulaInput = gridFormulaInput,
                    onGridFormulaChange = {},
                    onApplyGridFormula = {},
                    onSelectGridCell = { _, _ -> },
                    onOpenGrid = {},
                    onSaveGrid = {},
                    pdfHighlight = pdfHighlight,
                    pdfBitmap = pdfBitmap,
                    pdfPageIndex = pdfPageIndex,
                    pdfPageCount = pdfPageCount,
                    onOpenPdf = { openPdfLauncher.launch(arrayOf("application/pdf")) },
                    figTool = figTool,
                    figScene = figScene,
                    figBitmap = figBitmap,
                    figSel = figSel,
                    onSelectFigNode = {},
                    onOpenFig = {},
                    zoom = zoom,
                    onZoomChange = {},
                    scrollState = rootScroll,
                )
            }
        }

        // Foreground Active Screen (tracks Predictive Back 1:1)
        val fgEased = 1f - (1f - backProgress).pow(1.45f)
        val fgAlpha = if (backProgress < 0.62f) {
            1f - backProgress * 0.12f
        } else {
            (1f - (backProgress - 0.52f) * 2.1f).coerceAtLeast(0f)
        }
        Box(
            modifier = Modifier
                .fillMaxSize()
                .graphicsLayer {
                    if (route != DockRoute.Root && backProgress > 0f) {
                        translationX = backDir * fgEased * 26.dp.toPx()
                        val sc = 1f - fgEased * 0.11f
                        scaleX = sc
                        scaleY = sc
                        alpha = fgAlpha
                        clip = true
                        shape = RoundedCornerShape(min(28f, fgEased * 32f).dp)
                    }
                }
                .background(canvasBg),
        ) {
            when (route) {
                DockRoute.Root -> RootWorkspaceContent(
                    activeApp = activeApp,
                    wordTitle = wordTitle,
                    wordField = wordField,
                    wordPreview = wordPreview,
                    onToggleWordPreview = { wordPreview = !wordPreview },
                    onWordFieldChange = { wordField = it },
                    onOpenDocx = {
                        openDocxLauncher.launch(
                            arrayOf("application/vnd.openxmlformats-officedocument.wordprocessingml.document")
                        )
                    },
                    onSaveDocx = { saveDocxLauncher.launch(wordTitle) },
                    onExportWordPdf = { exportWordPdfLauncher.launch(wordTitle.removeSuffix(".docx") + ".pdf") },
                    docsBold = docsBold,
                    docsItalic = docsItalic,
                    docsCenter = docsCenter,
                    gridState = gridState,
                    gridRow = gridRow,
                    gridCol = gridCol,
                    gridFormulaInput = gridFormulaInput,
                    onGridFormulaChange = { gridFormulaInput = it },
                    onApplyGridFormula = { applyGridCellValue(gridRow, gridCol, gridFormulaInput) },
                    onSelectGridCell = { r, c ->
                        gridRow = r
                        gridCol = c
                        gridFormulaInput = gridState.rows.getOrNull(r)?.getOrNull(c).orEmpty()
                    },
                    onOpenGrid = { openGridLauncher.launch(arrayOf("*/*")) },
                    onSaveGrid = { saveGridLauncher.launch(gridState.title) },
                    pdfHighlight = pdfHighlight,
                    pdfBitmap = pdfBitmap,
                    pdfPageIndex = pdfPageIndex,
                    pdfPageCount = pdfPageCount,
                    onOpenPdf = { openPdfLauncher.launch(arrayOf("application/pdf")) },
                    figTool = figTool,
                    figScene = figScene,
                    figBitmap = figBitmap,
                    figSel = figSel,
                    onSelectFigNode = { figSel = it },
                    onOpenFig = { openFigLauncher.launch(arrayOf("*/*")) },
                    zoom = zoom,
                    onZoomChange = { zoom = it },
                    scrollState = rootScroll,
                )

                DockRoute.Search -> SearchCommandsScreen(
                    activeApp = activeApp,
                    query = searchQuery,
                    onExecute = { cmd ->
                        route = DockRoute.Root
                        showMsg("Executed $cmd")
                    },
                )

                DockRoute.Inspector -> InspectorSubScreen(
                    activeApp = activeApp,
                    onSelectAction = { label -> showMsg("Applied $label") },
                )

                DockRoute.Settings -> SettingsSubScreen(
                    activeApp = activeApp,
                    onSelectApp = {
                        onSelectApp(it)
                        route = DockRoute.Root
                        rootTab = 0
                    },
                )
            }
        }

        // Top 34dp Gradient Feather (No Solid Top Header Bar)
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(88.dp)
                .background(
                    Brush.verticalGradient(
                        listOf(canvasBg.copy(alpha = 0.96f), Color.Transparent),
                    ),
                ),
        )

        // Floating Pill Top Chrome (hidden on Inspector/Settings where heading lives in capCenter)
        AnimatedVisibility(
            visible = route == DockRoute.Root || route == DockRoute.Search,
            enter = fadeIn(),
            exit = fadeOut(),
            modifier = Modifier
                .align(Alignment.TopCenter)
                .statusBarsPadding()
                .padding(horizontal = 14.dp, vertical = 8.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                FloatingPillCircle(onClick = { showMsg("Saved ${activeApp.docTitle}") }) {
                    Icon(Icons.Rounded.Check, contentDescription = "Save", tint = MaterialTheme.colorScheme.primary)
                }

                // Center floating context pill
                Surface(
                    shape = CircleShape,
                    color = MaterialTheme.colorScheme.surface.copy(alpha = 0.94f),
                    shadowElevation = 8.dp,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
                    modifier = Modifier
                        .height(44.dp)
                        .widthIn(max = 186.dp)
                        .clickable { route = DockRoute.Inspector },
                ) {
                    Box(
                        modifier = Modifier.padding(horizontal = 14.dp),
                        contentAlignment = Alignment.Center,
                    ) {
                        Text(
                            text = if (activeApp == SuiteApp.LibPDF && pdfName != null) "$pdfName (${pdfPageIndex + 1}/$pdfPageCount)" else activeApp.docTitle,
                            style = MaterialTheme.typography.labelLarge,
                            fontWeight = FontWeight.SemiBold,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                }

                // Right joined 2-icon capsule: [ Action | ⋮ ]
                Surface(
                    shape = CircleShape,
                    color = MaterialTheme.colorScheme.surface.copy(alpha = 0.94f),
                    shadowElevation = 8.dp,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
                    modifier = Modifier.height(44.dp),
                ) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        modifier = Modifier.padding(horizontal = 4.dp),
                    ) {
                        Box(
                            modifier = Modifier
                                .size(36.dp)
                                .clip(CircleShape)
                                .clickable { route = DockRoute.Inspector },
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                imageVector = activeApp.actionIcon,
                                contentDescription = "Inspector",
                                tint = MaterialTheme.colorScheme.primary,
                                modifier = Modifier.size(20.dp),
                            )
                        }
                        Box(
                            modifier = Modifier
                                .size(36.dp)
                                .clip(CircleShape)
                                .clickable {
                                    menuOpen = !menuOpen
                                    subMenuOpen = false
                                },
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.MoreVert,
                                contentDescription = "More options",
                                modifier = Modifier.size(20.dp),
                            )
                        }
                    }
                }
            }
        }

        // Contextual Floating Formatting Pill above the 3-Capsule Dock (when Tab 1 is active on Root)
        AnimatedVisibility(
            visible = route == DockRoute.Root && rootTab == 1,
            enter = fadeIn(),
            exit = fadeOut(),
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .navigationBarsPadding()
                .padding(bottom = 74.dp, start = 20.dp, end = 20.dp),
        ) {
            Surface(
                shape = CircleShape,
                color = MaterialTheme.colorScheme.surface.copy(alpha = 0.95f),
                shadowElevation = 8.dp,
                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
                modifier = Modifier.height(40.dp),
            ) {
                Row(
                    modifier = Modifier
                        .horizontalScroll(rememberScrollState())
                        .padding(horizontal = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                ) {
                    when (activeApp) {
                        SuiteApp.LibWord -> {
                            FmtPillChip(if (wordPreview) "Edit" else "Preview", wordPreview) {
                                wordPreview = !wordPreview
                            }
                            FmtPillChip("B", false) {
                                wordField = wrapSelection(wordField, "**", "**")
                                showMsg("Wrapped selection in **bold**")
                            }
                            FmtPillChip("I", false) {
                                wordField = wrapSelection(wordField, "*", "*")
                                showMsg("Wrapped selection in *italic*")
                            }
                            FmtPillChip("U", false) {
                                wordField = wrapSelection(wordField, "__", "__")
                                showMsg("Wrapped selection in __underline__")
                            }
                            FmtPillChip("H1", false) {
                                wordField = wrapSelection(wordField, "## ", "")
                            }
                            FmtPillChip("Center", docsCenter) { docsCenter = !docsCenter }
                        }
                        SuiteApp.LibGrid -> {
                            FmtPillChip("Open", false) { openGridLauncher.launch(arrayOf("*/*")) }
                            FmtPillChip("Save .xlsx", false) { saveGridLauncher.launch(gridState.title) }
                            FmtPillChip("=SUM", false) {
                                applyGridCellValue(gridRow, gridCol, "=SUM(C2:C4)")
                                showMsg("Applied =SUM(C2:C4) to $gridCell")
                            }
                            FmtPillChip("=AVG", false) {
                                applyGridCellValue(gridRow, gridCol, "=AVERAGE(C2:C4)")
                                showMsg("Applied =AVERAGE(C2:C4) to $gridCell")
                            }
                            FmtPillChip("+ Row", false) {
                                val title = gridState.title
                                val cols = gridState.rows.firstOrNull()?.size ?: 4
                                val newRows = gridState.rows + listOf(List(cols) { "" })
                                scope.launch {
                                    gridState = withContext(Dispatchers.Default) {
                                        NativeBridge.safeGridEval(title, newRows)
                                    }
                                    showMsg("Added row ${newRows.size}")
                                }
                            }
                        }
                        SuiteApp.LibPDF -> {
                            FmtPillChip("Open PDF", false) { openPdfLauncher.launch(arrayOf("application/pdf")) }
                            if (pdfBytes != null && pdfPageCount > 1) {
                                FmtPillChip("◀ Prev", false) {
                                    pdfBytes?.let { b ->
                                        if (pdfPageIndex > 0) loadPdfPage(b, pdfPageIndex - 1)
                                    }
                                }
                                FmtPillChip("Next ▶", false) {
                                    pdfBytes?.let { b ->
                                        if (pdfPageIndex + 1 < pdfPageCount) loadPdfPage(b, pdfPageIndex + 1)
                                    }
                                }
                            }
                            FmtPillChip("Highlight", pdfHighlight) { pdfHighlight = !pdfHighlight }
                        }
                        SuiteApp.LibFig -> {
                            FmtPillChip("Open .fig", false) { openFigLauncher.launch(arrayOf("*/*")) }
                            listOf("Move", "Frame", "Pen", "Text").forEach { tool ->
                                FmtPillChip(tool, figTool == tool) { figTool = tool }
                            }
                        }
                    }
                }
            }
        }

        // 84dp Bottom Gradient Feather
        Box(
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .fillMaxWidth()
                .height(84.dp)
                .background(
                    Brush.verticalGradient(
                        listOf(Color.Transparent, canvasBg.copy(alpha = 0.96f)),
                    ),
                ),
        )

        // LOCKED PERSISTENT ZERO-SUM 3-CAPSULE MORPHING BOTTOM BAR (324dp rail, 52dp height)
        MorphingZeroSumDock(
            route = route,
            activeApp = activeApp,
            rootTab = rootTab,
            isScrolled = isRootScrolled,
            backProgress = backProgress,
            searchQuery = searchQuery,
            onSearchChange = { searchQuery = it },
            onSelectTab = { rootTab = it },
            onLeftClick = {
                route = DockRoute.Root
                searchQuery = ""
            },
            onRightClick = {
                when (route) {
                    DockRoute.Root -> route = DockRoute.Search
                    DockRoute.Search -> searchQuery = ""
                    DockRoute.Inspector -> {
                        menuOpen = !menuOpen
                        subMenuOpen = false
                    }
                    DockRoute.Settings -> Unit
                }
            },
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .navigationBarsPadding()
                .padding(bottom = 10.dp),
        )

        // Floating Context Menu + Layered Card-Elevation Submenu
        if (menuOpen) {
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .clickable {
                        menuOpen = false
                        subMenuOpen = false
                    },
            )
            Box(
                modifier = Modifier
                    .align(Alignment.TopEnd)
                    .statusBarsPadding()
                    .padding(top = 58.dp, end = 14.dp)
                    .width(224.dp),
            ) {
                // Parent floating card (stays mounted & dimmed at 0.42f when submenu elevates)
                Surface(
                    shape = RoundedCornerShape(22.dp),
                    color = MaterialTheme.colorScheme.surface,
                    shadowElevation = 12.dp,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
                    modifier = Modifier
                        .fillMaxWidth()
                        .alpha(if (subMenuOpen) 0.42f else 1f),
                ) {
                    Column(modifier = Modifier.padding(6.dp)) {
                        Text(
                            text = activeApp.label,
                            style = MaterialTheme.typography.labelSmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.padding(horizontal = 12.dp, vertical = 6.dp),
                        )
                        MenuActionRow("Switch Suite App", trailing = Icons.Rounded.ChevronRight) {
                            subMenuOpen = true
                        }
                        MenuActionRow("Open PDF…") {
                            menuOpen = false
                            openPdfLauncher.launch(arrayOf("application/pdf"))
                        }
                        MenuActionRow("Export Strict PDF") {
                            menuOpen = false
                            showMsg("Exported PDF")
                        }
                        MenuActionRow("Settings", trailing = Icons.Rounded.Settings) {
                            menuOpen = false
                            subMenuOpen = false
                            route = DockRoute.Settings
                        }
                    }
                }

                // Secondary Elevated Submenu Card directly over parent row
                if (subMenuOpen) {
                    Surface(
                        shape = RoundedCornerShape(22.dp),
                        color = MaterialTheme.colorScheme.surface,
                        shadowElevation = 20.dp,
                        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
                        modifier = Modifier
                            .padding(top = 28.dp)
                            .fillMaxWidth(),
                    ) {
                        Column(modifier = Modifier.padding(6.dp)) {
                            MenuActionRow("Switch Suite App", trailing = Icons.Rounded.ExpandMore, bold = true) {
                                subMenuOpen = false
                            }
                            SuiteApp.entries.forEach { app ->
                                MenuActionRow(
                                    label = app.label,
                                    bold = app == activeApp,
                                ) {
                                    onSelectApp(app)
                                    rootTab = 0
                                    route = DockRoute.Root
                                    menuOpen = false
                                    subMenuOpen = false
                                }
                            }
                        }
                    }
                }
            }
        }

        SnackbarHost(
            hostState = snackbar,
            modifier = Modifier
                .align(Alignment.TopCenter)
                .statusBarsPadding()
                .padding(top = 56.dp),
        )
    }
}

@Composable
private fun FloatingPillCircle(onClick: () -> Unit, content: @Composable () -> Unit) {
    Surface(
        shape = CircleShape,
        color = MaterialTheme.colorScheme.surface.copy(alpha = 0.94f),
        shadowElevation = 8.dp,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
        modifier = Modifier
            .size(44.dp)
            .clickable(onClick = onClick),
    ) {
        Box(contentAlignment = Alignment.Center) { content() }
    }
}

@Composable
private fun FmtPillChip(label: String, selected: Boolean, onClick: () -> Unit) {
    Box(
        modifier = Modifier
            .height(30.dp)
            .clip(CircleShape)
            .background(if (selected) MaterialTheme.colorScheme.primaryContainer else Color.Transparent)
            .clickable(onClick = onClick)
            .padding(horizontal = 10.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelMedium,
            fontWeight = FontWeight.Bold,
            color = if (selected) MaterialTheme.colorScheme.onPrimaryContainer else MaterialTheme.colorScheme.onSurface,
        )
    }
}

@Composable
private fun MenuActionRow(
    label: String,
    trailing: ImageVector? = null,
    bold: Boolean = false,
    onClick: () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .height(44.dp)
            .clip(RoundedCornerShape(14.dp))
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.bodyMedium,
            fontWeight = if (bold) FontWeight.SemiBold else FontWeight.Medium,
        )
        if (trailing != null) {
            Icon(trailing, contentDescription = null, modifier = Modifier.size(18.dp))
        }
    }
}

@Composable
private fun MorphingZeroSumDock(
    route: DockRoute,
    activeApp: SuiteApp,
    rootTab: Int,
    isScrolled: Boolean,
    backProgress: Float,
    searchQuery: String,
    onSearchChange: (String) -> Unit,
    onSelectTab: (Int) -> Unit,
    onLeftClick: () -> Unit,
    onRightClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val target = if (route != DockRoute.Root && backProgress > 0f) {
        lerpDockSpec(dockSpecFor(route), dockSpecFor(DockRoute.Root), backProgress)
    } else {
        dockSpecFor(route)
    }
    val dockSpring = spring<Float>(dampingRatio = 0.95f, stiffness = 920f)
    val leftW by animateFloatAsState(target.leftW, if (backProgress > 0f) spring(stiffness = 10000f) else dockSpring, label = "lw")
    val leftGap by animateFloatAsState(target.leftGap, if (backProgress > 0f) spring(stiffness = 10000f) else dockSpring, label = "lg")
    val centerW by animateFloatAsState(target.centerW, if (backProgress > 0f) spring(stiffness = 10000f) else dockSpring, label = "cw")
    val rightGap by animateFloatAsState(target.rightGap, if (backProgress > 0f) spring(stiffness = 10000f) else dockSpring, label = "rg")
    val rightW by animateFloatAsState(target.rightW, if (backProgress > 0f) spring(stiffness = 10000f) else dockSpring, label = "rw")
    val morphM by animateFloatAsState(target.leftIconMorph, if (backProgress > 0f) spring(stiffness = 10000f) else dockSpring, label = "lm")

    // Safari-style 0.84x scroll shrink keeping full labels
    val scrollScale by animateFloatAsState(if (isScrolled) 0.84f else 1f, dockSpring, label = "sc")
    val scrollY by animateDpAsState(if (isScrolled) 4.dp else 0.dp, spring(dampingRatio = 0.95f, stiffness = 920f), label = "sy")

    val opTabs by animateFloatAsState(if (route == DockRoute.Root) 1f else 0f, dockSpring, label = "opT")
    val opSearch by animateFloatAsState(if (route == DockRoute.Search) 1f else 0f, dockSpring, label = "opS")
    val opTitle by animateFloatAsState(if (route == DockRoute.Inspector || route == DockRoute.Settings) 1f else 0f, dockSpring, label = "opH")

    BoxWithConstraints(modifier = modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
        val fitScale = min(1f, (maxWidth.value - 22f) / 324f)
        val combinedScale = fitScale * scrollScale

        Row(
            modifier = Modifier
                .width(324.dp)
                .height(52.dp)
                .graphicsLayer {
                    scaleX = combinedScale
                    scaleY = combinedScale
                    translationY = scrollY.toPx()
                },
            verticalAlignment = Alignment.CenterVertically,
        ) {
            // capLeft (Back arrow <-> Close X morph)
            Surface(
                shape = CircleShape,
                color = MaterialTheme.colorScheme.surface.copy(alpha = 0.95f),
                shadowElevation = if (leftW >= 4f) 10.dp else 0.dp,
                border = if (leftW >= 4f) BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant) else null,
                modifier = Modifier
                    .width(leftW.coerceAtLeast(0f).dp)
                    .height(52.dp)
                    .alpha(min(1f, leftW / 22f))
                    .clickable(enabled = leftW > 20f, onClick = onLeftClick),
            ) {
                val ink = MaterialTheme.colorScheme.onSurface
                Box(contentAlignment = Alignment.Center) {
                    Canvas(modifier = Modifier.size(24.dp)) {
                        val s = size.width / 24f
                        val sw = 2.2.dp.toPx()
                        drawLine(
                            color = ink,
                            start = Offset(lerpF(19f, 18f, morphM) * s, lerpF(12f, 6f, morphM) * s),
                            end = Offset(lerpF(5f, 6f, morphM) * s, lerpF(12f, 18f, morphM) * s),
                            strokeWidth = sw,
                            cap = StrokeCap.Round,
                        )
                        drawLine(
                            color = ink,
                            start = Offset(lerpF(12f, 6f, morphM) * s, lerpF(5f, 6f, morphM) * s),
                            end = Offset(lerpF(5f, 18f, morphM) * s, lerpF(12f, 18f, morphM) * s),
                            strokeWidth = sw,
                            cap = StrokeCap.Round,
                        )
                        val a3 = (1f - morphM * 2.4f).coerceAtLeast(0f)
                        if (a3 > 0.01f) {
                            drawLine(
                                color = ink.copy(alpha = a3),
                                start = Offset(12f * s, 19f * s),
                                end = Offset(5f * s, 12f * s),
                                strokeWidth = sw,
                                cap = StrokeCap.Round,
                            )
                        }
                    }
                }
            }

            Spacer(Modifier.width(leftGap.coerceAtLeast(0f).dp))

            // capCenter (cross-fades Tabs / Search / Bottom-Docked Panel Heading)
            Surface(
                shape = CircleShape,
                color = MaterialTheme.colorScheme.surface.copy(alpha = 0.95f),
                shadowElevation = 10.dp,
                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
                modifier = Modifier
                    .width(centerW.coerceAtLeast(0f).dp)
                    .height(52.dp),
            ) {
                Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                    if (opTabs > 0.02f) {
                        Row(
                            modifier = Modifier
                                .fillMaxSize()
                                .alpha(opTabs)
                                .padding(4.dp),
                            horizontalArrangement = Arrangement.spacedBy(4.dp),
                        ) {
                            listOf(activeApp.tabs.first, activeApp.tabs.second).forEachIndexed { idx, title ->
                                val active = rootTab == idx
                                Box(
                                    modifier = Modifier
                                        .weight(1f)
                                        .fillMaxHeight()
                                        .clip(CircleShape)
                                        .background(if (active) MaterialTheme.colorScheme.primaryContainer else Color.Transparent)
                                        .clickable { onSelectTab(idx) },
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Text(
                                        text = title,
                                        style = MaterialTheme.typography.labelLarge,
                                        fontWeight = if (active) FontWeight.Bold else FontWeight.Medium,
                                        color = if (active) MaterialTheme.colorScheme.onPrimaryContainer else MaterialTheme.colorScheme.onSurfaceVariant,
                                        maxLines = 1,
                                    )
                                }
                            }
                        }
                    }

                    if (opSearch > 0.02f) {
                        BasicTextField(
                            value = searchQuery,
                            onValueChange = onSearchChange,
                            singleLine = true,
                            cursorBrush = SolidColor(MaterialTheme.colorScheme.primary),
                            textStyle = TextStyle(
                                color = MaterialTheme.colorScheme.onSurface,
                                fontSize = 14.sp,
                            ),
                            decorationBox = { inner ->
                                Box(
                                    modifier = Modifier
                                        .fillMaxSize()
                                        .alpha(opSearch)
                                        .padding(horizontal = 16.dp),
                                    contentAlignment = Alignment.CenterStart,
                                ) {
                                    if (searchQuery.isEmpty()) {
                                        Text(
                                            "Search commands…",
                                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                                            fontSize = 14.sp,
                                        )
                                    }
                                    inner()
                                }
                            },
                        )
                    }

                    if (opTitle > 0.02f) {
                        Text(
                            text = if (route == DockRoute.Settings) "Settings" else activeApp.inspectorTitle,
                            style = MaterialTheme.typography.titleSmall,
                            fontWeight = FontWeight.Bold,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier
                                .alpha(opTitle)
                                .padding(horizontal = 14.dp),
                        )
                    }
                }
            }

            Spacer(Modifier.width(rightGap.coerceAtLeast(0f).dp))

            // capRight (Search / Clear / More)
            Surface(
                shape = CircleShape,
                color = MaterialTheme.colorScheme.surface.copy(alpha = 0.95f),
                shadowElevation = if (rightW >= 4f) 10.dp else 0.dp,
                border = if (rightW >= 4f) BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant) else null,
                modifier = Modifier
                    .width(rightW.coerceAtLeast(0f).dp)
                    .height(52.dp)
                    .alpha(min(1f, rightW / 22f))
                    .clickable(enabled = rightW > 20f, onClick = onRightClick),
            ) {
                Box(contentAlignment = Alignment.Center) {
                    val (icon, rightDesc) = when (route) {
                        DockRoute.Root -> Icons.Rounded.Search to "Search commands"
                        DockRoute.Search -> Icons.Rounded.Close to "Close search"
                        DockRoute.Inspector, DockRoute.Settings -> Icons.Rounded.MoreVert to "More options"
                    }
                    Icon(icon, contentDescription = rightDesc)
                }
            }
        }
    }
}

@Composable
private fun RootWorkspaceContent(
    activeApp: SuiteApp,
    wordTitle: String,
    wordField: TextFieldValue,
    wordPreview: Boolean,
    onToggleWordPreview: () -> Unit,
    onWordFieldChange: (TextFieldValue) -> Unit,
    onOpenDocx: () -> Unit,
    onSaveDocx: () -> Unit,
    onExportWordPdf: () -> Unit,
    docsBold: Boolean,
    docsItalic: Boolean,
    docsCenter: Boolean,
    gridState: GridState,
    gridRow: Int,
    gridCol: Int,
    gridFormulaInput: String,
    onGridFormulaChange: (String) -> Unit,
    onApplyGridFormula: () -> Unit,
    onSelectGridCell: (Int, Int) -> Unit,
    onOpenGrid: () -> Unit,
    onSaveGrid: () -> Unit,
    pdfHighlight: Boolean,
    pdfBitmap: ImageBitmap?,
    pdfPageIndex: Int,
    pdfPageCount: Int,
    onOpenPdf: () -> Unit,
    figTool: String,
    figScene: FigSceneState,
    figBitmap: ImageBitmap?,
    figSel: Int,
    onSelectFigNode: (Int) -> Unit,
    onOpenFig: () -> Unit,
    zoom: Float,
    onZoomChange: (Float) -> Unit,
    scrollState: androidx.compose.foundation.ScrollState,
) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(scrollState)
            .pointerInput(Unit) {
                detectTransformGestures { _, _, z, _ ->
                    onZoomChange((zoom * z).coerceIn(0.75f, 2.5f))
                }
            }
            .statusBarsPadding()
            .padding(top = 64.dp, start = 14.dp, end = 14.dp, bottom = 140.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        when (activeApp) {
            SuiteApp.LibWord -> {
                val stats by produceState(
                    initialValue = WordDocStats(0, wordField.text.length, 0, 0),
                    key1 = wordField.text,
                ) {
                    value = withContext(Dispatchers.Default) {
                        NativeBridge.safeWordStats(wordField.text)
                    }
                }
                val headings = remember(wordField.text) {
                    wordField.text.lines()
                        .filter { it.startsWith("#") }
                        .map { it.trimStart('#', ' ') }
                        .filter { it.isNotEmpty() }
                }
                Surface(
                    shape = RoundedCornerShape(20.dp),
                    color = MaterialTheme.colorScheme.surface,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Column(modifier = Modifier.padding(18.dp)) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    text = wordTitle,
                                    style = MaterialTheme.typography.titleMedium,
                                    fontWeight = FontWeight.Bold,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Text(
                                    text = "${stats.words} words · ${stats.paragraphs} paragraphs · OOXML",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                            Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                                FmtPillChip(if (wordPreview) "Edit" else "Rich", wordPreview, onToggleWordPreview)
                                FmtPillChip("Open", false, onOpenDocx)
                                FmtPillChip("Save", true, onSaveDocx)
                                FmtPillChip("PDF", false, onExportWordPdf)
                            }
                        }
                        if (headings.isNotEmpty()) {
                            Spacer(Modifier.height(10.dp))
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .horizontalScroll(rememberScrollState()),
                                horizontalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
                                headings.take(5).forEach { h ->
                                    Surface(
                                        shape = CircleShape,
                                        color = MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.55f),
                                    ) {
                                        Text(
                                            text = h,
                                            style = MaterialTheme.typography.labelSmall,
                                            color = MaterialTheme.colorScheme.onPrimaryContainer,
                                            maxLines = 1,
                                            modifier = Modifier.padding(horizontal = 10.dp, vertical = 4.dp),
                                        )
                                    }
                                }
                            }
                        }
                        Spacer(Modifier.height(14.dp))
                        if (wordPreview) {
                            val rich = remember(wordField.text, zoom) {
                                buildRichWordAnnotatedString(wordField.text, zoom)
                            }
                            Text(
                                text = rich,
                                textAlign = if (docsCenter) TextAlign.Center else TextAlign.Start,
                                modifier = Modifier.fillMaxWidth(),
                            )
                        } else {
                            BasicTextField(
                                value = wordField,
                                onValueChange = onWordFieldChange,
                                textStyle = TextStyle(
                                    color = MaterialTheme.colorScheme.onSurface,
                                    fontSize = (15f * zoom).sp,
                                    lineHeight = (22f * zoom).sp,
                                    fontWeight = if (docsBold) FontWeight.Bold else FontWeight.Normal,
                                    fontStyle = if (docsItalic) FontStyle.Italic else FontStyle.Normal,
                                    textAlign = if (docsCenter) TextAlign.Center else TextAlign.Start,
                                ),
                                cursorBrush = SolidColor(MaterialTheme.colorScheme.primary),
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .height(420.dp),
                            )
                        }
                    }
                }
            }

            SuiteApp.LibGrid -> {
                val activeRef = "${'A' + gridCol}${gridRow + 1}"
                Surface(
                    shape = RoundedCornerShape(16.dp),
                    color = MaterialTheme.colorScheme.surface,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Text(
                                text = "${gridState.title} · Calc Engine",
                                style = MaterialTheme.typography.labelMedium,
                                fontWeight = FontWeight.Bold,
                                color = MaterialTheme.colorScheme.primary,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                                modifier = Modifier.weight(1f),
                            )
                            Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                                FmtPillChip("Open", false, onOpenGrid)
                                FmtPillChip("Save", true, onSaveGrid)
                            }
                        }
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            Text(
                                text = activeRef,
                                fontFamily = FontFamily.Monospace,
                                fontWeight = FontWeight.Bold,
                                color = MaterialTheme.colorScheme.primary,
                            )
                            BasicTextField(
                                value = gridFormulaInput,
                                onValueChange = onGridFormulaChange,
                                singleLine = true,
                                textStyle = TextStyle(
                                    color = MaterialTheme.colorScheme.onSurface,
                                    fontFamily = FontFamily.Monospace,
                                    fontSize = 14.sp,
                                ),
                                cursorBrush = SolidColor(MaterialTheme.colorScheme.primary),
                                modifier = Modifier
                                    .weight(1f)
                                    .clip(RoundedCornerShape(10.dp))
                                    .background(MaterialTheme.colorScheme.surfaceContainer)
                                    .padding(horizontal = 10.dp, vertical = 8.dp),
                            )
                            FmtPillChip("Apply", true, onApplyGridFormula)
                        }
                    }
                }
                Surface(
                    shape = RoundedCornerShape(18.dp),
                    color = MaterialTheme.colorScheme.surface,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    LazyColumn(
                        modifier = Modifier
                            .fillMaxWidth()
                            .heightIn(max = 520.dp)
                            .horizontalScroll(rememberScrollState()),
                    ) {
                        itemsIndexed(
                            items = gridState.evaluated,
                            key = { rIdx, _ -> rIdx },
                        ) { rIdx, cols ->
                            Row {
                                cols.forEachIndexed { cIdx, evalText ->
                                    val sel = rIdx == gridRow && cIdx == gridCol
                                    val isFormula = gridState.rows.getOrNull(rIdx)?.getOrNull(cIdx)?.startsWith("=") == true
                                    Box(
                                        modifier = Modifier
                                            .width(96.dp)
                                            .background(
                                                when {
                                                    sel -> MaterialTheme.colorScheme.primaryContainer
                                                    rIdx == 0 -> MaterialTheme.colorScheme.surfaceContainer
                                                    else -> Color.Transparent
                                                },
                                            )
                                            .border(
                                                if (sel) 2.dp else 0.5.dp,
                                                if (sel) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.outlineVariant,
                                            )
                                            .clickable { onSelectGridCell(rIdx, cIdx) }
                                            .padding(horizontal = 8.dp, vertical = 10.dp),
                                    ) {
                                        Text(
                                            text = evalText,
                                            style = MaterialTheme.typography.bodySmall,
                                            fontWeight = if (rIdx == 0 || isFormula || sel) FontWeight.Bold else FontWeight.Normal,
                                            color = if (isFormula) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface,
                                            maxLines = 1,
                                            overflow = TextOverflow.Ellipsis,
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            }

            SuiteApp.LibPDF -> {
                if (pdfBitmap != null) {
                    Surface(
                        shape = RoundedCornerShape(14.dp),
                        color = Color.White,
                        shadowElevation = 6.dp,
                        modifier = Modifier
                            .fillMaxWidth()
                            .graphicsLayer(scaleX = zoom, scaleY = zoom),
                    ) {
                        Image(
                            bitmap = pdfBitmap,
                            contentDescription = "Rendered PDF Page ${pdfPageIndex + 1} of $pdfPageCount",
                            contentScale = ContentScale.FillWidth,
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                } else {
                    Surface(
                        shape = RoundedCornerShape(18.dp),
                        color = MaterialTheme.colorScheme.surface,
                        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
                        modifier = Modifier
                            .fillMaxWidth()
                            .clickable(onClick = onOpenPdf),
                    ) {
                        Column(modifier = Modifier.padding(22.dp)) {
                            Text(
                                text = "Tap to Open a Real PDF",
                                style = MaterialTheme.typography.titleMedium,
                                fontWeight = FontWeight.Bold,
                                color = MaterialTheme.colorScheme.primary,
                            )
                            Spacer(Modifier.height(6.dp))
                            Text(
                                text = "Rendered natively in pure Rust (hayro 0.7) via libcraft_core.so. Pinch to zoom and switch pages from the Annotate pill.",
                                style = MaterialTheme.typography.bodyMedium,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                }
            }

            SuiteApp.LibFig -> {
                val activeNode = figScene.nodes.getOrNull(figSel)
                Surface(
                    shape = RoundedCornerShape(18.dp),
                    color = MaterialTheme.colorScheme.surface,
                    border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    text = figScene.title,
                                    style = MaterialTheme.typography.titleSmall,
                                    fontWeight = FontWeight.Bold,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Text(
                                    text = "${figScene.pageName} · tiny-skia · Tool: $figTool",
                                    style = MaterialTheme.typography.labelSmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                            FmtPillChip("Open .fig", true, onOpenFig)
                        }
                        if (figBitmap != null) {
                            Surface(
                                shape = RoundedCornerShape(14.dp),
                                color = Color.White,
                                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .graphicsLayer(scaleX = zoom, scaleY = zoom),
                            ) {
                                Image(
                                    bitmap = figBitmap,
                                    contentDescription = "${figScene.title} artboard",
                                    contentScale = ContentScale.FillWidth,
                                    modifier = Modifier.fillMaxWidth(),
                                )
                            }
                        }
                        if (activeNode != null) {
                            Text(
                                text = "${activeNode.name} (${activeNode.kind}) · X:${activeNode.x.toInt()} Y:${activeNode.y.toInt()} · ${activeNode.width.toInt()}×${activeNode.height.toInt()} · R:${activeNode.cornerRadius.toInt()} · ${activeNode.fillHex}",
                                style = MaterialTheme.typography.labelSmall,
                                fontFamily = FontFamily.Monospace,
                                color = MaterialTheme.colorScheme.primary,
                            )
                        }
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .horizontalScroll(rememberScrollState()),
                            horizontalArrangement = Arrangement.spacedBy(6.dp),
                        ) {
                            figScene.nodes.forEachIndexed { idx, node ->
                                FmtPillChip(node.name, figSel == idx) { onSelectFigNode(idx) }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun SearchCommandsScreen(
    activeApp: SuiteApp,
    query: String,
    onExecute: (String) -> Unit,
) {
    val all = remember(activeApp) {
        listOf(
            "file.save" to "Save Document",
            "file.exportPdf" to "Export Strict PDF",
            "format.bold" to "Toggle Bold",
            "insert.table" to "Insert Table / Grid",
            "tools.ocr" to "Run OCR",
            "formula.sum" to "Insert =SUM()",
            "layout.auto" to "Add Auto Layout",
        )
    }
    val filtered = all.filter { query.isBlank() || it.first.contains(query, true) || it.second.contains(query, true) }
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .statusBarsPadding()
            .padding(top = 64.dp, start = 14.dp, end = 14.dp, bottom = 100.dp),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Text(
            text = "${activeApp.label} Command Search",
            style = MaterialTheme.typography.labelLarge,
            color = MaterialTheme.colorScheme.primary,
            modifier = Modifier
                .padding(horizontal = 6.dp, vertical = 4.dp)
                .semantics { heading() },
        )
        filtered.forEach { (id, title) ->
            Surface(
                shape = RoundedCornerShape(16.dp),
                color = MaterialTheme.colorScheme.surface,
                modifier = Modifier
                    .fillMaxWidth()
                    .clickable { onExecute(id) },
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 13.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(title, fontWeight = FontWeight.Medium)
                    Text(id, fontFamily = FontFamily.Monospace, style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.primary)
                }
            }
        }
    }
}

@Composable
private fun InspectorSubScreen(
    activeApp: SuiteApp,
    onSelectAction: (String) -> Unit,
) {
    val items = listOf(
        "Typography & Style" to "Roboto / Adwaita Sans · 14sp",
        "Paragraph & Spacing" to "1.4× · Left Aligned",
        "Insert Object / Table" to "Native Engine Command",
        "Export & Share" to "Strict PDF / OOXML / PNG",
    )
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .statusBarsPadding()
            .padding(top = 20.dp, start = 14.dp, end = 14.dp, bottom = 100.dp),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Text(
            text = "${activeApp.label} Options",
            style = MaterialTheme.typography.labelLarge,
            color = MaterialTheme.colorScheme.primary,
            modifier = Modifier
                .padding(horizontal = 6.dp, vertical = 4.dp)
                .semantics { heading() },
        )
        items.forEach { (title, sub) ->
            Surface(
                shape = RoundedCornerShape(18.dp),
                color = MaterialTheme.colorScheme.surface,
                modifier = Modifier
                    .fillMaxWidth()
                    .clickable { onSelectAction(title) },
            ) {
                Column(modifier = Modifier.padding(horizontal = 16.dp, vertical = 13.dp)) {
                    Text(title, fontWeight = FontWeight.SemiBold)
                    Text(sub, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
        }
    }
}

@Composable
private fun SettingsSubScreen(
    activeApp: SuiteApp,
    onSelectApp: (SuiteApp) -> Unit,
) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .statusBarsPadding()
            .padding(top = 20.dp, start = 14.dp, end = 14.dp, bottom = 100.dp),
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        val engineInfo = remember { NativeBridge.safeEngineVersion() }
        Text(
            text = "Switch LibCraft App",
            style = MaterialTheme.typography.labelLarge,
            color = MaterialTheme.colorScheme.primary,
            modifier = Modifier
                .padding(horizontal = 6.dp, vertical = 4.dp)
                .semantics { heading() },
        )
        SuiteApp.entries.forEach { app ->
            Surface(
                shape = RoundedCornerShape(18.dp),
                color = if (app == activeApp) MaterialTheme.colorScheme.primaryContainer else MaterialTheme.colorScheme.surface,
                modifier = Modifier
                    .fillMaxWidth()
                    .clickable { onSelectApp(app) },
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 14.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column {
                        Text(app.label, fontWeight = FontWeight.SemiBold)
                        Text(app.docTitle, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    if (app == activeApp) {
                        Icon(Icons.Rounded.Check, contentDescription = "Active")
                    }
                }
            }
        }
        Text(
            text = "About Engine",
            style = MaterialTheme.typography.labelLarge,
            color = MaterialTheme.colorScheme.primary,
            modifier = Modifier
                .padding(start = 6.dp, end = 6.dp, top = 12.dp, bottom = 4.dp)
                .semantics { heading() },
        )
        Surface(
            shape = RoundedCornerShape(18.dp),
            color = MaterialTheme.colorScheme.surface,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Text(
                text = engineInfo,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.padding(horizontal = 16.dp, vertical = 13.dp),
            )
        }
    }
}

private fun wrapSelection(tfv: TextFieldValue, prefix: String, suffix: String): TextFieldValue {
    val start = tfv.selection.min.coerceIn(0, tfv.text.length)
    val end = tfv.selection.max.coerceIn(0, tfv.text.length)
    val before = tfv.text.substring(0, start)
    val selected = tfv.text.substring(start, end)
    val after = tfv.text.substring(end)
    val replacement = if (selected.isEmpty()) "${prefix}text${suffix}" else "$prefix$selected$suffix"
    val newText = before + replacement + after
    val newCursor = start + replacement.length
    return TextFieldValue(text = newText, selection = TextRange(newCursor))
}

private fun buildRichWordAnnotatedString(src: String, zoom: Float): AnnotatedString = buildAnnotatedString {
    val lines = src.lines()
    lines.forEachIndexed { idx, raw ->
        if (idx > 0) append('\n')
        val (style, body) = when {
            raw.startsWith("#### ") -> SpanStyle(fontWeight = FontWeight.SemiBold, fontSize = (16f * zoom).sp) to raw.removePrefix("#### ")
            raw.startsWith("### ") -> SpanStyle(fontWeight = FontWeight.Bold, fontSize = (17f * zoom).sp) to raw.removePrefix("### ")
            raw.startsWith("## ") -> SpanStyle(fontWeight = FontWeight.Bold, fontSize = (20f * zoom).sp) to raw.removePrefix("## ")
            raw.startsWith("# ") -> SpanStyle(fontWeight = FontWeight.Bold, fontSize = (24f * zoom).sp) to raw.removePrefix("# ")
            raw.startsWith("- ") -> SpanStyle(fontSize = (15f * zoom).sp) to "• " + raw.removePrefix("- ")
            else -> SpanStyle(fontSize = (15f * zoom).sp) to raw
        }
        withStyle(style) {
            var i = 0
            var bold = false
            var italic = false
            var underline = false
            val buf = StringBuilder()
            fun flush() {
                if (buf.isNotEmpty()) {
                    withStyle(
                        SpanStyle(
                            fontWeight = if (bold) FontWeight.Bold else null,
                            fontStyle = if (italic) FontStyle.Italic else null,
                            textDecoration = if (underline) TextDecoration.Underline else null,
                        ),
                    ) {
                        append(buf.toString())
                    }
                    buf.clear()
                }
            }
            while (i < body.length) {
                when {
                    i + 1 < body.length && body[i] == '*' && body[i + 1] == '*' -> {
                        flush(); bold = !bold; i += 2
                    }
                    i + 1 < body.length && body[i] == '_' && body[i + 1] == '_' -> {
                        flush(); underline = !underline; i += 2
                    }
                    body[i] == '*' -> {
                        flush(); italic = !italic; i += 1
                    }
                    else -> {
                        buf.append(body[i]); i += 1
                    }
                }
            }
            flush()
        }
    }
}
