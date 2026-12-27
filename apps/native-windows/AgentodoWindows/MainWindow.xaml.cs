using System.Collections.ObjectModel;
using System.ComponentModel;
using System.IO;
using System.Runtime.CompilerServices;
using System.Windows;
using System.Windows.Controls;

namespace AgentodoWindows;

public partial class MainWindow : Window, INotifyPropertyChanged
{
    private readonly AgentodoApiClient _apiClient = new();
    private string? _editingId;
    private string _baseUrl = "http://127.0.0.1:7331";
    private string _search = string.Empty;
    private string _selectedStatus = "all";
    private string _selectedSource = "all";
    private string _titleInput = string.Empty;
    private string _descriptionInput = string.Empty;
    private string _tagsInput = string.Empty;
    private string _message = "Ready";
    private TodoStatsSnapshot _stats = TodoStatsSnapshot.Empty;
    private bool _isBusy;

    public MainWindow()
    {
        InitializeComponent();
        DataContext = this;
        LoadBaseUrl();
    }

    public event PropertyChangedEventHandler? PropertyChanged;

    public ObservableCollection<TodoItem> Todos { get; } = [];

    public IReadOnlyList<string> StatusOptions { get; } = ["all", "open", "in_progress", "done"];

    public IReadOnlyList<string> SourceOptions { get; } = ["all", "agent", "human", "automation"];

    public string BaseUrl
    {
        get => _baseUrl;
        set => SetField(ref _baseUrl, value);
    }

    public string Search
    {
        get => _search;
        set => SetField(ref _search, value);
    }

    public string SelectedStatus
    {
        get => _selectedStatus;
        set => SetField(ref _selectedStatus, value);
    }

    public string SelectedSource
    {
        get => _selectedSource;
        set => SetField(ref _selectedSource, value);
    }

    public string TitleInput
    {
        get => _titleInput;
        set => SetField(ref _titleInput, value);
    }

    public string DescriptionInput
    {
        get => _descriptionInput;
        set => SetField(ref _descriptionInput, value);
    }

    public string TagsInput
    {
        get => _tagsInput;
        set => SetField(ref _tagsInput, value);
    }

    public string Message
    {
        get => _message;
        set => SetField(ref _message, value);
    }

    public string EditorHeading => _editingId is null ? "Create To Do" : "Edit To Do";

    public string SaveButtonLabel => _editingId is null ? "Create" : "Save";

    public TodoStatsSnapshot Stats
    {
        get => _stats;
        set => SetField(ref _stats, value);
    }

