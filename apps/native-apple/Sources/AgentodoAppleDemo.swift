import SwiftUI

struct TodoEnvelope<T: Decodable>: Decodable {
    let ok: Bool
    let data: T
}

struct TodoItem: Identifiable, Decodable, Hashable {
    let id: String
    let title: String
    let description: String?
    let status: String
    let priority: String
    let source: String
    let tags: [String]
    let created_at: String
    let updated_at: String
}

struct SourceBreakdown: Decodable {
    let human: Int
    let agent: Int
    let automation: Int
}

struct TagBucket: Decodable, Hashable {
    let tag: String
    let count: Int
}

struct TodoStats: Decodable {
    let total: Int
    let open: Int
    let in_progress: Int
    let done: Int
    let high_priority: Int
    let critical_priority: Int
    let by_source: SourceBreakdown
    let top_tags: [TagBucket]

    static let empty = TodoStats(
        total: 0,
        open: 0,
        in_progress: 0,
        done: 0,
        high_priority: 0,
        critical_priority: 0,
        by_source: SourceBreakdown(human: 0, agent: 0, automation: 0),
        top_tags: []
    )
}

@MainActor
final class AgentodoAppleViewModel: ObservableObject {
    @Published var baseURL: String
    @Published var title = ""
    @Published var description = ""
    @Published var tags = ""
    @Published var todos: [TodoItem] = []
    @Published var stats: TodoStats = .empty
    @Published var editingID: String?
    @Published var statusFilter = "all"
    @Published var sourceFilter = "all"
    @Published var search = ""
    @Published var message = "Ready"
    @Published var isBusy = false

    private let defaultsKey = "agentodo.native.apple.baseURL"

    init() {
        self.baseURL = UserDefaults.standard.string(forKey: defaultsKey) ?? "http://127.0.0.1:7331"
    }

    func refresh() async {
        await perform("Refreshed dashboard") {
            try await self.reloadDashboard()
        }
    }

    func submitTodo() async {
        let trimmedTitle = title.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedTitle.isEmpty else {
            message = "Title is required"
            return
        }

        if let editingID {
            let body = makeUpdateBody(title: trimmedTitle)
            await perform("Saved changes") {
                _ = try await self.request(path: "/todos/\(editingID)", method: "PATCH", body: body)
                self.clearForm()
                try await self.reloadDashboard()
            }
        } else {
            let body = makeCreateBody(title: trimmedTitle)
            await perform("Created todo") {
                _ = try await self.request(path: "/todos", method: "POST", body: body)
                self.clearForm()
                try await self.reloadDashboard()
            }
        }
    }

    func seedDemo() async {
        await perform("Seeded demo data") {
            _ = try await self.request(path: "/demo/seed", method: "POST", body: ["reset": false])
            try await self.reloadDashboard()
        }
    }

    func clearCompleted() async {
        await perform("Cleared completed todos") {
            _ = try await self.request(path: "/todos/completed", method: "DELETE", body: nil)
            try await self.reloadDashboard()
        }
    }

    func beginEdit(_ todo: TodoItem) {
        editingID = todo.id
        title = todo.title
        description = todo.description ?? ""
        tags = todo.tags.joined(separator: ", ")
        message = "Editing \(todo.title)"
    }

    func cancelEdit() {
        clearForm()
        message = "Edit canceled"
    }

    func updateStatus(_ todo: TodoItem, status: String) async {
        await perform("Updated status") {
            _ = try await self.request(
                path: "/todos/\(todo.id)",
                method: "PATCH",
                body: ["status": status]
            )
            try await self.reloadDashboard()
        }
    }

    func deleteTodo(_ todo: TodoItem) async {
        await perform("Deleted todo") {
            _ = try await self.request(path: "/todos/\(todo.id)", method: "DELETE", body: nil)
            if self.editingID == todo.id {
                self.clearForm()
            }
            try await self.reloadDashboard()
        }
    }

    func persistBaseURL() {
        UserDefaults.standard.set(baseURL, forKey: defaultsKey)
    }

    private func fetchTodos() async throws -> [TodoItem] {
        var components = URLComponents(string: baseURL + "/todos")
        var queryItems: [URLQueryItem] = []

        if !search.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
            queryItems.append(URLQueryItem(name: "search", value: search))
        }
        if statusFilter != "all" {
            queryItems.append(URLQueryItem(name: "status", value: statusFilter))
        }
        if sourceFilter != "all" {
            queryItems.append(URLQueryItem(name: "source", value: sourceFilter))
        }

