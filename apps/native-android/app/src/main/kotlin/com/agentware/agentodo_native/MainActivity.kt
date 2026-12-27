package com.agentware.agentodo_native

import android.app.Application
import android.content.Context
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.viewmodel.compose.viewModel
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import java.io.BufferedReader
import java.io.InputStreamReader
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            val model: AgentodoViewModel = viewModel()

            MaterialTheme(
                colorScheme = lightColorScheme(
                    primary = Color(0xFF1F6A4D),
                    secondary = Color(0xFF3F6B5B),
                    tertiary = Color(0xFFC4653B),
                    surface = Color(0xFFFFFCF7),
                    background = Color(0xFFF4EBDD),
                ),
            ) {
                Surface(modifier = Modifier.fillMaxSize()) {
                    AgentodoScreen(model)
                }
            }
        }
    }
}

class AgentodoViewModel(application: Application) : AndroidViewModel(application) {
    companion object {
        private const val PREFS_NAME = "agentodo_native_android"
        private const val BASE_URL_KEY = "base_url"
    }

    private val prefs = application.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

    var baseUrl by mutableStateOf(
        prefs.getString(BASE_URL_KEY, "http://10.0.2.2:7331") ?: "http://10.0.2.2:7331",
    )
    var search by mutableStateOf("")
    var statusFilter by mutableStateOf("all")
    var sourceFilter by mutableStateOf("all")
    var titleInput by mutableStateOf("")
    var descriptionInput by mutableStateOf("")
    var tagsInput by mutableStateOf("")
    var todos by mutableStateOf(emptyList<TodoItem>())
    var stats by mutableStateOf(TodoStats.EMPTY)
    var editingId by mutableStateOf<String?>(null)
    var message by mutableStateOf("Ready")
    var isBusy by mutableStateOf(false)

    init {
        refresh()
    }

    fun refresh() {
        persistBaseUrl()
        runBusy("Refreshed dashboard") {
            reloadDashboard()
        }
    }

    fun submitTodo() {
        val trimmedTitle = titleInput.trim()
        if (trimmedTitle.isEmpty()) {
            message = "Title is required"
            return
        }

        persistBaseUrl()
        val currentEditId = editingId
        runBusy(if (currentEditId == null) "Created todo" else "Saved changes") {
            if (currentEditId == null) {
                AgentodoApi.createTodo(
                    baseUrl = normalizedBaseUrl(),
                    title = trimmedTitle,
                    description = descriptionInput,
                    tags = splitTags(tagsInput),
                )
            } else {
                AgentodoApi.updateTodo(
                    baseUrl = normalizedBaseUrl(),
                    id = currentEditId,
                    title = trimmedTitle,
                    description = descriptionInput,
                    tags = splitTags(tagsInput),
                )
            }
            clearEditor()
            reloadDashboard()
        }
    }

    fun seedDemo() {
        persistBaseUrl()
        runBusy("Seeded demo data") {
            AgentodoApi.seedDemo(normalizedBaseUrl())
            reloadDashboard()
        }
    }

    fun clearCompleted() {
        persistBaseUrl()
        runBusy("Cleared completed todos") {
            AgentodoApi.clearCompleted(normalizedBaseUrl())
            reloadDashboard()
        }
    }

    fun updateStatus(todo: TodoItem, status: String) {
        persistBaseUrl()
        runBusy("Updated status") {
            AgentodoApi.updateStatus(normalizedBaseUrl(), todo.id, status)
            reloadDashboard()
        }
    }

    fun deleteTodo(todo: TodoItem) {
        persistBaseUrl()
        runBusy("Deleted todo") {
            AgentodoApi.deleteTodo(normalizedBaseUrl(), todo.id)
            if (editingId == todo.id) {
                clearEditor()
            }
            reloadDashboard()
        }
    }

    fun beginEdit(todo: TodoItem) {
        editingId = todo.id
        titleInput = todo.title
        descriptionInput = todo.description.orEmpty()
        tagsInput = todo.tags.joinToString(", ")
        message = "Editing ${todo.title}"
    }

    fun cancelEdit() {
        clearEditor()
        message = "Edit canceled"
    }

