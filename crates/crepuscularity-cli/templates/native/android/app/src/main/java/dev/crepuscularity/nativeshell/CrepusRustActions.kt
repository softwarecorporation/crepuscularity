package dev.crepuscularity.nativeshell

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.webkit.MimeTypeMap
import androidx.activity.ComponentActivity
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.floatOrNull
import kotlinx.serialization.json.jsonArray
import org.json.JSONArray
import org.json.JSONObject
import java.io.File

object CrepusStateStore {
    private val json = Json { ignoreUnknownKeys = true }
    private var revision by mutableLongStateOf(0L)

    private data class Draft(val sequence: Long, val value: JsonElement)
    private val drafts = mutableMapOf<String, Draft>()
    private var nextSequence = 0L

    private val jsonNumber = Regex("""-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?""")

    fun snapshotDraft(raw: String): JsonElement {
        val value = json.parseToJsonElement(raw)
        fun validate(value: JsonElement) {
            when (value) {
                is JsonObject -> value.values.forEach(::validate)
                is JsonArray -> value.forEach(::validate)
                is JsonPrimitive -> if (!value.isString && value.content !in listOf("null", "true", "false")) {
                    require(jsonNumber.matches(value.content) && value.content.toDoubleOrNull()?.isFinite() == true) {
                        "invalid or non-finite change number"
                    }
                }
            }
        }
        validate(value)
        return value
    }

    fun beginDraft(path: String, value: JsonElement): Long {
        val sequence = ++nextSequence
        drafts[path] = Draft(sequence, value)
        revision += 1
        return sequence
    }

    fun clearDraft(path: String, sequence: Long) {
        if (drafts[path]?.sequence == sequence) {
            drafts.remove(path)
            revision += 1
        }
    }

    fun draftText(path: String, fallback: () -> String): String {
        revision
        val value = drafts[path]?.value ?: return fallback()
        if (value is JsonPrimitive && value.isString) return value.content
        return text("__crepusDraftValue", "__crepusDraftValue", value)
    }

    fun draftBool(path: String, fallback: () -> Boolean): Boolean {
        revision
        return when (val value = drafts[path]?.value ?: return fallback()) {
            JsonNull -> false
            is JsonPrimitive -> if (value.isString) value.content.isNotEmpty()
                else value.booleanOrNull ?: (value.content.toDoubleOrNull()?.let { it != 0.0 } ?: false)
            is JsonArray -> value.isNotEmpty()
            is JsonObject -> value.isNotEmpty()
        }
    }

    fun draftNumber(path: String, fallback: () -> Float): Float {
        revision
        val draft = drafts[path]?.value ?: return fallback()
        val value = if (draft is JsonPrimitive && draft.isString) {
            number("__crepusDraftValue", "__crepusDraftValue", draft)
        } else {
            (draft as? JsonPrimitive)?.floatOrNull
        }
        return if (value != null && value.isFinite()) value else 0f
    }

    fun applyResult(raw: String) {
        if (CrepusRustActions.storeResultJson(raw)) {
            revision += 1
        }
    }

    fun text(expr: String, scopeName: String? = null, scope: JsonElement? = null): String {
        revision
        return CrepusRustActions.evalText(expr, scopeName, scope?.toString())
    }

    fun bool(expr: String, scopeName: String? = null, scope: JsonElement? = null): Boolean {
        revision
        return CrepusRustActions.evalBool(expr, scopeName, scope?.toString())
    }

    fun number(expr: String, scopeName: String? = null, scope: JsonElement? = null): Float {
        revision
        return CrepusRustActions.evalNumber(expr, scopeName, scope?.toString()).toFloat()
    }

    fun items(expr: String, scopeName: String? = null, scope: JsonElement? = null): List<JsonElement> {
        revision
        val payload = runCatching { json.parseToJsonElement(CrepusRustActions.evalItemsJson(expr, scopeName, scope?.toString())) as? JsonArray }
            .getOrNull()
        return payload?.jsonArray?.toList() ?: emptyList()
    }
}

object CrepusRustActions {
    init {
        System.loadLibrary("crepus_mobile_actions")
    }

    private lateinit var appContext: Context
    private lateinit var activity: ComponentActivity
    private var pendingPickerAction: String? = null
    private var openDocuments: (() -> Unit)? = null

    external fun dispatchAction(action: String): Boolean
    external fun dispatchActionJson(action: String): String
    external fun dispatchAndStoreJson(action: String): String
    external fun dispatchChangeJson(action: String, bind: String, valueJson: String): String
    external fun lastResult(): String
    external fun storeResultJson(json: String): Boolean
    external fun evalText(expr: String, scopeName: String?, scopeJson: String?): String
    external fun evalBool(expr: String, scopeName: String?, scopeJson: String?): Boolean
    external fun evalNumber(expr: String, scopeName: String?, scopeJson: String?): Double
    external fun evalItemsJson(expr: String, scopeName: String?, scopeJson: String?): String
    external fun initAndroid(context: Context)
    external fun lastError(): String
    external fun shutdownAndroid()

