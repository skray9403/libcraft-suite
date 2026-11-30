package io.github.skray9403.libcraft

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.PredictiveBackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.ArrowBack
import androidx.compose.material.icons.rounded.MoreVert
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.foundation.isSystemInDarkTheme
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch

enum class CraftSuiteApp(val label: String, val subtitle: String, val tabs: List<String>) {
    LibWord("LibWord", "Open Studio Handbook · .docx", listOf("Read", "Format", "Insert", "Inspector")),
    LibPDF("LibPDF", "Architecture_Spec.pdf · hayro", listOf("View", "Annotate", "Pages", "Tools")),
    LibGrid("LibGrid", "Q4_Budget_2026.xlsx · Calc", listOf("Sheet", "Format", "Data", "Pivot")),
    LibFig("LibFig", "Mobile App UI.figcraft · tiny-skia", listOf("Canvas", "Layers", "Design", "Proto")),
}

data class EngineCommand(val id: String, val title: String, val category: String)

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            val dark = isSystemInDarkTheme()
            val ctx = LocalContext.current
            val scheme = if (dark) dynamicDarkColorScheme(ctx) else dynamicLightColorScheme(ctx)
            MaterialTheme(colorScheme = scheme) {
                LibCraftAndroidRoot()
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun LibCraftAndroidRoot() {
    var activeApp by remember { mutableStateOf(CraftSuiteApp.LibWord) }
    var activeTab by remember { mutableIntStateOf(0) }
    var sheetOpen by remember { mutableStateOf(false) }
    var menuOpen by remember { mutableStateOf(false) }
    var query by remember { mutableStateOf("") }
    var backProgress by remember { mutableFloatStateOf(0f) }
    var zoom by remember { mutableFloatStateOf(1f) }

    val scope = rememberCoroutineScope()
    val snackbar = remember { SnackbarHostState() }

    // 1:1 Predictive Back gesture morphing on the root floating dock
    PredictiveBackHandler(enabled = sheetOpen) { progress ->
        try {
            progress.collect { backEvent ->
                backProgress = backEvent.progress
            }
            sheetOpen = false
            activeTab = 0
            backProgress = 0f
        } catch (_: CancellationException) {
            backProgress = 0f
        }
    }

    val commands = remember(activeApp) {
        when (activeApp) {
            CraftSuiteApp.LibWord -> listOf(
                EngineCommand("format.bold", "Toggle Bold", "Format"),
                EngineCommand("format.italic", "Toggle Italic", "Format"),
                EngineCommand("insert.table", "Insert Table", "Insert"),
                EngineCommand("review.trackChanges", "Track Changes", "Review"),
                EngineCommand("file.exportPdf", "Export PDF", "File"),
            )
            CraftSuiteApp.LibPDF -> listOf(
                EngineCommand("annot.highlight", "Highlight Selection", "Annotate"),
                EngineCommand("tools.ocr", "Run OCR", "Workflows"),
                EngineCommand("tools.combine", "Combine PDFs", "Workflows"),
                EngineCommand("tools.redact", "Mark for Redaction", "Security"),
            )
            CraftSuiteApp.LibGrid -> listOf(
                EngineCommand("formula.sum", "Insert =SUM()", "Formulas"),
                EngineCommand("format.currency", "Currency ($)", "Number"),
                EngineCommand("data.sortAsc", "Sort A -> Z", "Data"),
                EngineCommand("pivot.open", "Pivot Table Fields", "Analyze"),
            )
            CraftSuiteApp.LibFig -> listOf(
                EngineCommand("tool.frame", "Frame Tool", "Tools"),
                EngineCommand("tool.pen", "Pen Tool", "Tools"),
                EngineCommand("layout.auto", "Auto Layout", "Design"),
                EngineCommand("present.play", "Play Prototype", "Prototype"),
            )
        }
    }

    Scaffold(
        snackbarHost = { SnackbarHost(snackbar) },
    ) { innerPadding ->
        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(MaterialTheme.colorScheme.surfaceContainerLowest)
                .padding(top = innerPadding.calculateTopPadding())
        ) {
            Column(modifier = Modifier.fillMaxSize()) {
                // Compact Pixel-scale Top Header
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .statusBarsPadding()
                        .padding(horizontal = 16.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = activeApp.label,
                            style = MaterialTheme.typography.titleMedium,
                            fontWeight = FontWeight.Bold,
                        )
                        Text(
                            text = "${activeApp.subtitle} · ${NativeBridge.safeEngineVersion()}",
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    Row {
                        IconButton(onClick = { sheetOpen = true }) {
                            Icon(Icons.Rounded.Search, contentDescription = "Search commands")
                        }
                        Box {
                            IconButton(onClick = { menuOpen = true }) {
                                Icon(Icons.Rounded.MoreVert, contentDescription = "More options")
                            }
                            DropdownMenu(expanded = menuOpen, onDismissRequest = { menuOpen = false }) {
                                CraftSuiteApp.entries.forEach { app ->
                                    DropdownMenuItem(
                                        text = { Text("Switch to ${app.label}") },
                                        onClick = {
                                            activeApp = app
                                            activeTab = 0
                                            menuOpen = false
                                        },
                                    )
                                }
                            }
                        }
                    }
                }

                // Interactive Pinch-to-Zoom Document / Artboard Viewport
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .fillMaxWidth()
                        .pointerInput(Unit) {
                            detectTransformGestures { _, _, zoomChange, _ ->
                                zoom = (zoom * zoomChange).coerceIn(0.6f, 3.0f)
                            }
                        }
                        .padding(horizontal = 16.dp, vertical = 8.dp),
                    contentAlignment = Alignment.TopCenter,
                ) {
                    Surface(
                        shape = RoundedCornerShape(18.dp),
                        tonalElevation = 2.dp,
                        shadowElevation = 4.dp,
                        modifier = Modifier
                            .fillMaxWidth()
                            .graphicsLayer(
                                scaleX = zoom * (1f - backProgress * 0.08f),
                                scaleY = zoom * (1f - backProgress * 0.08f),
                            ),
                    ) {
                        Column(modifier = Modifier.padding(20.dp)) {
                            Text(
                                text = activeApp.label,
                                style = MaterialTheme.typography.headlineSmall,
                                fontWeight = FontWeight.SemiBold,
                            )
                            Spacer(Modifier.height(8.dp))
                            Text(
                                text = "Native Jetpack Compose + Material 3 Expressive surface powered by libcraft-core (${NativeBridge.safeEngineVersion()}). Pinch to zoom or tap Inspector below for all engine commands.",
                                style = MaterialTheme.typography.bodyMedium,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                }
            }

            // Persistent Floating Root-Level Morphing Bottom Dock
            val dockScale by animateFloatAsState(
                targetValue = 1f - (backProgress * 0.12f),
                animationSpec = spring(dampingRatio = 0.76f, stiffness = 420f),
                label = "dockScale",
            )

            Surface(
                shape = RoundedCornerShape(28.dp),
                tonalElevation = 6.dp,
                shadowElevation = 10.dp,
                modifier = Modifier
                    .align(Alignment.BottomCenter)
                    .navigationBarsPadding()
                    .padding(horizontal = 16.dp, vertical = 14.dp)
                    .fillMaxWidth()
                    .graphicsLayer(scaleX = dockScale, scaleY = dockScale),
            ) {
                AnimatedVisibility(visible = !sheetOpen) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(6.dp),
                        horizontalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        activeApp.tabs.forEachIndexed { idx, label ->
                            val selected = activeTab == idx
                            Box(
                                modifier = Modifier
                                    .weight(1f)
                                    .clip(RoundedCornerShape(22.dp))
                                    .background(
                                        if (selected) MaterialTheme.colorScheme.primaryContainer
                                        else MaterialTheme.colorScheme.surface
                                    )
                                    .clickable {
                                        activeTab = idx
                                        if (idx == 3) sheetOpen = true
                                    }
                                    .padding(vertical = 10.dp),
                                contentAlignment = Alignment.Center,
                            ) {
                                Text(
                                    text = label,
                                    style = MaterialTheme.typography.labelMedium,
                                    fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                                    color = if (selected) MaterialTheme.colorScheme.onPrimaryContainer
                                    else MaterialTheme.colorScheme.onSurfaceVariant,
                                    maxLines = 1,
                                )
                            }
                        }
                    }
                }
                AnimatedVisibility(visible = sheetOpen) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 10.dp, vertical = 6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        IconButton(onClick = {
                            sheetOpen = false
                            activeTab = 0
                        }) {
                            Icon(Icons.AutoMirrored.Rounded.ArrowBack, contentDescription = "Back")
                        }
                        Text(
                            text = "${activeApp.label} Commands",
                            style = MaterialTheme.typography.titleSmall,
                            fontWeight = FontWeight.Bold,
                        )
                        FilterChip(
                            selected = true,
                            onClick = {
                                sheetOpen = false
                                activeTab = 0
                            },
                            label = { Text("Done") },
                        )
                    }
                }
            }

            // Swipe-up ModalBottomSheet for Inspector & Full Command Search
            if (sheetOpen) {
                ModalBottomSheet(
                    onDismissRequest = {
                        sheetOpen = false
                        activeTab = 0
                    },
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp, vertical = 8.dp),
                    ) {
                        OutlinedTextField(
                            value = query,
                            onValueChange = { query = it },
                            placeholder = { Text("Search ${activeApp.label} commands…") },
                            singleLine = true,
                            shape = RoundedCornerShape(999.dp),
                            modifier = Modifier.fillMaxWidth(),
                        )
                        Spacer(Modifier.height(12.dp))
                        val filtered = commands.filter {
                            query.isBlank() ||
                                it.title.contains(query, ignoreCase = true) ||
                                it.id.contains(query, ignoreCase = true)
                        }
                        LazyColumn(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                            items(filtered, key = { it.id }) { cmd ->
                                Surface(
                                    shape = RoundedCornerShape(16.dp),
                                    color = MaterialTheme.colorScheme.surfaceContainerHigh,
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .clickable {
                                            sheetOpen = false
                                            activeTab = 0
                                            scope.launch { snackbar.showSnackbar("Ran ${cmd.id}") }
                                        },
                                ) {
                                    Row(
                                        modifier = Modifier.padding(horizontal = 14.dp, vertical = 12.dp),
                                        horizontalArrangement = Arrangement.SpaceBetween,
                                        verticalAlignment = Alignment.CenterVertically,
                                    ) {
                                        Column {
                                            Text(cmd.title, fontWeight = FontWeight.SemiBold)
                                            Text(
                                                cmd.category,
                                                style = MaterialTheme.typography.bodySmall,
                                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                            )
                                        }
                                        Text(
                                            cmd.id,
                                            style = MaterialTheme.typography.labelSmall,
                                            color = MaterialTheme.colorScheme.primary,
                                        )
                                    }
                                }
                            }
                        }
                        Spacer(Modifier.height(24.dp))
                    }
                }
            }
        }
    }
}
