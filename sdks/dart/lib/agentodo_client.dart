import 'dart:convert';
import 'dart:io';

typedef JsonMap = Map<String, Object?>;

class AgentodoClient {
  AgentodoClient({
    String baseUrl = 'http://127.0.0.1:7331',
    HttpClient? httpClient,
  })  : _baseUrl = _normalizeBaseUrl(baseUrl),
        _httpClient = httpClient ?? HttpClient();

  final String _baseUrl;
  final HttpClient _httpClient;

  Future<HealthResponse> health() async =>
      HealthResponse.fromJson(await _request('/health'));

  Future<TodoStats> stats() async => TodoStats.fromJson(await _request('/stats'));

  Future<List<TodoItem>> listTodos({
    String? status,
    String? tag,
    String? search,
    String? source,
  }) async {
    final query = <String, String>{};
    if (status != null && status.isNotEmpty) {
      query['status'] = status;
    }
    if (tag != null && tag.isNotEmpty) {
      query['tag'] = tag;
    }
    if (search != null && search.isNotEmpty) {
      query['search'] = search;
    }
    if (source != null && source.isNotEmpty) {
      query['source'] = source;
    }

    final path = query.isEmpty
        ? '/todos'
        : '/todos?${Uri(queryParameters: query).query}';
    final data = await _request(path) as List<dynamic>;
    return data
        .cast<Map<String, dynamic>>()
        .map(TodoItem.fromJson)
        .toList(growable: false);
  }

  Future<TodoItem> getTodo(String id) async =>
      TodoItem.fromJson(await _request('/todos/${Uri.encodeComponent(id)}'));

  Future<TodoItem> createTodo(NewTodoRequest request) async =>
      TodoItem.fromJson(await _request('/todos',
          method: 'POST', body: request.toJson()));

  Future<TodoItem> updateTodo(String id, UpdateTodoRequest request) async =>
      TodoItem.fromJson(await _request('/todos/${Uri.encodeComponent(id)}',
          method: 'PATCH', body: request.toJson()));

  Future<DeleteTodoResponse> deleteTodo(String id) async =>
      DeleteTodoResponse.fromJson(await _request(
        '/todos/${Uri.encodeComponent(id)}',
        method: 'DELETE',
      ));

  Future<SeedDemoResponse> seedDemo({bool reset = false}) async =>
      SeedDemoResponse.fromJson(await _request(
        '/demo/seed',
        method: 'POST',
        body: {'reset': reset},
      ));

  Future<ClearCompletedResponse> clearCompleted() async =>
      ClearCompletedResponse.fromJson(await _request(
        '/todos/completed',
        method: 'DELETE',
      ));

  Future<dynamic> _request(
    String path, {
    String method = 'GET',
    JsonMap? body,
  }) async {
    final uri = Uri.parse('$_baseUrl$path');
    final request = await _httpClient.openUrl(method, uri);
    request.headers.set(HttpHeaders.acceptHeader, 'application/json');

    if (body != null) {
      request.headers.contentType = ContentType.json;
      request.write(jsonEncode(body));
    }

    final response = await request.close();
    final payload = await response.transform(utf8.decoder).join();
    final decoded = payload.isEmpty ? null : jsonDecode(payload);

    if (response.statusCode >= 400) {
      final errorMap = decoded is Map<String, dynamic>
          ? decoded['error'] as Map<String, dynamic>?
          : null;
      final error = errorMap?['message'] as String?;
      throw HttpException(
        error ?? (payload.isEmpty ? 'HTTP ${response.statusCode}' : payload),
        uri: uri,
      );
    }

    if (decoded is! Map<String, dynamic>) {
      throw const FormatException('Unexpected API response shape.');
    }

    return decoded['data'];
  }
}

class HealthResponse {
  HealthResponse({
    required this.service,
    required this.version,
    required this.dataFile,
  });

  factory HealthResponse.fromJson(Map<String, dynamic> json) => HealthResponse(
        service: json['service'] as String,
        version: json['version'] as String,
        dataFile: json['data_file'] as String,
      );

  final String service;
  final String version;
  final String dataFile;
}

class TodoItem {
  TodoItem({
    required this.id,
    required this.title,
    required this.description,
    required this.status,
    required this.priority,
    required this.source,
    required this.tags,
    required this.createdAt,
    required this.updatedAt,
    required this.completedAt,
  });

  factory TodoItem.fromJson(Map<String, dynamic> json) => TodoItem(
        id: json['id'] as String,
        title: json['title'] as String,
        description: json['description'] as String?,
        status: json['status'] as String,
        priority: json['priority'] as String,
        source: json['source'] as String,
        tags: (json['tags'] as List<dynamic>).cast<String>(),
        createdAt: json['created_at'] as String,
        updatedAt: json['updated_at'] as String,
        completedAt: json['completed_at'] as String?,
      );

