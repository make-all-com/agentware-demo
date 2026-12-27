package com.agentware.agentodo.sdk

import org.json.JSONArray
import org.json.JSONObject
import java.io.BufferedReader
import java.io.InputStreamReader
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder

data class TodoItem(
    val id: String,
    val title: String,
    val description: String?,
    val status: String,
    val priority: String,
    val source: String,
    val tags: List<String>,
    val createdAt: String,
    val updatedAt: String,
    val completedAt: String?,
)

data class TodoSourceBreakdown(
    val human: Int,
    val agent: Int,
    val automation: Int,
)

data class TodoTagBreakdown(
    val tag: String,
    val count: Int,
)

data class TodoStats(
    val total: Int,
    val open: Int,
    val inProgress: Int,
    val done: Int,
    val highPriority: Int,
    val criticalPriority: Int,
    val bySource: TodoSourceBreakdown,
    val topTags: List<TodoTagBreakdown>,
)

data class HealthResponse(
    val service: String,
    val version: String,
    val dataFile: String,
)

data class NewTodoRequest(
    val title: String,
    val description: String? = null,
    val priority: String = "medium",
    val tags: List<String> = emptyList(),
    val source: String = "agent",
)

data class UpdateTodoRequest(
    val title: String? = null,
    val description: String? = null,
    val clearDescription: Boolean? = null,
    val status: String? = null,
    val priority: String? = null,
    val source: String? = null,
    val appendTags: List<String>? = null,
    val replaceTags: List<String>? = null,
)

data class DeleteTodoResponse(
    val deleted: Boolean,
    val id: String,
)

data class ClearCompletedResponse(
    val deleted: Int,
)

data class SeedDemoResponse(
    val changed: Boolean,
    val created: Int,
    val todos: List<TodoItem>,
)

data class TodoListOptions(
    val status: String? = null,
    val tag: String? = null,
    val search: String? = null,
    val source: String? = null,
)

class AgentodoClient(baseUrl: String = "http://127.0.0.1:7331") {
    private val normalizedBaseUrl = normalizeBaseUrl(baseUrl)

    fun health(): HealthResponse {
        val data = request("GET", "/health")
        return HealthResponse(
            service = data.getString("service"),
            version = data.getString("version"),
            dataFile = data.getString("data_file"),
        )
    }

    fun stats(): TodoStats = request("GET", "/stats").toTodoStats()

    fun listTodos(options: TodoListOptions = TodoListOptions()): List<TodoItem> {
        val query = buildList {
            options.status?.takeIf { it.isNotBlank() }?.let { add("status=${it.urlEncode()}") }
            options.tag?.takeIf { it.isNotBlank() }?.let { add("tag=${it.urlEncode()}") }
            options.search?.takeIf { it.isNotBlank() }?.let { add("search=${it.urlEncode()}") }
            options.source?.takeIf { it.isNotBlank() }?.let { add("source=${it.urlEncode()}") }
        }.joinToString("&")

        val path = if (query.isEmpty()) "/todos" else "/todos?$query"
        val data = request("GET", path)
        val items = data as JSONArray
        return buildList(items.length()) {
            repeat(items.length()) { index ->
                add(items.getJSONObject(index).toTodoItem())
            }
        }
    }

    fun getTodo(id: String): TodoItem = request("GET", "/todos/${id.urlEncode()}").toTodoItem()

    fun createTodo(payload: NewTodoRequest): TodoItem {
        val body = JSONObject()
            .put("title", payload.title)
            .put("priority", payload.priority)
            .put("source", payload.source)
            .put("tags", JSONArray(payload.tags))

        payload.description?.trim()?.takeIf { it.isNotEmpty() }?.let { body.put("description", it) }
        return request("POST", "/todos", body.toString()).toTodoItem()
    }

    fun updateTodo(id: String, payload: UpdateTodoRequest): TodoItem {
        val body = JSONObject()
        payload.title?.let { body.put("title", it) }
        payload.description?.let { body.put("description", it) }
        payload.clearDescription?.let { body.put("clear_description", it) }
        payload.status?.let { body.put("status", it) }
        payload.priority?.let { body.put("priority", it) }
        payload.source?.let { body.put("source", it) }
        payload.appendTags?.let { body.put("append_tags", JSONArray(it)) }
        payload.replaceTags?.let { body.put("replace_tags", JSONArray(it)) }
        return request("PATCH", "/todos/${id.urlEncode()}", body.toString()).toTodoItem()
    }

