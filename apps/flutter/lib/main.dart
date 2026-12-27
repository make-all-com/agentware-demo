import 'dart:convert';

import 'package:flutter/material.dart';
import 'package:http/http.dart' as http;

const _baseUrl = String.fromEnvironment(
  'AGENTODO_BASE_URL',
  defaultValue: 'http://127.0.0.1:7331',
);

void main() {
  runApp(const AgentodoApp());
}

class AgentodoApp extends StatelessWidget {
  const AgentodoApp({super.key});

  @override
  Widget build(BuildContext context) {
    final theme = ThemeData(
      colorScheme: ColorScheme.fromSeed(
        seedColor: const Color(0xFFD6632F),
        primary: const Color(0xFFD6632F),
      ),
      scaffoldBackgroundColor: const Color(0xFFF4EFE5),
      useMaterial3: true,
    );

    return MaterialApp(
      title: 'Agent To Do',
      theme: theme,
      home: const TodoHomePage(),
    );
  }
}

class TodoHomePage extends StatefulWidget {
  const TodoHomePage({super.key});

  @override
  State<TodoHomePage> createState() => _TodoHomePageState();
}

class _TodoHomePageState extends State<TodoHomePage> {
  final _client = AgentodoClient(baseUrl: _baseUrl);
  final _searchController = TextEditingController();

  bool _loading = true;
  bool _busy = false;
  String? _error;
  String _statusFilter = 'all';
  String _sourceFilter = 'all';
  List<TodoItemDto> _todos = const [];
  TodoStatsDto? _stats;

  @override
  void initState() {
    super.initState();
    _refresh();
  }

  @override
  void dispose() {
    _searchController.dispose();
    super.dispose();
  }

  Future<void> _refresh() async {
    setState(() {
      _loading = true;
      _error = null;
    });

    try {
      final dashboard = await _client.fetchDashboard(
        search: _searchController.text.trim(),
        status: _statusFilter,
        source: _sourceFilter,
      );

      if (!mounted) {
        return;
      }

      setState(() {
        _todos = dashboard.todos;
        _stats = dashboard.stats;
      });
    } catch (error) {
      if (!mounted) {
        return;
      }

      setState(() {
        _error = error.toString();
      });
    } finally {
      if (mounted) {
        setState(() {
          _loading = false;
        });
      }
    }
  }

  Future<void> _runBusyAction(
    Future<void> Function() action, {
    String? successMessage,
  }) async {
    if (_busy) {
      return;
    }

    setState(() {
      _busy = true;
      _error = null;
    });

    try {
      await action();
      await _refresh();
      if (successMessage != null && mounted) {
        _showSnack(successMessage);
      }
    } catch (error) {
      if (!mounted) {
        return;
      }

      setState(() {
        _error = error.toString();
      });
    } finally {
      if (mounted) {
        setState(() {
          _busy = false;
        });
      }
    }
  }

  void _showSnack(String message) {
    ScaffoldMessenger.of(context).showSnackBar(
      SnackBar(content: Text(message)),
    );
  }

  Future<void> _seedDemoData() async {
    await _runBusyAction(
      () => _client.seedDemo(),
      successMessage: '示例数据已同步',
    );
  }

  Future<void> _clearCompleted() async {
    await _runBusyAction(
      () => _client.clearCompleted(),
      successMessage: '已清理完成项',
    );
  }

  Future<void> _toggleTodo(TodoItemDto todo, String nextStatus) async {
    await _runBusyAction(
      () => _client.updateTodo(
        todo.id,
        status: nextStatus,
      ),
      successMessage: '状态已更新',
    );
  }

  Future<void> _deleteTodo(TodoItemDto todo) async {
    await _runBusyAction(
      () => _client.deleteTodo(todo.id),
      successMessage: '待办已删除',
    );
  }

