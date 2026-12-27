import Foundation

public struct ApiEnvelope<T: Decodable>: Decodable {
    public let ok: Bool
    public let data: T
}

public struct ApiErrorEnvelope: Decodable {
    public let ok: Bool
    public let error: ApiErrorBody
}

public struct ApiErrorBody: Decodable {
    public let code: String
    public let message: String
}

public struct HealthResponse: Decodable {
    public let service: String
    public let version: String
    public let dataFile: String
}

public struct TodoItem: Decodable, Hashable, Identifiable {
    public let id: String
    public let title: String
    public let description: String?
    public let status: String
    public let priority: String
    public let source: String
    public let tags: [String]
    public let createdAt: String
    public let updatedAt: String
    public let completedAt: String?
}

public struct TodoSourceBreakdown: Decodable, Hashable {
    public let human: Int
    public let agent: Int
    public let automation: Int
}

public struct TodoTagBreakdown: Decodable, Hashable {
    public let tag: String
    public let count: Int
}

public struct TodoStats: Decodable, Hashable {
    public let total: Int
    public let open: Int
    public let inProgress: Int
    public let done: Int
    public let highPriority: Int
    public let criticalPriority: Int
    public let bySource: TodoSourceBreakdown
    public let topTags: [TodoTagBreakdown]
}

public struct TodoListFilter {
    public var status: String?
    public var tag: String?
    public var search: String?
    public var source: String?

    public init(status: String? = nil, tag: String? = nil, search: String? = nil, source: String? = nil) {
        self.status = status
        self.tag = tag
        self.search = search
        self.source = source
    }
}

public struct NewTodoRequest: Encodable {
    public var title: String
    public var description: String?
    public var priority: String?
    public var tags: [String]?
    public var source: String?

    public init(
        title: String,
        description: String? = nil,
        priority: String? = "medium",
        tags: [String]? = nil,
        source: String? = "agent"
    ) {
        self.title = title
        self.description = description
        self.priority = priority
        self.tags = tags
        self.source = source
    }
}

public struct UpdateTodoRequest: Encodable {
    public var title: String?
    public var description: String?
    public var clearDescription: Bool?
    public var status: String?
    public var priority: String?
    public var source: String?
    public var appendTags: [String]?
    public var replaceTags: [String]?

    public init(
        title: String? = nil,
        description: String? = nil,
        clearDescription: Bool? = nil,
        status: String? = nil,
        priority: String? = nil,
        source: String? = nil,
        appendTags: [String]? = nil,
        replaceTags: [String]? = nil
    ) {
        self.title = title
        self.description = description
        self.clearDescription = clearDescription
        self.status = status
        self.priority = priority
        self.source = source
        self.appendTags = appendTags
        self.replaceTags = replaceTags
    }
}

public struct SeedDemoRequest: Encodable {
    public var reset: Bool

    public init(reset: Bool = false) {
        self.reset = reset
    }
}

public struct DeleteTodoResponse: Decodable {
    public let deleted: Bool
    public let id: String
}

public struct ClearCompletedResponse: Decodable {
    public let deleted: Int
}

public struct SeedDemoResponse: Decodable {
    public let changed: Bool
    public let created: Int
    public let todos: [TodoItem]
}

public final class AgentodoClient {
    public let baseURL: URL
    public let session: URLSession

    private let decoder: JSONDecoder
    private let encoder: JSONEncoder

    public init(baseURL: URL = URL(string: "http://127.0.0.1:7331")!, session: URLSession = .shared) {
        self.baseURL = normalizeBaseURL(baseURL)
        self.session = session

        let decoder = JSONDecoder()
        decoder.keyDecodingStrategy = .convertFromSnakeCase
        self.decoder = decoder

        let encoder = JSONEncoder()
        encoder.keyEncodingStrategy = .convertToSnakeCase
        self.encoder = encoder
    }

    public func health() async throws -> HealthResponse {
        try await request(path: "/health", method: "GET", body: Optional<SeedDemoRequest>.none)
    }

