using System.Net.Http;
using System.Text;
using System.Text.Json;
using System.Text.Json.Serialization;

namespace AgentodoSdk;

public sealed class AgentodoClient
{
    private readonly HttpClient _httpClient;
    private readonly string _baseUrl;

    private static readonly JsonSerializerOptions JsonOptions = new()
    {
        PropertyNameCaseInsensitive = true,
    };

    public AgentodoClient(string baseUrl = "http://127.0.0.1:7331", HttpClient? httpClient = null)
    {
        _baseUrl = NormalizeBaseUrl(baseUrl);
        _httpClient = httpClient ?? new HttpClient();
    }

    public Task<HealthResponse> HealthAsync() =>
        SendAsync<HealthResponse>(HttpMethod.Get, "/health");

    public Task<TodoStats> StatsAsync() =>
        SendAsync<TodoStats>(HttpMethod.Get, "/stats");

    public Task<List<TodoItem>> ListTodosAsync(TodoListOptions? options = null)
    {
        var query = new List<string>();
        if (!string.IsNullOrWhiteSpace(options?.Status))
        {
            query.Add($"status={Uri.EscapeDataString(options.Status)}");
        }
        if (!string.IsNullOrWhiteSpace(options?.Tag))
        {
            query.Add($"tag={Uri.EscapeDataString(options.Tag)}");
        }
        if (!string.IsNullOrWhiteSpace(options?.Search))
        {
            query.Add($"search={Uri.EscapeDataString(options.Search)}");
        }
        if (!string.IsNullOrWhiteSpace(options?.Source))
        {
            query.Add($"source={Uri.EscapeDataString(options.Source)}");
        }

        var path = query.Count == 0 ? "/todos" : $"/todos?{string.Join("&", query)}";
        return SendAsync<List<TodoItem>>(HttpMethod.Get, path);
    }

    public Task<TodoItem> GetTodoAsync(string id) =>
        SendAsync<TodoItem>(HttpMethod.Get, $"/todos/{Uri.EscapeDataString(id)}");

    public Task<TodoItem> CreateTodoAsync(NewTodoRequest request) =>
        SendAsync<TodoItem>(HttpMethod.Post, "/todos", request);

    public Task<TodoItem> UpdateTodoAsync(string id, UpdateTodoRequest request) =>
        SendAsync<TodoItem>(HttpMethod.Patch, $"/todos/{Uri.EscapeDataString(id)}", request);

    public Task<DeleteTodoResponse> DeleteTodoAsync(string id) =>
        SendAsync<DeleteTodoResponse>(HttpMethod.Delete, $"/todos/{Uri.EscapeDataString(id)}");

    public Task<SeedDemoResponse> SeedDemoAsync(bool reset = false) =>
        SendAsync<SeedDemoResponse>(HttpMethod.Post, "/demo/seed", new SeedDemoRequest { Reset = reset });

    public Task<ClearCompletedResponse> ClearCompletedAsync() =>
        SendAsync<ClearCompletedResponse>(HttpMethod.Delete, "/todos/completed");

    private async Task<T> SendAsync<T>(HttpMethod method, string path, object? body = null)
    {
        using var request = new HttpRequestMessage(method, $"{_baseUrl}{path}");
        request.Headers.Accept.ParseAdd("application/json");

        if (body is not null)
        {
            request.Content = new StringContent(
                JsonSerializer.Serialize(body, JsonOptions),
                Encoding.UTF8,
                "application/json");
        }

        using var response = await _httpClient.SendAsync(request);
        var payload = await response.Content.ReadAsStringAsync();

        if (!response.IsSuccessStatusCode)
        {
            string? message = null;
            try
            {
                var errorEnvelope = JsonSerializer.Deserialize<ApiErrorEnvelope>(payload, JsonOptions);
                message = errorEnvelope?.Error?.Message;
            }
            catch
            {
            }

            throw new InvalidOperationException(message ?? payload ?? $"HTTP {(int)response.StatusCode}");
        }

        var envelope = JsonSerializer.Deserialize<ApiEnvelope<T>>(payload, JsonOptions);
        return envelope?.Data ?? throw new InvalidOperationException("The API returned an empty response.");
    }

    private static string NormalizeBaseUrl(string baseUrl)
    {
        var trimmed = baseUrl.Trim().TrimEnd('/');
        if (string.IsNullOrWhiteSpace(trimmed))
        {
            throw new InvalidOperationException("baseUrl is required.");
        }

        return trimmed;
    }
}

public sealed class ApiEnvelope<T>
{
    [JsonPropertyName("ok")]
    public bool Ok { get; set; }

    [JsonPropertyName("data")]
    public T Data { get; set; } = default!;
}

public sealed class ApiErrorEnvelope
{
    [JsonPropertyName("ok")]
    public bool Ok { get; set; }