  Future<void> _openEditor([TodoItemDto? existing]) async {
    final result = await showModalBottomSheet<TodoEditorResult>(
      context: context,
      isScrollControlled: true,
      builder: (context) => TodoEditorSheet(existing: existing),
    );

    if (result == null) {
      return;
    }

    if (existing == null) {
      await _runBusyAction(
        () => _client.createTodo(
          title: result.title,
          description: result.description,
          tags: result.tags,
          priority: result.priority,
          source: result.source,
        ),
        successMessage: '待办已创建',
      );
    } else {
      await _runBusyAction(
        () => _client.updateTodo(
          existing.id,
          title: result.title,
          description: result.description,
          clearDescription: result.description.trim().isEmpty,
          priority: result.priority,
          source: result.source,
          replaceTags: result.tags,
        ),
        successMessage: '待办已更新',
      );
    }
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final stats = _stats ?? TodoStatsDto.empty();

    return Scaffold(
      appBar: AppBar(
        title: const Text('Agent To Do'),
        actions: [
          IconButton(
            onPressed: _busy ? null : _seedDemoData,
            icon: const Icon(Icons.auto_awesome),
            tooltip: '注入示例数据',
          ),
          IconButton(
            onPressed: _busy ? null : _clearCompleted,
            icon: const Icon(Icons.done_all),
            tooltip: '清理已完成',
          ),
          IconButton(
            onPressed: _busy ? null : _refresh,
            icon: const Icon(Icons.refresh),
            tooltip: '刷新',
          ),
        ],
      ),
      floatingActionButton: FloatingActionButton.extended(
        onPressed: _busy ? null : () => _openEditor(),
        icon: const Icon(Icons.add_task),
        label: const Text('New To Do'),
      ),
      body: SafeArea(
        child: RefreshIndicator(
          onRefresh: _refresh,
          child: ListView(
            padding: const EdgeInsets.all(16),
            children: [
              _buildIntroCard(theme),
              const SizedBox(height: 16),
              _buildStatsSection(stats),
              const SizedBox(height: 16),
              _buildFiltersCard(theme),
              const SizedBox(height: 16),
              _buildListCard(theme),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildIntroCard(ThemeData theme) {
    return Card(
      elevation: 0,
      color: const Color(0xFFFFF8EB),
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(28)),
      child: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              'Create To Do',
              style: theme.textTheme.headlineSmall?.copyWith(
                fontWeight: FontWeight.w700,
              ),
            ),
            const SizedBox(height: 8),
            Text(
              'Flutter 壳通过本地 HTTP API 与 Rust 核心通信，覆盖 Android、iOS、macOS、Windows、Linux。',
              style: theme.textTheme.bodyMedium?.copyWith(
                color: const Color(0xFF6F6A61),
              ),
            ),
            const SizedBox(height: 12),
            Text(
              'Base URL: $_baseUrl',
              style: theme.textTheme.bodySmall?.copyWith(
                color: const Color(0xFF6F6A61),
              ),
            ),
            if (_error != null) ...[
              const SizedBox(height: 12),
              Text(
                _error!,
                style: const TextStyle(color: Color(0xFF9A3516)),
              ),
            ],
          ],
        ),
      ),
    );
  }

  Widget _buildStatsSection(TodoStatsDto stats) {
    final cards = [
      StatTile(label: 'Total', value: stats.total.toString()),
      StatTile(label: 'Open', value: stats.open.toString()),
      StatTile(label: 'In Progress', value: stats.inProgress.toString()),
      StatTile(label: 'Done', value: stats.done.toString()),
      StatTile(label: 'High', value: stats.highPriority.toString()),
      StatTile(label: 'Critical', value: stats.criticalPriority.toString()),
    ];

    return Wrap(
      spacing: 12,
      runSpacing: 12,
      children: cards
          .map(
            (card) => SizedBox(
              width: 170,
              child: Card(
                elevation: 0,
                color: Colors.white,
                shape: RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(24),
                ),
                child: Padding(
                  padding: const EdgeInsets.all(16),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        card.label,
                        style: const TextStyle(
                          color: Color(0xFF6F6A61),
                          fontSize: 13,
                        ),
                      ),
                      const SizedBox(height: 10),
                      Text(
                        card.value,
                        style: const TextStyle(
                          fontSize: 32,
                          fontWeight: FontWeight.w800,
                        ),
                      ),
                    ],
                  ),
                ),
              ),
            ),
          )
          .toList(),
    );
  }

  Widget _buildFiltersCard(ThemeData theme) {
    return Card(
      elevation: 0,
      color: const Color(0xFFFEFCF8),
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(28)),
      child: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              'Filters',
              style: theme.textTheme.titleLarge?.copyWith(
                fontWeight: FontWeight.w700,
              ),
            ),
            const SizedBox(height: 16),
            TextField(
              controller: _searchController,
              decoration: InputDecoration(
                labelText: 'Search',
                suffixIcon: IconButton(
                  icon: const Icon(Icons.search),
                  onPressed: _refresh,
                ),
              ),
              onSubmitted: (_) => _refresh(),
            ),
            const SizedBox(height: 12),
            Row(
              children: [
                Expanded(
                  child: DropdownButtonFormField<String>(
                    initialValue: _statusFilter,
                    decoration: const InputDecoration(labelText: 'Status'),
                    items: const [
                      DropdownMenuItem(value: 'all', child: Text('all')),
                      DropdownMenuItem(value: 'open', child: Text('open')),
                      DropdownMenuItem(
                        value: 'in_progress',
                        child: Text('in_progress'),
                      ),
                      DropdownMenuItem(value: 'done', child: Text('done')),
                    ],
                    onChanged: (value) {
                      if (value == null) {
                        return;
                      }
                      setState(() => _statusFilter = value);
                      _refresh();
                    },
                  ),
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: DropdownButtonFormField<String>(
                    initialValue: _sourceFilter,
                    decoration: const InputDecoration(labelText: 'Source'),
                    items: const [
                      DropdownMenuItem(value: 'all', child: Text('all')),
                      DropdownMenuItem(value: 'agent', child: Text('agent')),
                      DropdownMenuItem(value: 'human', child: Text('human')),
                      DropdownMenuItem(
                        value: 'automation',
                        child: Text('automation'),
                      ),
                    ],
                    onChanged: (value) {
                      if (value == null) {
                        return;
                      }
                      setState(() => _sourceFilter = value);
                      _refresh();
                    },
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildListCard(ThemeData theme) {
    return Card(
      elevation: 0,
      color: const Color(0xFFFEFCF8),
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(28)),
      child: Padding(
        padding: const EdgeInsets.all(20),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              'To Do List',
              style: theme.textTheme.headlineSmall?.copyWith(
                fontWeight: FontWeight.w700,
              ),
            ),
            const SizedBox(height: 16),
            if (_loading)
              const Padding(
                padding: EdgeInsets.symmetric(vertical: 48),
                child: Center(child: CircularProgressIndicator()),
              )
            else if (_todos.isEmpty)
              const Padding(
                padding: EdgeInsets.symmetric(vertical: 48),
                child: Center(child: Text('还没有匹配的待办')),
              )
            else
              Column(
                children: _todos
                    .map(
                      (todo) => Padding(
                        padding: const EdgeInsets.only(bottom: 12),
                        child: TodoCard(
                          todo: todo,
                          busy: _busy,
                          onEdit: () => _openEditor(todo),
                          onDelete: () => _deleteTodo(todo),
                          onStart: todo.status == 'open'
                              ? () => _toggleTodo(todo, 'in_progress')
                              : null,
                          onDone: todo.status == 'done'
                              ? null
                              : () => _toggleTodo(todo, 'done'),
                          onReopen: todo.status == 'done' ||
                                  todo.status == 'in_progress'
                              ? () => _toggleTodo(todo, 'open')
                              : null,
                        ),
                      ),
                    )
                    .toList(),
              ),
          ],
        ),
      ),
    );
  }
}

