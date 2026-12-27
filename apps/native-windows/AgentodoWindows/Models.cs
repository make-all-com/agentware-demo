using System.Text.Json.Serialization;

namespace AgentodoWindows;

public sealed class ApiEnvelope<T>
{
    [JsonPropertyName("ok")]
    public bool Ok { get; set; }

    [JsonPropertyName("data")]
    public T Data { get; set; } = default!;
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

    [JsonIgnore]
    public string DescriptionText => string.IsNullOrWhiteSpace(Description) ? "No description" : Description!;

    [JsonIgnore]
    public string MetadataLine => $"{Priority} priority  •  {Source} source";

    [JsonIgnore]
    public string TagSummary => Tags.Count == 0 ? "No tags" : string.Join("  ", Tags.Select(tag => $"#{tag}"));
}

public sealed class SourceBreakdown
{
    [JsonPropertyName("human")]
    public int Human { get; set; }

    [JsonPropertyName("agent")]
    public int Agent { get; set; }

    [JsonPropertyName("automation")]
    public int Automation { get; set; }
}

public sealed class TagBucket
{
    [JsonPropertyName("tag")]
    public string Tag { get; set; } = string.Empty;

    [JsonPropertyName("count")]
    public int Count { get; set; }
}

public sealed class TodoStatsSnapshot
{
    public static TodoStatsSnapshot Empty { get; } = new();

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
    public SourceBreakdown BySource { get; set; } = new();

    [JsonPropertyName("top_tags")]
    public List<TagBucket> TopTags { get; set; } = [];

    [JsonIgnore]
    public string SourceSummary => $"human {BySource.Human} · agent {BySource.Agent} · automation {BySource.Automation}";

    [JsonIgnore]
    public string TopTagsSummary => TopTags.Count == 0
        ? "No tag hotspots yet"
        : string.Join("   ", TopTags.Select(bucket => $"#{bucket.Tag}({bucket.Count})"));
}