    public func stats() async throws -> TodoStats {
        try await request(path: "/stats", method: "GET", body: Optional<SeedDemoRequest>.none)
    }

    public func listTodos(filter: TodoListFilter = TodoListFilter()) async throws -> [TodoItem] {
        var components = URLComponents(url: baseURL.appendingPathComponent("todos"), resolvingAgainstBaseURL: false)
        var queryItems: [URLQueryItem] = []

        if let status = filter.status, !status.isEmpty {
            queryItems.append(URLQueryItem(name: "status", value: status))
        }
        if let tag = filter.tag, !tag.isEmpty {
            queryItems.append(URLQueryItem(name: "tag", value: tag))
        }
        if let search = filter.search, !search.isEmpty {
            queryItems.append(URLQueryItem(name: "search", value: search))
        }
        if let source = filter.source, !source.isEmpty {
            queryItems.append(URLQueryItem(name: "source", value: source))
        }

        components?.queryItems = queryItems.isEmpty ? nil : queryItems
        guard let url = components?.url else {
            throw URLError(.badURL)
        }

        return try await request(url: url, method: "GET", body: Optional<SeedDemoRequest>.none)
    }

    public func getTodo(id: String) async throws -> TodoItem {
        try await request(path: "/todos/\(id)", method: "GET", body: Optional<SeedDemoRequest>.none)
    }

    public func createTodo(_ payload: NewTodoRequest) async throws -> TodoItem {
        try await request(path: "/todos", method: "POST", body: payload)
    }

    public func updateTodo(id: String, payload: UpdateTodoRequest) async throws -> TodoItem {
        try await request(path: "/todos/\(id)", method: "PATCH", body: payload)
    }

    public func deleteTodo(id: String) async throws -> DeleteTodoResponse {
        try await request(path: "/todos/\(id)", method: "DELETE", body: Optional<SeedDemoRequest>.none)
    }

    public func seedDemo(reset: Bool = false) async throws -> SeedDemoResponse {
        try await request(path: "/demo/seed", method: "POST", body: SeedDemoRequest(reset: reset))
    }

    public func clearCompleted() async throws -> ClearCompletedResponse {
        try await request(path: "/todos/completed", method: "DELETE", body: Optional<SeedDemoRequest>.none)
    }

    private func request<T: Decodable, Body: Encodable>(
        path: String,
        method: String,
        body: Body?
    ) async throws -> T {
        let url = baseURL.appendingPathComponent(path.trimmingCharacters(in: CharacterSet(charactersIn: "/")))
        return try await request(url: url, method: method, body: body)
    }

    private func request<T: Decodable, Body: Encodable>(
        url: URL,
        method: String,
        body: Body?
    ) async throws -> T {
        var request = URLRequest(url: url)
        request.httpMethod = method
        request.setValue("application/json", forHTTPHeaderField: "Accept")

        if let body {
            request.setValue("application/json", forHTTPHeaderField: "Content-Type")
            request.httpBody = try encoder.encode(body)
        }

        let (data, response) = try await session.data(for: request)
        let statusCode = (response as? HTTPURLResponse)?.statusCode ?? 200

        if statusCode >= 400 {
            if let apiError = try? decoder.decode(ApiErrorEnvelope.self, from: data) {
                throw NSError(domain: "AgentodoClient", code: statusCode, userInfo: [
                    NSLocalizedDescriptionKey: apiError.error.message,
                ])
            }

            throw NSError(domain: "AgentodoClient", code: statusCode, userInfo: [
                NSLocalizedDescriptionKey: String(data: data, encoding: .utf8) ?? "Request failed",
            ])
        }

        let envelope = try decoder.decode(ApiEnvelope<T>.self, from: data)
        return envelope.data
    }
}

private func normalizeBaseURL(_ url: URL) -> URL {
    if url.absoluteString.hasSuffix("/") {
        return url.deletingLastPathComponent()
    }
    return url
}
