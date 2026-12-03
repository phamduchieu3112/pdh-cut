// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer Abdullah

package app.pdhcut.editor

import android.app.Application
import android.content.Context
import app.pdhcut.editor.api.PdhCutApi
import app.pdhcut.editor.engine.EngineBridge
import app.pdhcut.editor.engine.EngineFactory
import app.pdhcut.editor.export.ExportManager
import app.pdhcut.editor.media.MediaCache
import app.pdhcut.editor.models.ModelStore
import app.pdhcut.editor.ui.settings.AppLanguage
import java.io.File
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob

/** One editor per process: the API, and the export that outlives any screen. */
class PdhCutApplication : Application() {
    override fun attachBaseContext(base: Context) = super.attachBaseContext(AppLanguage.wrap(base))

    /** Work that belongs to the process, not to a screen: an export, a save on the way out. */
    val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)

    private val engine: Result<EngineBridge> by lazy { runCatching { EngineFactory.create(this) } }

    /** Why the engine could not start, or null. A release build shows this and nothing else. */
    val engineFailure: Throwable? get() = engine.exceptionOrNull()

    val api: PdhCutApi by lazy { PdhCutApi(engine.getOrThrow()) }
    val exports: ExportManager by lazy { ExportManager(this, api, scope) }
    val models: ModelStore by lazy { ModelStore(this, api, scope) }
    /** The timeline's filmstrips and waveforms, cached in memory. */
    val media: MediaCache by lazy { MediaCache(api, scope) }

    /**
     * Where new projects are made: "PDH Cut" in the app's folder on shared
     * storage, which the phone's file manager shows, as the Slint app made
     * them; the private files folder on a phone without one.
     */
    val projectsDir: File get() = File(getExternalFilesDir(null) ?: filesDir, "PDH Cut").apply { mkdirs() }

    /** Where picked files are copied: the engine reads paths, not content URIs. */
    val mediaDir: File get() = File(filesDir, "media").apply { mkdirs() }
}

val Context.pdhCut: PdhCutApplication get() = applicationContext as PdhCutApplication