  final String id;
  final String title;
  final String? description;
  final String status;
  final String priority;
  final String source;
  final List<String> tags;
  final String createdAt;
  final String updatedAt;
  final String? completedAt;
}

class TodoStats {
  TodoStats({
    required this.total,
    required this.open,
    required this.inProgress,
    required this.done,
    required this.highPriority,
    required this.criticalPriority,
    required this.bySource,
    required this.topTags,
  });

  factory TodoStats.fromJson(Map<String, dynamic> json) => TodoStats(
        total: json['total'] as int,
        open: json['open'] as int,
        inProgress: json['in_progress'] as int,
        done: json['done'] as int,
        highPriority: json['high_priority'] as int,
        criticalPriority: json['critical_priority'] as int,
        bySource: TodoSourceBreakdown.fromJson(
          json['by_source'] as Map<String, dynamic>,
        ),
        topTags: (json['top_tags'] as List<dynamic>)
            .cast<Map<String, dynamic>>()
            .map(TodoTagBreakdown.fromJson)
            .toList(growable: false),
      );

  final int total;
  final int open;
  final int inProgress;
  final int done;
  final int highPriority;
  final int criticalPriority;
  final TodoSourceBreakdown bySource;
  final List<TodoTagBreakdown> topTags;
}

class TodoSourceBreakdown {
  TodoSourceBreakdown({
    required this.human,
    required this.agent,
    required this.automation,
  });

  factory TodoSourceBreakdown.fromJson(Map<String, dynamic> json) =>
      TodoSourceBreakdown(
        human: json['human'] as int,
        agent: json['agent'] as int,
        automation: json['automation'] as int,
      );

  final int human;
  final int agent;
  final int automation;
}

class TodoTagBreakdown {
  TodoTagBreakdown({
    required this.tag,
    required this.count,
  });

  factory TodoTagBreakdown.fromJson(Map<String, dynamic> json) =>
      TodoTagBreakdown(
        tag: json['tag'] as String,
        count: json['count'] as int,
      );

  final String tag;
  final int count;
}

class NewTodoRequest {
  NewTodoRequest({
    required this.title,
    this.description,
    this.priority = 'medium',
    this.tags = const <String>[],
    this.source = 'agent',
  });

  final String title;
  final String? description;
  final String priority;
  final List<String> tags;
  final String source;

  JsonMap toJson() {
    final json = <String, Object?>{
      'title': title,
      'priority': priority,
      'tags': tags,
      'source': source,
    };
    if (description != null && description!.trim().isNotEmpty) {
      json['description'] = description!.trim();
    }
    return json;
  }
}

class UpdateTodoRequest {
  UpdateTodoRequest({
    this.title,
    this.description,
    this.clearDescription,
    this.status,
    this.priority,
    this.source,
    this.appendTags,
    this.replaceTags,
  });

  final String? title;
  final String? description;
  final bool? clearDescription;
  final String? status;
  final String? priority;
  final String? source;
  final List<String>? appendTags;
  final List<String>? replaceTags;

  JsonMap toJson() {
    return <String, Object?>{
      if (title != null) 'title': title,
      if (description != null) 'description': description,
      if (clearDescription != null) 'clear_description': clearDescription,
      if (status != null) 'status': status,
      if (priority != null) 'priority': priority,
      if (source != null) 'source': source,
      if (appendTags != null) 'append_tags': appendTags,
      if (replaceTags != null) 'replace_tags': replaceTags,
    };
  }
}

class DeleteTodoResponse {
  DeleteTodoResponse({
    required this.deleted,
    required this.id,
  });

  factory DeleteTodoResponse.fromJson(Map<String, dynamic> json) =>
      DeleteTodoResponse(
        deleted: json['deleted'] as bool,
        id: json['id'] as String,
      );

  final bool deleted;
  final String id;
}

class ClearCompletedResponse {
  ClearCompletedResponse({required this.deleted});

  factory ClearCompletedResponse.fromJson(Map<String, dynamic> json) =>
      ClearCompletedResponse(deleted: json['deleted'] as int);

  final int deleted;
}

class SeedDemoResponse {
  SeedDemoResponse({
    required this.changed,
    required this.created,
    required this.todos,
  });

  factory SeedDemoResponse.fromJson(Map<String, dynamic> json) =>
      SeedDemoResponse(
        changed: json['changed'] as bool,
        created: json['created'] as int,
        todos: (json['todos'] as List<dynamic>)
            .cast<Map<String, dynamic>>()
            .map(TodoItem.fromJson)
            .toList(growable: false),
      );

  final bool changed;
  final int created;
  final List<TodoItem> todos;
}

String _normalizeBaseUrl(String baseUrl) {
  final trimmed = baseUrl.trim().replaceAll(RegExp(r'/+$'), '');
  if (trimmed.isEmpty) {
    throw ArgumentError.value(baseUrl, 'baseUrl', 'baseUrl is required');
  }
  return trimmed;
}