class StatTile {
  const StatTile({required this.label, required this.value});

  final String label;
  final String value;
}

class TodoCard extends StatelessWidget {
  const TodoCard({
    super.key,
    required this.todo,
    required this.busy,
    required this.onEdit,
    required this.onDelete,
    this.onStart,
    this.onDone,
    this.onReopen,
  });

  final TodoItemDto todo;
  final bool busy;
  final VoidCallback onEdit;
  final VoidCallback onDelete;
  final VoidCallback? onStart;
  final VoidCallback? onDone;
  final VoidCallback? onReopen;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.all(16),
      decoration: BoxDecoration(
        color: Colors.white,
        borderRadius: BorderRadius.circular(22),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Expanded(
                child: Text(
                  todo.title,
                  style: const TextStyle(
                    fontSize: 18,
                    fontWeight: FontWeight.w700,
                  ),
                ),
              ),
              Chip(label: Text(todo.status)),
            ],
          ),
          if (todo.description != null && todo.description!.isNotEmpty) ...[
            const SizedBox(height: 8),
            Text(
              todo.description!,
              style: const TextStyle(color: Color(0xFF6F6A61)),
            ),
          ],
          const SizedBox(height: 12),
          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              Chip(label: Text(todo.priority)),
              Chip(label: Text(todo.source)),
              ...todo.tags.map((tag) => Chip(label: Text('#$tag'))),
            ],
          ),
          const SizedBox(height: 12),
          Text(
            'Updated ${todo.updatedAtLabel}',
            style: const TextStyle(
              color: Color(0xFF6F6A61),
              fontSize: 12,
            ),
          ),
          const SizedBox(height: 12),
          Wrap(
            spacing: 8,
            runSpacing: 8,
            children: [
              if (onStart != null)
                OutlinedButton(
                  onPressed: busy ? null : onStart,
                  child: const Text('Start'),
                ),
              if (onDone != null)
                FilledButton.tonal(
                  onPressed: busy ? null : onDone,
                  child: const Text('Done'),
                ),
              if (onReopen != null)
                OutlinedButton(
                  onPressed: busy ? null : onReopen,
                  child: const Text('Reopen'),
                ),
              OutlinedButton(
                onPressed: busy ? null : onEdit,
                child: const Text('Edit'),
              ),
              OutlinedButton(
                onPressed: busy ? null : onDelete,
                child: const Text('Delete'),
              ),
            ],
          ),
        ],
      ),
    );
  }
}