    private string SettingsPath =>
        Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "AgentodoWindows",
            "base-url.txt");

    private bool IsBusy
    {
        get => _isBusy;
        set => _isBusy = value;
    }

    private async void Window_Loaded(object sender, RoutedEventArgs e)
    {
        await ReloadDashboardAsync("Loaded dashboard");
    }

    private async void Refresh_Click(object sender, RoutedEventArgs e)
    {
        await ReloadDashboardAsync("Refreshed dashboard");
    }

    private async void Seed_Click(object sender, RoutedEventArgs e)
    {
        await RunBusyAsync("Seeded demo data", async () =>
        {
            await _apiClient.SeedDemoAsync(CurrentBaseUrl());
            await LoadDashboardDataAsync();
        });
    }

    private async void ClearCompleted_Click(object sender, RoutedEventArgs e)
    {
        await RunBusyAsync("Cleared completed todos", async () =>
        {
            await _apiClient.ClearCompletedAsync(CurrentBaseUrl());
            await LoadDashboardDataAsync();
        });
    }

    private async void Save_Click(object sender, RoutedEventArgs e)
    {
        var trimmedTitle = TitleInput.Trim();
        if (string.IsNullOrWhiteSpace(trimmedTitle))
        {
            Message = "Title is required.";
            return;
        }

        await RunBusyAsync(_editingId is null ? "Created todo" : "Saved changes", async () =>
        {
            if (_editingId is null)
            {
                await _apiClient.CreateTodoAsync(CurrentBaseUrl(), trimmedTitle, DescriptionInput, ParseTags());
            }
            else
            {
                await _apiClient.UpdateTodoAsync(CurrentBaseUrl(), _editingId, trimmedTitle, DescriptionInput, ParseTags());
            }

            ClearEditor();
            await LoadDashboardDataAsync();
        });
    }

    private void CancelEdit_Click(object sender, RoutedEventArgs e)
    {
        ClearEditor();
        Message = "Edit canceled";
    }

    private async void FilterChanged(object sender, SelectionChangedEventArgs e)
    {
        if (!IsLoaded)
        {
            return;
        }

        await ReloadDashboardAsync("Updated filters");
    }

    private void Edit_Click(object sender, RoutedEventArgs e)
    {
        if (ResolveTodo(sender) is not { } todo)
        {
            return;
        }

        _editingId = todo.Id;
        TitleInput = todo.Title;
        DescriptionInput = todo.Description ?? string.Empty;
        TagsInput = string.Join(", ", todo.Tags);
        OnPropertyChanged(nameof(EditorHeading));
        OnPropertyChanged(nameof(SaveButtonLabel));
        Message = $"Editing {todo.Title}";
    }

    private async void Delete_Click(object sender, RoutedEventArgs e)
    {
        if (ResolveTodo(sender) is not { } todo)
        {
            return;
        }

        await RunBusyAsync("Deleted todo", async () =>
        {
            await _apiClient.DeleteTodoAsync(CurrentBaseUrl(), todo.Id);
            if (_editingId == todo.Id)
            {
                ClearEditor();
            }

            await LoadDashboardDataAsync();
        });
    }

    private async void Start_Click(object sender, RoutedEventArgs e)
    {
        await ChangeStatusAsync(sender, "in_progress", "Started todo");
    }

    private async void Done_Click(object sender, RoutedEventArgs e)
    {
        await ChangeStatusAsync(sender, "done", "Marked todo as done");
    }

    private async void Reopen_Click(object sender, RoutedEventArgs e)
    {
        await ChangeStatusAsync(sender, "open", "Reopened todo");
    }

    private async Task ChangeStatusAsync(object sender, string status, string successMessage)
    {
        if (ResolveTodo(sender) is not { } todo)
        {
            return;
        }

        await RunBusyAsync(successMessage, async () =>
        {
            await _apiClient.UpdateStatusAsync(CurrentBaseUrl(), todo.Id, status);
            await LoadDashboardDataAsync();
        });
    }

    private async Task ReloadDashboardAsync(string successMessage)
    {
        await RunBusyAsync(successMessage, LoadDashboardDataAsync);
    }

    private async Task LoadDashboardDataAsync()
    {
        SaveBaseUrl();
        Stats = await _apiClient.GetStatsAsync(CurrentBaseUrl());
        var todos = await _apiClient.GetTodosAsync(CurrentBaseUrl(), Search, SelectedStatus, SelectedSource);
        Todos.Clear();
        foreach (var todo in todos)
        {
            Todos.Add(todo);
        }
    }

    private async Task RunBusyAsync(string successMessage, Func<Task> action)
    {
        if (IsBusy)
        {
            return;
        }

        IsBusy = true;
        try
        {
            await action();
            Message = successMessage;
        }
        catch (Exception error)
        {
            Message = error.Message;
        }
        finally
        {
            IsBusy = false;
        }
    }

    private List<string> ParseTags() =>
        TagsInput
            .Split(',', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries)
            .Where(tag => !string.IsNullOrWhiteSpace(tag))
            .ToList();

    private TodoItem? ResolveTodo(object sender) =>
        sender is FrameworkElement { Tag: TodoItem todo } ? todo : null;

    private void ClearEditor()
    {
        _editingId = null;
        TitleInput = string.Empty;
        DescriptionInput = string.Empty;
        TagsInput = string.Empty;
        OnPropertyChanged(nameof(EditorHeading));
        OnPropertyChanged(nameof(SaveButtonLabel));
    }

    private string CurrentBaseUrl()
    {
        var trimmed = BaseUrl.Trim().TrimEnd('/');
        if (string.IsNullOrWhiteSpace(trimmed))
        {
            throw new InvalidOperationException("Base URL is required.");
        }

        return trimmed;
    }

    private void LoadBaseUrl()
    {
        if (File.Exists(SettingsPath))
        {
            BaseUrl = File.ReadAllText(SettingsPath).Trim();
        }
    }

    private void SaveBaseUrl()
    {
        var directory = Path.GetDirectoryName(SettingsPath);
        if (!string.IsNullOrWhiteSpace(directory))
        {
            Directory.CreateDirectory(directory);
        }

        File.WriteAllText(SettingsPath, CurrentBaseUrl());
    }

    private bool SetField<T>(ref T field, T value, [CallerMemberName] string? propertyName = null)
    {
        if (EqualityComparer<T>.Default.Equals(field, value))
        {
            return false;
        }

        field = value;
        OnPropertyChanged(propertyName);
        return true;
    }

    private void OnPropertyChanged([CallerMemberName] string? propertyName = null)
    {
        PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(propertyName));
    }
}
