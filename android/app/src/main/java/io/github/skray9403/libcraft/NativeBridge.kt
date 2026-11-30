package io.github.skray9403.libcraft

object NativeBridge {
    init {
        runCatching { System.loadLibrary("libcraft_core") }
    }

    external fun engineVersion(): String

    fun safeEngineVersion(): String =
        runCatching { engineVersion() }.getOrElse { "libcraft-core (preview)" }
}