    private fun persistBaseUrl() {
        val cleaned = normalizedBaseUrl()
        if (cleaned.isNotEmpty()) {
            prefs.edit().putString(BASE_URL_KEY, cleaned).apply()
            baseUrl = cleaned
        }
    }

    private fun normalizedBaseUrl(): String = baseUrl.trim().trimEnd('/')

    private fun splitTags(raw: String): List<String> =
        raw.split(',')
            .map { it.trim() }
            .filter { it.isNotEmpty() }

    private fun clearEditor() {
        editingId = null
        titleInput = ""
        descriptionInput = ""
        tagsInput = ""
    }

    private suspend fun reloadDashboard() {
        val url = normalizedBaseUrl()
        stats = AgentodoApi.fetchStats(url)
        todos = AgentodoApi.fetchTodos(
            baseUrl = url,
            search = search.trim(),
            status = statusFilter,
            source = sourceFilter,
        )
    }

    private fun runBusy(successMessage: String, block: suspend () -> Unit) {
        if (isBusy) {
            return
        }

        viewModelScope.launch {
            isBusy = true
            try {
                block()
                message = successMessage
            } catch (error: Exception) {
                message = error.message ?: "Request failed"
            } finally {
                isBusy = false
            }
        }
    }
}

data class TodoItem(
    val id: String,
    val title: String,
    val description: String?,
    val status: String,
    val priority: String,
    val source: String,
    val tags: List<String>,
)

data class SourceBreakdown(
    val human: Int,
    val agent: Int,
    val automation: Int,
)

data class TagBucket(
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
    val bySource: SourceBreakdown,
    val topTags: List<TagBucket>,
) {
    companion object {
        val EMPTY = TodoStats(
            total = 0,
            open = 0,
            inProgress = 0,
            done = 0,
            highPriority = 0,
            criticalPriority = 0,
            bySource = SourceBreakdown(0, 0, 0),
            topTags = emptyList(),
        )
    }
}

object AgentodoApi {
    suspend fun fetchStats(baseUrl: String): TodoStats = withContext(Dispatchers.IO) {
        val payload = request(baseUrl, "GET", "/stats")
        val data = JSONObject(payload).getJSONObject("data")
        data.toTodoStats()
    }

    suspend fun fetchTodos(
        baseUrl: String,
        search: String,
        status: String,
        source: String,
    ): List<TodoItem> = withContext(Dispatchers.IO) {
        val query = buildList {
            if (search.isNotBlank()) {
                add("search=${search.urlEncode()}")
            }
            if (status != "all") {
                add("status=${status.urlEncode()}")
            }
            if (source != "all") {
                add("source=${source.urlEncode()}")
            }
        }.joinToString("&")

        val path = if (query.isEmpty()) "/todos" else "/todos?$query"
        val payload = request(baseUrl, "GET", path)
        val items = JSONObject(payload).getJSONArray("data")
        buildList(items.length()) {
            repeat(items.length()) { index ->
                add(items.getJSONObject(index).toTodoItem())
            }
        }
    }

    suspend fun createTodo(
        baseUrl: String,
        title: String,
        description: String,
        tags: List<String>,
    ) = withContext(Dispatchers.IO) {
        val body = JSONObject()
            .put("title", title)
            .put("priority", "medium")
            .put("source", "agent")
            .put("tags", JSONArray(tags))

        description.trim().takeIf { it.isNotEmpty() }?.let { body.put("description", it) }
        request(baseUrl, "POST", "/todos", body.toString())
    }

    suspend fun updateTodo(
        baseUrl: String,
        id: String,
        title: String,
        description: String,
        tags: List<String>,
    ) = withContext(Dispatchers.IO) {
        val trimmedDescription = description.trim()
        val body = JSONObject()
            .put("title", title)
            .put("priority", "medium")
            .put("source", "agent")
            .put("clear_description", trimmedDescription.isEmpty())
            .put("replace_tags", JSONArray(tags))

        if (trimmedDescription.isNotEmpty()) {
            body.put("description", trimmedDescription)
        }

        request(baseUrl, "PATCH", "/todos/$id", body.toString())
    }