        components?.queryItems = queryItems.isEmpty ? nil : queryItems
        guard let url = components?.url else {
            throw URLError(.badURL)
        }

        var request = URLRequest(url: url)
        request.httpMethod = "GET"
        let (data, _) = try await URLSession.shared.data(for: request)
        return try JSONDecoder().decode(TodoEnvelope<[TodoItem]>.self, from: data).data
    }

    private func fetch<T: Decodable>(_ path: String, as type: T.Type) async throws -> T {
        let data = try await request(path: path, method: "GET", body: nil)
        return try JSONDecoder().decode(TodoEnvelope<T>.self, from: data).data
    }

    private func request(path: String, method: String, body: [String: Any]?) async throws -> Data {
        guard let url = URL(string: baseURL + path) else {
            throw URLError(.badURL)
        }

        var request = URLRequest(url: url)
        request.httpMethod = method

        if let body {
            request.setValue("application/json", forHTTPHeaderField: "Content-Type")
            request.httpBody = try JSONSerialization.data(withJSONObject: body)
        }

        let (data, response) = try await URLSession.shared.data(for: request)
        if let response = response as? HTTPURLResponse, response.statusCode >= 400 {
            throw NSError(domain: "AgentodoAppleDemo", code: response.statusCode, userInfo: [
                NSLocalizedDescriptionKey: String(data: data, encoding: .utf8) ?? "Request failed"
            ])
        }

        return data
    }

    private func reloadDashboard() async throws {
        self.stats = try await self.fetch("/stats", as: TodoStats.self)
        self.todos = try await self.fetchTodos()
    }

    private func makeCreateBody(title: String) -> [String: Any] {
        var body: [String: Any] = [
            "title": title,
            "priority": "medium",
            "source": "agent",
            "tags": splitTags(tags)
        ]

        if let description = emptyAsNil(description) {
            body["description"] = description
        }

        return body
    }

    private func makeUpdateBody(title: String) -> [String: Any] {
        let trimmedDescription = description.trimmingCharacters(in: .whitespacesAndNewlines)
        var body: [String: Any] = [
            "title": title,
            "clear_description": trimmedDescription.isEmpty,
            "priority": "medium",
            "source": "agent",
            "replace_tags": splitTags(tags)
        ]

        if !trimmedDescription.isEmpty {
            body["description"] = trimmedDescription
        }

        return body
    }

    private func splitTags(_ raw: String) -> [String] {
        raw.split(separator: ",").map { $0.trimmingCharacters(in: .whitespacesAndNewlines) }.filter { !$0.isEmpty }
    }

    private func emptyAsNil(_ value: String) -> String? {
        let trimmed = value.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmed.isEmpty ? nil : trimmed
    }

    private func clearForm() {
        editingID = nil
        title = ""
        description = ""
        tags = ""
    }

    private func perform(_ successMessage: String, work: @escaping () async throws -> Void) async {
        guard !isBusy else {
            return
        }

        isBusy = true
        defer { isBusy = false }

        do {
            try await work()
            message = successMessage
        } catch {
            message = error.localizedDescription
        }
    }
}

@main
struct AgentodoAppleDemoApp: App {
    @StateObject private var model = AgentodoAppleViewModel()

    var body: some Scene {
        WindowGroup {
            ContentView()
                .environmentObject(model)
                .task {
                    await model.refresh()
                }
        }
    }
}

struct ContentView: View {
    @EnvironmentObject private var model: AgentodoAppleViewModel