    internal fun dispatchQueuedChange(action: String, bind: String, valueJson: String): String =
        runCatching { dispatchChangeJson(action, bind, valueJson) }.getOrElse(::queuedChangeError)

    internal fun queuedChangeError(error: Throwable): String = JsonObject(mapOf(
        "ok" to JsonPrimitive(false),
        "error" to JsonPrimitive(error.message ?: error.toString()),
    )).toString()

    fun install(activity: ComponentActivity) {
        this.activity = activity
        appContext = activity.applicationContext
        initAndroid(appContext)
        val filePicker =
            activity.registerForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { uris ->
                val action = pendingPickerAction ?: return@registerForActivityResult
                pendingPickerAction = null
                emit(filePickerResultJson(action, uris))
            }
        openDocuments = { filePicker.launch(arrayOf("*/*")) }
        CrepusActions.dispatch = { action -> dispatchHostAction(action) ?: dispatchAndStoreJson(action) }
        CrepusActions.resultSink = { result -> CrepusStateStore.applyResult(result) }
    }

    private fun dispatchHostAction(action: String): String? {
        dispatchNamedHostAction(action)?.let { return it }
        val request = runCatching { JSONObject(action) }.getOrNull() ?: return null
        if (request.optString("kind") != "plugin") return null
        val capability = request.optString("capability")
        if (capability == "app" || capability == "device" || capability == "preferences") return null
        val method = request.optString("method")
        val actionName = "$capability.$method"
        return runCatching {
            val value = hostPluginValue(capability, method, request.optJSONObject("payload"))
            JSONObject()
                .put("ok", true)
                .put("action", actionName)
                .put(
                    "value",
                    JSONObject()
                        .put("capability", capability)
                        .put("method", method)
                        .put("value", value),
                ).toString()
        }.getOrElse { error ->
            JSONObject()
                .put("ok", false)
                .put("action", actionName)
                .put("error", error.message ?: error.toString())
                .toString()
        }
    }

    private fun hostPluginValue(capability: String, method: String, payload: JSONObject?): Any =
        when (capability) {
            else -> error("unsupported host capability: $capability")
        }

    private fun dispatchNamedHostAction(action: String): String? =
        when (action) {
            "import_files" -> {
                pendingPickerAction = action
                openDocuments?.invoke() ?: emit(errorJson(action, "file picker unavailable"))
                pendingJson(action)
            }
            else -> null
        }

    private fun emit(result: String) {
        CrepusActions.resultSink(result)
    }

    private fun pendingJson(action: String): String =
        JSONObject()
            .put("ok", true)
            .put("action", action)
            .put("pending", true)
            .toString()

    private fun errorJson(action: String, error: String): String =
        JSONObject()
            .put("ok", false)
            .put("action", action)
            .put("error", error)
            .toString()

    private fun filePickerResultJson(action: String, uris: List<Uri>): String {
        val files =
            uris.mapNotNull { uri ->
                runCatching {
                    val name = queryDisplayName(uri)
                    val mime = appContext.contentResolver.getType(uri) ?: "application/octet-stream"
                    val file = copyToCache(uri, name, mime)
                    JSONObject()
                        .put("name", name)
                        .put("mimeType", mime)
                        .put("bytes", file.length())
                        .put("filePath", file.absolutePath)
                        .put("importSource", "android-document-picker")
                }.getOrNull()
            }
        return JSONObject()
            .put("ok", true)
            .put("action", action)
            .put("value", JSONObject().put("files", files))
            .toString()
    }

    private fun copyToCache(uri: Uri, name: String, mime: String): File {
        val ext = MimeTypeMap.getSingleton().getExtensionFromMimeType(mime)
            ?: name.substringAfterLast('.', "bin")
        val file = File.createTempFile("crepus-media-", ".$ext", appContext.cacheDir)
        appContext.contentResolver.openInputStream(uri)?.use { input ->
            file.outputStream().use { output -> input.copyTo(output) }
        } ?: error("media item unavailable")
        return file
    }

    private fun queryDisplayName(uri: Uri): String {
        appContext.contentResolver.query(uri, arrayOf(android.provider.OpenableColumns.DISPLAY_NAME), null, null, null)
            ?.use { cursor ->
                if (cursor.moveToFirst()) {
                    val index = cursor.getColumnIndex(android.provider.OpenableColumns.DISPLAY_NAME)
                    if (index >= 0) return cursor.getString(index)
                }
            }
        return uri.lastPathSegment ?: "file"
    }
}

object CrepusActionState {
    val lastResult = mutableStateOf("{}")
    val lastError = mutableStateOf<String?>(null)

    fun dispatch(action: String) {
        record(CrepusActions.dispatch(action))
    }

    fun record(result: String) {
        lastResult.value = CrepusRustActions.lastResult()
        lastError.value = CrepusRustActions.lastError().ifBlank { null }
    }
}