    suspend fun updateStatus(baseUrl: String, id: String, status: String) = withContext(Dispatchers.IO) {
        request(
            baseUrl = baseUrl,
            method = "PATCH",
            path = "/todos/$id",
            body = JSONObject().put("status", status).toString(),
        )
    }

    suspend fun deleteTodo(baseUrl: String, id: String) = withContext(Dispatchers.IO) {
        request(baseUrl, "DELETE", "/todos/$id")
    }

    suspend fun seedDemo(baseUrl: String) = withContext(Dispatchers.IO) {
        request(
            baseUrl = baseUrl,
            method = "POST",
            path = "/demo/seed",
            body = JSONObject().put("reset", false).toString(),
        )
    }

    suspend fun clearCompleted(baseUrl: String) = withContext(Dispatchers.IO) {
        request(baseUrl, "DELETE", "/todos/completed")
    }

    private fun request(baseUrl: String, method: String, path: String, body: String? = null): String {
        require(baseUrl.isNotBlank()) { "Base URL is required" }

        val url = URL(baseUrl.trimEnd('/') + path)
        val connection = (url.openConnection() as HttpURLConnection).apply {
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

        if (status >= 400) {
            throw IllegalStateException(payload.ifBlank { "HTTP $status" })
        }

        return payload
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
)

private fun JSONObject.toTodoStats(): TodoStats {
    val bySource = getJSONObject("by_source")
    val topTagsJson = getJSONArray("top_tags")
    return TodoStats(
        total = getInt("total"),
        open = getInt("open"),
        inProgress = getInt("in_progress"),
        done = getInt("done"),
        highPriority = getInt("high_priority"),
        criticalPriority = getInt("critical_priority"),
        bySource = SourceBreakdown(
            human = bySource.getInt("human"),
            agent = bySource.getInt("agent"),
            automation = bySource.getInt("automation"),
        ),
        topTags = buildList(topTagsJson.length()) {
            repeat(topTagsJson.length()) { index ->
                val item = topTagsJson.getJSONObject(index)
                add(TagBucket(tag = item.getString("tag"), count = item.getInt("count")))
            }
        },
    )
}

private fun JSONArray.toStringList(): List<String> = buildList(length()) {
    repeat(length()) { index ->
        add(getString(index))
    }
}

private fun String.urlEncode(): String = URLEncoder.encode(this, Charsets.UTF_8.name())

@Composable
fun AgentodoScreen(model: AgentodoViewModel) {
    val scrollState = rememberScrollState()

    Scaffold(
        topBar = {
            TopAppBar(
                title = {
                    Column {
                        Text("Agent To Do Native Android", fontWeight = FontWeight.SemiBold)
                        Text(
                            "Compose demo powered by the local HTTP API",
                            style = MaterialTheme.typography.labelMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                },
            )
        },
        containerColor = MaterialTheme.colorScheme.background,
    ) { innerPadding ->
        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(MaterialTheme.colorScheme.background)
                .padding(innerPadding),
        ) {
            Column(
                modifier = Modifier
                    .align(Alignment.TopCenter)
                    .widthIn(max = 980.dp)
                    .fillMaxWidth()
                    .verticalScroll(scrollState)
                    .padding(horizontal = 18.dp, vertical = 16.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp),
            ) {
                FilterCard(model)
                StatsCard(model.stats)
                EditorCard(model)
                TodoListCard(model)
                StatusMessage(model.message)
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun FilterCard(model: AgentodoViewModel) {
    DemoCard(title = "Filters & Actions", subtitle = "Route the demo to any local Agentodo API instance.") {
        OutlinedTextField(
            value = model.baseUrl,
            onValueChange = { model.baseUrl = it },
            modifier = Modifier.fillMaxWidth(),
            label = { Text("Base URL") },
            singleLine = true,
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.None),
        )

        Spacer(modifier = Modifier.height(12.dp))

        OutlinedTextField(
            value = model.search,
            onValueChange = { model.search = it },
            modifier = Modifier.fillMaxWidth(),
            label = { Text("Search") },
            singleLine = true,
            keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.None),
        )

        Spacer(modifier = Modifier.height(12.dp))

        Text("Status", style = MaterialTheme.typography.labelLarge, fontWeight = FontWeight.SemiBold)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            listOf("all", "open", "in_progress", "done").forEach { option ->
                FilterChip(
                    selected = model.statusFilter == option,
                    onClick = { model.statusFilter = option },
                    label = { Text(option) },
                )
            }
        }

        Spacer(modifier = Modifier.height(12.dp))

        Text("Source", style = MaterialTheme.typography.labelLarge, fontWeight = FontWeight.SemiBold)
        FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            listOf("all", "agent", "human", "automation").forEach { option ->
                FilterChip(
                    selected = model.sourceFilter == option,
                    onClick = { model.sourceFilter = option },
                    label = { Text(option) },
                )
            }
        }

        Spacer(modifier = Modifier.height(16.dp))

        FlowRow(horizontalArrangement = Arrangement.spacedBy(10.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Button(onClick = { model.refresh() }, enabled = !model.isBusy) {
                Text("Refresh")
            }
            OutlinedButton(onClick = { model.seedDemo() }, enabled = !model.isBusy) {
                Text("Seed Demo")
            }
            OutlinedButton(onClick = { model.clearCompleted() }, enabled = !model.isBusy) {
                Text("Clear Completed")
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun StatsCard(stats: TodoStats) {
    DemoCard(title = "Dashboard", subtitle = "Live stats returned by the Rust local API.") {
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(12.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            StatTile("Total", stats.total.toString(), Color(0xFF275E45))
            StatTile("Open", stats.open.toString(), Color(0xFF416E5C))
            StatTile("In Progress", stats.inProgress.toString(), Color(0xFFC4653B))
            StatTile("Done", stats.done.toString(), Color(0xFF4C8A6A))
            StatTile("High", stats.highPriority.toString(), Color(0xFF9B5A2C))
            StatTile("Critical", stats.criticalPriority.toString(), Color(0xFF8C3A2D))
        }

        Spacer(modifier = Modifier.height(12.dp))

        Text(
            "Source mix: human ${stats.bySource.human} · agent ${stats.bySource.agent} · automation ${stats.bySource.automation}",
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )

        if (stats.topTags.isNotEmpty()) {
            Spacer(modifier = Modifier.height(8.dp))
            Text(
                "Top tags: ${stats.topTags.joinToString("  ") { "#${it.tag}(${it.count})" }}",
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
    }
}

@Composable
private fun StatTile(label: String, value: String, accent: Color) {
    Card(
        modifier = Modifier.widthIn(min = 130.dp),
        colors = CardDefaults.cardColors(containerColor = accent.copy(alpha = 0.12f)),
        shape = RoundedCornerShape(22.dp),
    ) {
        Column(modifier = Modifier.padding(horizontal = 16.dp, vertical = 14.dp)) {
            Text(label, style = MaterialTheme.typography.labelLarge, color = accent)
            Text(
                value,
                style = MaterialTheme.typography.headlineSmall,
                fontWeight = FontWeight.Bold,
                color = Color(0xFF1D2A22),
            )
        }
    }
}

@Composable
private fun EditorCard(model: AgentodoViewModel) {
    DemoCard(
        title = if (model.editingId == null) "Create To Do" else "Edit To Do",
        subtitle = "This native form maps directly to POST/PATCH /todos.",
    ) {
        OutlinedTextField(
            value = model.titleInput,
            onValueChange = { model.titleInput = it },
            modifier = Modifier.fillMaxWidth(),
            label = { Text("Title") },
            singleLine = true,
        )

        Spacer(modifier = Modifier.height(12.dp))

        OutlinedTextField(
            value = model.descriptionInput,
            onValueChange = { model.descriptionInput = it },
            modifier = Modifier.fillMaxWidth(),
            label = { Text("Description") },
            minLines = 3,
        )

        Spacer(modifier = Modifier.height(12.dp))

        OutlinedTextField(
            value = model.tagsInput,
            onValueChange = { model.tagsInput = it },
            modifier = Modifier.fillMaxWidth(),
            label = { Text("Tags (comma separated)") },
            singleLine = true,
        )

        Spacer(modifier = Modifier.height(16.dp))

        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Button(onClick = { model.submitTodo() }, enabled = !model.isBusy) {
                Text(if (model.editingId == null) "Create" else "Save")
            }

            if (model.editingId != null) {
                OutlinedButton(onClick = { model.cancelEdit() }, enabled = !model.isBusy) {
                    Text("Cancel")
                }
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun TodoListCard(model: AgentodoViewModel) {
    DemoCard(
        title = "To Do List",
        subtitle = "All interactions below go through the same local backend as CLI, Electron, Tauri, Flutter and Harmony demos.",
    ) {
        if (model.todos.isEmpty()) {
            Text(
                "No to dos yet. Create one above or seed demo data.",
                style = MaterialTheme.typography.bodyLarge,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            return@DemoCard
        }

        Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
            model.todos.forEach { todo ->
                Card(
                    colors = CardDefaults.cardColors(containerColor = Color(0xFFFFF7EE)),
                    shape = RoundedCornerShape(24.dp),
                    elevation = CardDefaults.cardElevation(defaultElevation = 0.dp),
                ) {
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(16.dp),
                        verticalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    todo.title,
                                    style = MaterialTheme.typography.titleMedium,
                                    fontWeight = FontWeight.Bold,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Text(
                                    "${todo.priority} priority · ${todo.source} source",
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                            StatusPill(todo.status)
                        }

                        todo.description?.takeIf { it.isNotBlank() }?.let { description ->
                            Text(
                                description,
                                style = MaterialTheme.typography.bodyMedium,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }

                        if (todo.tags.isNotEmpty()) {
                            Text(
                                todo.tags.joinToString("  ") { "#$it" },
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.tertiary,
                            )
                        }

                        FlowRow(
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            if (todo.status == "open") {
                                TextButton(onClick = { model.updateStatus(todo, "in_progress") }, enabled = !model.isBusy) {
                                    Text("Start")
                                }
                                TextButton(onClick = { model.updateStatus(todo, "done") }, enabled = !model.isBusy) {
                                    Text("Done")
                                }
                            } else if (todo.status == "in_progress") {
                                TextButton(onClick = { model.updateStatus(todo, "done") }, enabled = !model.isBusy) {
                                    Text("Done")
                                }
                                TextButton(onClick = { model.updateStatus(todo, "open") }, enabled = !model.isBusy) {
                                    Text("Reopen")
                                }
                            } else {
                                TextButton(onClick = { model.updateStatus(todo, "open") }, enabled = !model.isBusy) {
                                    Text("Reopen")
                                }
                            }

                            OutlinedButton(onClick = { model.beginEdit(todo) }, enabled = !model.isBusy) {
                                Text("Edit")
                            }
                            OutlinedButton(onClick = { model.deleteTodo(todo) }, enabled = !model.isBusy) {
                                Text("Delete")
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun StatusPill(status: String) {
    val color = when (status) {
        "done" -> Color(0xFF4C8A6A)
        "in_progress" -> Color(0xFFC4653B)
        else -> Color(0xFF416E5C)
    }

    Box(
        modifier = Modifier
            .background(color.copy(alpha = 0.14f), RoundedCornerShape(999.dp))
            .padding(horizontal = 12.dp, vertical = 6.dp),
    ) {
        Text(
            text = status,
            style = MaterialTheme.typography.labelLarge,
            color = color,
            fontWeight = FontWeight.SemiBold,
        )
    }
}

@Composable
private fun StatusMessage(message: String) {
    Text(
        text = message,
        modifier = Modifier
            .fillMaxWidth()
            .padding(bottom = 18.dp),
        style = MaterialTheme.typography.bodyMedium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
}

@Composable
private fun DemoCard(title: String, subtitle: String, content: @Composable () -> Unit) {
    Card(
        shape = RoundedCornerShape(28.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
        elevation = CardDefaults.cardElevation(defaultElevation = 0.dp),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(20.dp),
        ) {
            Text(title, style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold)
            Text(
                subtitle,
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Spacer(modifier = Modifier.size(16.dp))
            content()
        }
    }
}