    var body: some View {
        NavigationSplitView {
            List {
                Section("Filters") {
                    TextField("Base URL", text: $model.baseURL)
                        .autocorrectionDisabled()
                        .onSubmit {
                            model.persistBaseURL()
                            Task { await model.refresh() }
                        }

                    TextField("Search", text: $model.search)
                        .autocorrectionDisabled()
                        .onSubmit {
                            Task { await model.refresh() }
                        }

                    Picker("Status", selection: $model.statusFilter) {
                        Text("all").tag("all")
                        Text("open").tag("open")
                        Text("in_progress").tag("in_progress")
                        Text("done").tag("done")
                    }

                    Picker("Source", selection: $model.sourceFilter) {
                        Text("all").tag("all")
                        Text("agent").tag("agent")
                        Text("human").tag("human")
                        Text("automation").tag("automation")
                    }
                }

                Section("Actions") {
                    Button("Refresh") {
                        Task { await model.refresh() }
                    }
                    Button("Seed Demo Data") {
                        Task { await model.seedDemo() }
                    }
                    Button("Clear Completed") {
                        Task { await model.clearCompleted() }
                    }
                }

                Section("Stats") {
                    MetricRow(label: "Total", value: "\(model.stats.total)")
                    MetricRow(label: "Open", value: "\(model.stats.open)")
                    MetricRow(label: "In Progress", value: "\(model.stats.in_progress)")
                    MetricRow(label: "Done", value: "\(model.stats.done)")
                    MetricRow(label: "High", value: "\(model.stats.high_priority)")
                    MetricRow(label: "Critical", value: "\(model.stats.critical_priority)")
                }

                if !model.stats.top_tags.isEmpty {
                    Section("Top Tags") {
                        ForEach(model.stats.top_tags, id: \.self) { bucket in
                            MetricRow(label: "#\(bucket.tag)", value: "\(bucket.count)")
                        }
                    }
                }
            }
            .navigationTitle("Agent To Do")
        } detail: {
            VStack(spacing: 18) {
                TodoEditorCard()
                TodoListCard()
                Text(model.message)
                    .font(.footnote)
                    .foregroundStyle(.secondary)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
            .padding(20)
        }
    }
}

struct MetricRow: View {
    let label: String
    let value: String

    var body: some View {
        HStack {
            Text(label)
            Spacer()
            Text(value).bold()
        }
    }
}

struct TodoEditorCard: View {
    @EnvironmentObject private var model: AgentodoAppleViewModel

    var body: some View {
        GroupBox(model.editingID == nil ? "Create To Do" : "Edit To Do") {
            VStack(alignment: .leading, spacing: 12) {
                TextField("Title", text: $model.title)
                TextField("Description", text: $model.description, axis: .vertical)
                    .lineLimit(3...5)
                TextField("Tags (comma separated)", text: $model.tags)

                HStack {
                    Button(model.editingID == nil ? "Create" : "Save") {
                        Task { await model.submitTodo() }
                    }
                    .buttonStyle(.borderedProminent)
                    .disabled(model.isBusy)

                    if model.editingID != nil {
                        Button("Cancel") {
                            model.cancelEdit()
                        }
                        .buttonStyle(.bordered)
                    }
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }
}

struct TodoListCard: View {
    @EnvironmentObject private var model: AgentodoAppleViewModel

    var body: some View {
        GroupBox("To Do List") {
            if model.todos.isEmpty {
                ContentUnavailableView("No To Dos", systemImage: "checklist", description: Text("Use the form above or seed demo data."))
            } else {
                List(model.todos) { todo in
                    VStack(alignment: .leading, spacing: 10) {
                        HStack {
                            Text(todo.title)
                                .font(.headline)
                            Spacer()
                            Text(todo.status)
                                .font(.caption.weight(.semibold))
                                .padding(.horizontal, 8)
                                .padding(.vertical, 4)
                                .background(.orange.opacity(0.12), in: Capsule())
                        }

                        if let description = todo.description, !description.isEmpty {
                            Text(description)
                                .foregroundStyle(.secondary)
                        }

                        HStack(spacing: 10) {
                            Label(todo.priority, systemImage: "flag")
                            Label(todo.source, systemImage: "person.crop.square")
                        }
                        .font(.caption)
                        .foregroundStyle(.secondary)

                        if !todo.tags.isEmpty {
                            Text(todo.tags.map { "#\($0)" }.joined(separator: " "))
                                .font(.caption)
                                .foregroundStyle(.secondary)
                        }

                        HStack {
                            if todo.status == "open" {
                                Button("Start") {
                                    Task { await model.updateStatus(todo, status: "in_progress") }
                                }
                                Button("Done") {
                                    Task { await model.updateStatus(todo, status: "done") }
                                }
                            } else if todo.status == "in_progress" {
                                Button("Done") {
                                    Task { await model.updateStatus(todo, status: "done") }
                                }
                                Button("Reopen") {
                                    Task { await model.updateStatus(todo, status: "open") }
                                }
                            } else {
                                Button("Reopen") {
                                    Task { await model.updateStatus(todo, status: "open") }
                                }
                            }

                            Button("Edit") {
                                model.beginEdit(todo)
                            }

                            Button("Delete", role: .destructive) {
                                Task { await model.deleteTodo(todo) }
                            }
                        }
                        .buttonStyle(.bordered)
                    }
                    .padding(.vertical, 6)
                }
                .listStyle(.plain)
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}