class TodoEditorSheet extends StatefulWidget {
  const TodoEditorSheet({super.key, this.existing});

  final TodoItemDto? existing;

  @override
  State<TodoEditorSheet> createState() => _TodoEditorSheetState();
}

class _TodoEditorSheetState extends State<TodoEditorSheet> {
  late final TextEditingController _titleController;
  late final TextEditingController _descriptionController;
  late final TextEditingController _tagsController;
  late String _priority;
  late String _source;

  @override
  void initState() {
    super.initState();
    _titleController = TextEditingController(text: widget.existing?.title ?? '');
    _descriptionController = TextEditingController(
      text: widget.existing?.description ?? '',
    );
    _tagsController = TextEditingController(
      text: widget.existing?.tags.join(', ') ?? '',
    );
    _priority = widget.existing?.priority ?? 'medium';
    _source = widget.existing?.source ?? 'agent';
  }

  @override
  void dispose() {
    _titleController.dispose();
    _descriptionController.dispose();
    _tagsController.dispose();
    super.dispose();
  }

  void _submit() {
    final title = _titleController.text.trim();
    if (title.isEmpty) {
      return;
    }

    Navigator.of(context).pop(
      TodoEditorResult(
        title: title,
        description: _descriptionController.text.trim(),
        priority: _priority,
        source: _source,
        tags: _tagsController.text
            .split(',')
            .map((tag) => tag.trim())
            .where((tag) => tag.isNotEmpty)
            .toList(),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final viewInsets = MediaQuery.of(context).viewInsets;

    return Padding(
      padding: EdgeInsets.only(
        left: 20,
        right: 20,
        top: 20,
        bottom: viewInsets.bottom + 20,
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            widget.existing == null ? 'Create To Do' : 'Edit To Do',
            style: Theme.of(context).textTheme.headlineSmall?.copyWith(
              fontWeight: FontWeight.w700,
            ),
          ),
          const SizedBox(height: 16),
          TextField(
            controller: _titleController,
            decoration: const InputDecoration(labelText: '标题'),
          ),
          const SizedBox(height: 12),
          TextField(
            controller: _descriptionController,
            decoration: const InputDecoration(labelText: '描述'),
            minLines: 3,
            maxLines: 5,
          ),
          const SizedBox(height: 12),
          Row(
            children: [
              Expanded(
                child: DropdownButtonFormField<String>(
                  initialValue: _priority,
                  decoration: const InputDecoration(labelText: 'Priority'),
                  items: const [
                    DropdownMenuItem(value: 'low', child: Text('low')),
                    DropdownMenuItem(value: 'medium', child: Text('medium')),
                    DropdownMenuItem(value: 'high', child: Text('high')),
                    DropdownMenuItem(
                      value: 'critical',
                      child: Text('critical'),
                    ),
                  ],
                  onChanged: (value) {
                    if (value != null) {
                      setState(() => _priority = value);
                    }
                  },
                ),
              ),
              const SizedBox(width: 12),
              Expanded(
                child: DropdownButtonFormField<String>(
                  initialValue: _source,
                  decoration: const InputDecoration(labelText: 'Source'),
                  items: const [
                    DropdownMenuItem(value: 'agent', child: Text('agent')),
                    DropdownMenuItem(value: 'human', child: Text('human')),
                    DropdownMenuItem(
                      value: 'automation',
                      child: Text('automation'),
                    ),
                  ],
                  onChanged: (value) {
                    if (value != null) {
                      setState(() => _source = value);
                    }
                  },
                ),
              ),
            ],
          ),
          const SizedBox(height: 12),
          TextField(
            controller: _tagsController,
            decoration: const InputDecoration(labelText: '标签（逗号分隔）'),
          ),
          const SizedBox(height: 16),
          Row(
            children: [
              Expanded(
                child: FilledButton(
                  onPressed: _submit,
                  child: Text(widget.existing == null ? 'Create' : 'Save'),
                ),
              ),
            ],
          ),
        ],
      ),
    );
  }
}