    [JsonPropertyName("error")]
    public ApiErrorBody? Error { get; set; }
}

public sealed class ApiErrorBody
{
    [JsonPropertyName("code")]
    public string Code { get; set; } = string.Empty;

    [JsonPropertyName("message")]
    public string Message { get; set; } = string.Empty;
}

public sealed class HealthResponse
{
    [JsonPropertyName("service")]
    public string Service { get; set; } = string.Empty;

    [JsonPropertyName("version")]
    public string Version { get; set; } = string.Empty;

    [JsonPropertyName("data_file")]
    public string DataFile { get; set; } = string.Empty;
}

public sealed class TodoItem
{
    [JsonPropertyName("id")]
    public string Id { get; set; } = string.Empty;

    [JsonPropertyName("title")]
    public string Title { get; set; } = string.Empty;

    [JsonPropertyName("description")]
    public string? Description { get; set; }

    [JsonPropertyName("status")]
    public string Status { get; set; } = "open";

    [JsonPropertyName("priority")]
    public string Priority { get; set; } = "medium";

    [JsonPropertyName("source")]
    public string Source { get; set; } = "agent";

    [JsonPropertyName("tags")]
    public List<string> Tags { get; set; } = [];

    [JsonPropertyName("created_at")]
    public string CreatedAt { get; set; } = string.Empty;

    [JsonPropertyName("updated_at")]
    public string UpdatedAt { get; set; } = string.Empty;

    [JsonPropertyName("completed_at")]
    public string? CompletedAt { get; set; }
}

public sealed class TodoSourceBreakdown
{
    [JsonPropertyName("human")]
    public int Human { get; set; }

    [JsonPropertyName("agent")]
    public int Agent { get; set; }

    [JsonPropertyName("automation")]
    public int Automation { get; set; }
}

public sealed class TodoTagBreakdown
{
    [JsonPropertyName("tag")]
    public string Tag { get; set; } = string.Empty;

    [JsonPropertyName("count")]
    public int Count { get; set; }
}

public sealed class TodoStats
{
    [JsonPropertyName("total")]
    public int Total { get; set; }

    [JsonPropertyName("open")]
    public int Open { get; set; }

    [JsonPropertyName("in_progress")]
    public int InProgress { get; set; }

    [JsonPropertyName("done")]
    public int Done { get; set; }

    [JsonPropertyName("high_priority")]
    public int HighPriority { get; set; }

    [JsonPropertyName("critical_priority")]
    public int CriticalPriority { get; set; }

    [JsonPropertyName("by_source")]
    public TodoSourceBreakdown BySource { get; set; } = new();

    [JsonPropertyName("top_tags")]
    public List<TodoTagBreakdown> TopTags { get; set; } = [];
}

public sealed class TodoListOptions
{
    public string? Status { get; set; }
    public string? Tag { get; set; }
    public string? Search { get; set; }
    public string? Source { get; set; }
}

public sealed class NewTodoRequest
{
    [JsonPropertyName("title")]
    public string Title { get; set; } = string.Empty;

    [JsonPropertyName("description")]
    public string? Description { get; set; }

    [JsonPropertyName("priority")]
    public string Priority { get; set; } = "medium";

    [JsonPropertyName("tags")]
    public List<string> Tags { get; set; } = [];

    [JsonPropertyName("source")]
    public string Source { get; set; } = "agent";
}

public sealed class UpdateTodoRequest
{
    [JsonPropertyName("title")]
    public string? Title { get; set; }

    [JsonPropertyName("description")]
    public string? Description { get; set; }

    [JsonPropertyName("clear_description")]
    public bool? ClearDescription { get; set; }

    [JsonPropertyName("status")]
    public string? Status { get; set; }

    [JsonPropertyName("priority")]
    public string? Priority { get; set; }

    [JsonPropertyName("source")]
    public string? Source { get; set; }

    [JsonPropertyName("append_tags")]
    public List<string>? AppendTags { get; set; }

    [JsonPropertyName("replace_tags")]
    public List<string>? ReplaceTags { get; set; }
}

public sealed class SeedDemoRequest
{
    [JsonPropertyName("reset")]
    public bool Reset { get; set; }
}

public sealed class DeleteTodoResponse
{
    [JsonPropertyName("deleted")]
    public bool Deleted { get; set; }

    [JsonPropertyName("id")]
    public string Id { get; set; } = string.Empty;
}

public sealed class ClearCompletedResponse
{
    [JsonPropertyName("deleted")]
    public int Deleted { get; set; }
}

public sealed class SeedDemoResponse
{
    [JsonPropertyName("changed")]
    public bool Changed { get; set; }

    [JsonPropertyName("created")]
    public int Created { get; set; }

    [JsonPropertyName("todos")]
    public List<TodoItem> Todos { get; set; } = [];
}