    fun deleteTodo(id: String): DeleteTodoResponse {
        val data = request("DELETE", "/todos/${id.urlEncode()}")
        return DeleteTodoResponse(
            deleted = data.getBoolean("deleted"),
            id = data.getString("id"),
        )
    }

    fun seedDemo(reset: Boolean = false): SeedDemoResponse {
        val data = request("POST", "/demo/seed", JSONObject().put("reset", reset).toString())
        return SeedDemoResponse(
            changed = data.getBoolean("changed"),
            created = data.getInt("created"),
            todos = data.getJSONArray("todos").toTodoList(),
        )
    }

    fun clearCompleted(): ClearCompletedResponse {
        val data = request("DELETE", "/todos/completed")
        return ClearCompletedResponse(deleted = data.getInt("deleted"))
    }

    private fun request(method: String, path: String, body: String? = null): JSONObject {
        val raw = requestAny(method, path, body)
        return raw as JSONObject
    }

    private fun requestAny(method: String, path: String, body: String? = null): Any {
        val connection = (URL("$normalizedBaseUrl$path").openConnection() as HttpURLConnection).apply {
            requestMethod = method
            connectTimeout = 10_000
            readTimeout = 10_000
            setRequestProperty("Accept", "application/json")

            if (body != null) {
                doOutput = true
                setRequestProperty("Content-Type", "application/json")
                outputStream.use { output ->
                    output.write(body.toByteArray())
                }
            }
        }

        val status = connection.responseCode
        val stream = if (status >= 400) connection.errorStream else connection.inputStream
        val payload = stream?.use { input ->
            BufferedReader(InputStreamReader(input)).readText()
        }.orEmpty()

        val decoded = JSONObject(payload)
        if (status >= 400) {
            val message = decoded.optJSONObject("error")?.optString("message")
                ?: payload.ifBlank { "HTTP $status" }
            throw IllegalStateException(message)
        }

        return decoded.get("data")
    }
}

private fun JSONObject.toTodoItem(): TodoItem = TodoItem(
    id = getString("id"),
    title = getString("title"),
    description = if (isNull("description")) null else getString("description"),
    status = getString("status"),
    priority = getString("priority"),
    source = getString("source"),
    tags = getJSONArray("tags").toStringList(),
    createdAt = getString("created_at"),
    updatedAt = getString("updated_at"),
    completedAt = if (isNull("completed_at")) null else getString("completed_at"),
)

private fun JSONObject.toTodoStats(): TodoStats {
    val bySource = getJSONObject("by_source")
    val topTags = getJSONArray("top_tags")
    return TodoStats(
        total = getInt("total"),
        open = getInt("open"),
        inProgress = getInt("in_progress"),
        done = getInt("done"),
        highPriority = getInt("high_priority"),
        criticalPriority = getInt("critical_priority"),
        bySource = TodoSourceBreakdown(
            human = bySource.getInt("human"),
            agent = bySource.getInt("agent"),
            automation = bySource.getInt("automation"),
        ),
        topTags = buildList(topTags.length()) {
            repeat(topTags.length()) { index ->
                val item = topTags.getJSONObject(index)
                add(TodoTagBreakdown(tag = item.getString("tag"), count = item.getInt("count")))
            }
        },
    )
}

private fun JSONArray.toTodoList(): List<TodoItem> = buildList(length()) {
    repeat(length()) { index ->
        add(getJSONObject(index).toTodoItem())
    }
}

private fun JSONArray.toStringList(): List<String> = buildList(length()) {
    repeat(length()) { index ->
        add(getString(index))
    }
}

private fun normalizeBaseUrl(baseUrl: String): String {
    val trimmed = baseUrl.trim().trimEnd('/')
    require(trimmed.isNotEmpty()) { "baseUrl is required" }
    return trimmed
}

private fun String.urlEncode(): String = URLEncoder.encode(this, Charsets.UTF_8.name())