class TodoEditorResult {
  const TodoEditorResult({
    required this.title,
    required this.description,
    required this.priority,
    required this.source,
    required this.tags,
  });

  final String title;
  final String description;
  final String priority;
  final String source;
  final List<String> tags;
}

class DashboardData {
  const DashboardData({
    required this.todos,
    required this.stats,
  });

  final List<TodoItemDto> todos;
  final TodoStatsDto stats;
}

class AgentodoClient {
  const AgentodoClient({required this.baseUrl});

  final String baseUrl;

  Future<DashboardData> fetchDashboard({
    String? search,
    String? status,
    String? source,
  }) async {
    final results = await Future.wait([
      fetchTodos(search: search, status: status, source: source),
      fetchStats(),
    ]);

    return DashboardData(
      todos: results[0] as List<TodoItemDto>,
      stats: results[1] as TodoStatsDto,
    );
  }

  Future<List<TodoItemDto>> fetchTodos({
    String? search,
    String? status,
    String? source,
  }) async {
    final query = <String, String>{};
    if (search != null && search.isNotEmpty) {
      query['search'] = search;
    }
    if (status != null && status != 'all') {
      query['status'] = status;
    }
    if (source != null && source != 'all') {
      query['source'] = source;
    }

    final uri = Uri.parse('$baseUrl/todos').replace(queryParameters: query);
    final json = await _requestJson(
      () => http.get(uri),
      fallbackMessage: 'Failed to load todos',
    );

    final data = json['data'] as List<dynamic>;
    return data
        .cast<Map<String, dynamic>>()
        .map(TodoItemDto.fromJson)
        .toList();
  }

  Future<TodoStatsDto> fetchStats() async {
    final json = await _requestJson(
      () => http.get(Uri.parse('$baseUrl/stats')),
      fallbackMessage: 'Failed to load stats',
    );
    return TodoStatsDto.fromJson(json['data'] as Map<String, dynamic>);
  }

  Future<void> createTodo({
    required String title,
    required String description,
    required List<String> tags,
    required String priority,
    required String source,
  }) async {
    await _requestJson(
      () => http.post(
        Uri.parse('$baseUrl/todos'),
        headers: {'content-type': 'application/json'},
        body: jsonEncode({
          'title': title,
          'description': description.isEmpty ? null : description,
          'priority': priority,
          'source': source,
          'tags': tags,
        }),
      ),
      fallbackMessage: 'Failed to create todo',
    );
  }

