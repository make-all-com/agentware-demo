using System.Net.Http;
using System.Text;
using System.Text.Json;

namespace AgentodoWindows;

public sealed class AgentodoApiClient
{
    private readonly HttpClient _httpClient = new();

    private static readonly JsonSerializerOptions JsonOptions = new()
    {
        PropertyNameCaseInsensitive = true,
    };

    public async Task<TodoStatsSnapshot> GetStatsAsync(string baseUrl)
    {
        var envelope = await SendAsync<ApiEnvelope<TodoStatsSnapshot>>(baseUrl, HttpMethod.Get, "/stats");
        return envelope.Data;
    }

    public async Task<List<TodoItem>> GetTodosAsync(string baseUrl, string search, string status, string source)
    {
        var query = new List<string>();

        if (!string.IsNullOrWhiteSpace(search))
        {
            query.Add($"search={Uri.EscapeDataString(search.Trim())}");
        }

        if (!string.Equals(status, "all", StringComparison.OrdinalIgnoreCase))
        {
            query.Add($"status={Uri.EscapeDataString(status)}");
        }

        if (!string.Equals(source, "all", StringComparison.OrdinalIgnoreCase))
        {
            query.Add($"source={Uri.EscapeDataString(source)}");
        }

        var path = query.Count == 0 ? "/todos" : $"/todos?{string.Join("&", query)}";
        var envelope = await SendAsync<ApiEnvelope<List<TodoItem>>>(baseUrl, HttpMethod.Get, path);
        return envelope.Data;
    }

    public Task CreateTodoAsync(string baseUrl, string title, string description, IReadOnlyList<string> tags)
    {
        var payload = new Dictionary<string, object?>
        {
            ["title"] = title,
            ["priority"] = "medium",
            ["source"] = "agent",
            ["tags"] = tags,
        };

        if (!string.IsNullOrWhiteSpace(description))
        {
            payload["description"] = description.Trim();
        }

        return SendNoContentAsync(baseUrl, HttpMethod.Post, "/todos", payload);
    }

    public Task UpdateTodoAsync(string baseUrl, string id, string title, string description, IReadOnlyList<string> tags)
    {
        var trimmedDescription = description.Trim();
        var payload = new Dictionary<string, object?>
        {
            ["title"] = title,
            ["priority"] = "medium",
            ["source"] = "agent",
            ["clear_description"] = string.IsNullOrWhiteSpace(trimmedDescription),
            ["replace_tags"] = tags,
        };

        if (!string.IsNullOrWhiteSpace(trimmedDescription))
        {
            payload["description"] = trimmedDescription;
        }

        return SendNoContentAsync(baseUrl, HttpMethod.Patch, $"/todos/{id}", payload);
    }

    public Task UpdateStatusAsync(string baseUrl, string id, string status)
    {
        return SendNoContentAsync(
            baseUrl,
            HttpMethod.Patch,
            $"/todos/{id}",
            new Dictionary<string, object?> { ["status"] = status });
    }

    public Task DeleteTodoAsync(string baseUrl, string id)
    {
        return SendNoContentAsync(baseUrl, HttpMethod.Delete, $"/todos/{id}");
    }

    public Task SeedDemoAsync(string baseUrl)
    {
        return SendNoContentAsync(
            baseUrl,
            HttpMethod.Post,
            "/demo/seed",
            new Dictionary<string, object?> { ["reset"] = false });
    }

    public Task ClearCompletedAsync(string baseUrl)
    {
        return SendNoContentAsync(baseUrl, HttpMethod.Delete, "/todos/completed");
    }

    private async Task SendNoContentAsync(string baseUrl, HttpMethod method, string path, object? body = null)
    {
        _ = await SendAsync<JsonElement>(baseUrl, method, path, body);
    }

    private async Task<T> SendAsync<T>(string baseUrl, HttpMethod method, string path, object? body = null)
    {
        var request = new HttpRequestMessage(method, NormalizeBaseUrl(baseUrl) + path);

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
            throw new InvalidOperationException(string.IsNullOrWhiteSpace(payload)
                ? $"HTTP {(int)response.StatusCode}"
                : payload);
        }

        var result = JsonSerializer.Deserialize<T>(payload, JsonOptions);
        return result ?? throw new InvalidOperationException("The API returned an empty response.");
    }

    private static string NormalizeBaseUrl(string baseUrl)
    {
        var trimmed = baseUrl.Trim().TrimEnd('/');
        if (string.IsNullOrWhiteSpace(trimmed))
        {
            throw new InvalidOperationException("Base URL is required.");
        }

        return trimmed;
    }
}