  Future<void> updateTodo(
    String id, {
    String? title,
    String? description,
    bool? clearDescription,
    String? status,
    String? priority,
    String? source,
    List<String>? replaceTags,
  }) async {
    final payload = <String, dynamic>{};
    if (title != null) {
      payload['title'] = title;
    }
    if (description != null) {
      payload['description'] = description;
    }
    if (clearDescription != null) {
      payload['clear_description'] = clearDescription;
    }
    if (status != null) {
      payload['status'] = status;
    }
    if (priority != null) {
      payload['priority'] = priority;
    }
    if (source != null) {
      payload['source'] = source;
    }
    if (replaceTags != null) {
      payload['replace_tags'] = replaceTags;
    }

    await _requestJson(
      () => http.patch(
        Uri.parse('$baseUrl/todos/$id'),
        headers: {'content-type': 'application/json'},
        body: jsonEncode(payload),
      ),
      fallbackMessage: 'Failed to update todo',
    );
  }

  Future<void> deleteTodo(String id) async {
    await _requestJson(
      () => http.delete(Uri.parse('$baseUrl/todos/$id')),
      fallbackMessage: 'Failed to delete todo',
    );
  }

  Future<void> seedDemo({bool reset = false}) async {
    await _requestJson(
      () => http.post(
        Uri.parse('$baseUrl/demo/seed'),
        headers: {'content-type': 'application/json'},
        body: jsonEncode({'reset': reset}),
      ),
      fallbackMessage: 'Failed to seed demo data',
    );
  }

  Future<void> clearCompleted() async {
    await _requestJson(
      () => http.delete(Uri.parse('$baseUrl/todos/completed')),
      fallbackMessage: 'Failed to clear completed todos',
    );
  }

  Future<Map<String, dynamic>> _requestJson(
    Future<http.Response> Function() send, {
    required String fallbackMessage,
  }) async {
    final response = await send();
    final json = jsonDecode(response.body) as Map<String, dynamic>;

    if (response.statusCode >= 400) {
      throw Exception(json['error']?['message'] ?? fallbackMessage);
    }

    return json;
  }
}

class TodoItemDto {
  const TodoItemDto({
    required this.id,
    required this.title,
    required this.description,
    required this.status,
    required this.priority,
    required this.source,
    required this.tags,
    required this.updatedAt,
  });

  final String id;
  final String title;
  final String? description;
  final String status;
  final String priority;
  final String source;
  final List<String> tags;
  final DateTime updatedAt;

  String get updatedAtLabel =>
      '${updatedAt.month.toString().padLeft(2, '0')}/${updatedAt.day.toString().padLeft(2, '0')} ${updatedAt.hour.toString().padLeft(2, '0')}:${updatedAt.minute.toString().padLeft(2, '0')}';

  factory TodoItemDto.fromJson(Map<String, dynamic> json) {
    return TodoItemDto(
      id: json['id'] as String,
      title: json['title'] as String,
      description: json['description'] as String?,
      status: json['status'] as String,
      priority: json['priority'] as String,
      source: json['source'] as String,
      tags: (json['tags'] as List<dynamic>).cast<String>(),
      updatedAt: DateTime.parse(json['updated_at'] as String).toLocal(),
    );
  }
}

class TodoStatsDto {
  const TodoStatsDto({
    required this.total,
    required this.open,
    required this.inProgress,
    required this.done,
    required this.highPriority,
    required this.criticalPriority,
  });

  final int total;
  final int open;
  final int inProgress;
  final int done;
  final int highPriority;
  final int criticalPriority;

  factory TodoStatsDto.fromJson(Map<String, dynamic> json) {
    return TodoStatsDto(
      total: json['total'] as int,
      open: json['open'] as int,
      inProgress: json['in_progress'] as int,
      done: json['done'] as int,
      highPriority: json['high_priority'] as int,
      criticalPriority: json['critical_priority'] as int,
    );
  }

  factory TodoStatsDto.empty() {
    return const TodoStatsDto(
      total: 0,
      open: 0,
      inProgress: 0,
      done: 0,
      highPriority: 0,
      criticalPriority: 0,
    );
  }
}
