use glib::{ControlFlow, Priority};
use gtk::prelude::*;
use gtk::{
    Application, ApplicationWindow, Box as GtkBox, Button, ComboBoxText, Entry, Frame, Label,
    ListBox, ListBoxRow, Orientation, PolicyType, ScrolledWindow, SelectionMode, TextView,
    WrapMode,
};
use reqwest::{Method, blocking::Client};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::thread;
use std::time::Duration;

const APP_ID: &str = "com.agentware.agentodo.native_linux";
const DEFAULT_BASE_URL: &str = "http://127.0.0.1:7331";

#[derive(Debug, Clone, Deserialize)]
struct ApiEnvelope<T> {
    data: T,
}

#[derive(Debug, Clone, Deserialize)]
struct TodoItem {
    id: String,
    title: String,
    description: Option<String>,
    status: String,
    priority: String,
    source: String,
    tags: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct SourceBreakdown {
    human: usize,
    agent: usize,
    automation: usize,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct TagBucket {
    tag: String,
    count: usize,
}

#[derive(Debug, Clone, Deserialize, Default)]
struct TodoStats {
    total: usize,
    open: usize,
    in_progress: usize,
    done: usize,
    high_priority: usize,
    critical_priority: usize,
    by_source: SourceBreakdown,
    top_tags: Vec<TagBucket>,
}

#[derive(Debug, Clone, Default)]
struct Filters {
    base_url: String,
    search: String,
    status: String,
    source: String,
}

#[derive(Debug, Clone)]
struct SubmitPayload {
    editing_id: Option<String>,
    title: String,
    description: String,
    tags: Vec<String>,
}

#[derive(Debug, Clone)]
enum WorkerAction {
    Refresh(Filters),
    Submit {
        filters: Filters,
        payload: SubmitPayload,
    },
    Seed(Filters),
    ClearCompleted(Filters),
    UpdateStatus {
        filters: Filters,
        id: String,
        status: String,
    },
    Delete {
        filters: Filters,
        id: String,
        clear_editor: bool,
    },
}

#[derive(Debug, Clone)]
struct ActionOutcome {
    success_message: String,
    stats: TodoStats,
    todos: Vec<TodoItem>,
    clear_editor: bool,
}

#[derive(Debug, Clone)]
enum AppMessage {
    Completed(Result<ActionOutcome, String>),
}

#[derive(Debug, Default)]
struct UiState {
    editing_id: Option<String>,
    todos: Vec<TodoItem>,
}

#[derive(Clone)]
struct Widgets {
    window: ApplicationWindow,
    base_url_entry: Entry,
    search_entry: Entry,
    status_combo: ComboBoxText,
    source_combo: ComboBoxText,
    refresh_button: Button,
    seed_button: Button,
    clear_button: Button,
    editor_heading: Label,
    title_entry: Entry,
    description_view: TextView,
    tags_entry: Entry,
    submit_button: Button,
    cancel_button: Button,
    message_label: Label,
    total_label: Label,
    open_label: Label,
    in_progress_label: Label,
    done_label: Label,
    high_label: Label,
    critical_label: Label,
    source_label: Label,
    top_tags_label: Label,
    list_box: ListBox,
}

struct ApiClient {
    base_url: String,
    client: Client,
}

impl ApiClient {
    fn new(base_url: String) -> Result<Self, String> {
        let client = Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|error| error.to_string())?;

        Ok(Self {
            base_url: normalize_base_url(&base_url)?,
            client,
        })
    }

    fn fetch_stats(&self) -> Result<TodoStats, String> {
        self.request(Method::GET, "/stats", None)
    }

    fn fetch_todos(&self, filters: &Filters) -> Result<Vec<TodoItem>, String> {
        let mut query = Vec::new();

        if !filters.search.trim().is_empty() {
            query.push(format!(
                "search={}",
                urlencoding::encode(filters.search.trim())
            ));
        }

        if filters.status != "all" {
            query.push(format!("status={}", urlencoding::encode(&filters.status)));
        }

        if filters.source != "all" {
            query.push(format!("source={}", urlencoding::encode(&filters.source)));
        }

        let path = if query.is_empty() {
            "/todos".to_string()
        } else {
            format!("/todos?{}", query.join("&"))
        };

        self.request(Method::GET, &path, None)
    }

    fn create_todo(&self, payload: &SubmitPayload) -> Result<(), String> {
        let mut body = Map::new();
        body.insert("title".into(), Value::String(payload.title.clone()));
        body.insert("priority".into(), Value::String("medium".into()));
        body.insert("source".into(), Value::String("agent".into()));
        body.insert("tags".into(), json!(payload.tags));

        if !payload.description.trim().is_empty() {
            body.insert(
                "description".into(),
                Value::String(payload.description.trim().to_string()),
            );
        }

        self.request_unit(Method::POST, "/todos", Some(Value::Object(body)))
    }

    fn update_todo(&self, payload: &SubmitPayload) -> Result<(), String> {
        let editing_id = payload
            .editing_id
            .as_ref()
            .ok_or_else(|| "Missing editing id".to_string())?;
        let trimmed_description = payload.description.trim();
        let mut body = Map::new();
        body.insert("title".into(), Value::String(payload.title.clone()));
        body.insert("priority".into(), Value::String("medium".into()));
        body.insert("source".into(), Value::String("agent".into()));
        body.insert(
            "clear_description".into(),
            Value::Bool(trimmed_description.is_empty()),
        );
        body.insert("replace_tags".into(), json!(payload.tags));

        if !trimmed_description.is_empty() {
            body.insert(
                "description".into(),
                Value::String(trimmed_description.to_string()),
            );
        }

        self.request_unit(
            Method::PATCH,
            &format!("/todos/{editing_id}"),
            Some(Value::Object(body)),
        )
    }

    fn update_status(&self, id: &str, status: &str) -> Result<(), String> {
        self.request_unit(
            Method::PATCH,
            &format!("/todos/{id}"),
            Some(json!({ "status": status })),
        )
    }

    fn delete_todo(&self, id: &str) -> Result<(), String> {
        self.request_unit(Method::DELETE, &format!("/todos/{id}"), None)
    }

    fn seed_demo(&self) -> Result<(), String> {
        self.request_unit(Method::POST, "/demo/seed", Some(json!({ "reset": false })))
    }

    fn clear_completed(&self) -> Result<(), String> {
        self.request_unit(Method::DELETE, "/todos/completed", None)
    }

    fn request_unit(&self, method: Method, path: &str, body: Option<Value>) -> Result<(), String> {
        let _: Value = self.request(method, path, body)?;
        Ok(())
    }

    fn request<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
    ) -> Result<T, String> {
        let url = format!("{}{}", self.base_url, path);
        let mut request = self
            .client
            .request(method, &url)
            .header("Accept", "application/json");

        if let Some(body) = body {
            request = request.json(&body);
        }

        let response = request.send().map_err(|error| error.to_string())?;
        let status = response.status();
        let payload = response.text().map_err(|error| error.to_string())?;

        if !status.is_success() {
            return Err(if payload.trim().is_empty() {
                format!("HTTP {}", status.as_u16())
            } else {
                payload
            });
        }

        let envelope: ApiEnvelope<T> = serde_json::from_str(&payload)
            .map_err(|error| format!("Failed to decode API response: {error}"))?;
        Ok(envelope.data)
    }
}

fn main() {
    let app = Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run();
}

fn build_ui(app: &Application) {
    let base_url = load_saved_base_url();
    let state = Rc::new(RefCell::new(UiState::default()));

    let window = ApplicationWindow::builder()
        .application(app)
        .title("Agent To Do Native Linux")
        .default_width(1400)
        .default_height(920)
        .build();

    let root = GtkBox::new(Orientation::Horizontal, 20);
    root.set_margin_top(20);
    root.set_margin_bottom(20);
    root.set_margin_start(20);
    root.set_margin_end(20);

    let sidebar = GtkBox::new(Orientation::Vertical, 18);
    let content = GtkBox::new(Orientation::Vertical, 18);

    let sidebar_scroll = ScrolledWindow::new();
    sidebar_scroll.set_policy(PolicyType::Never, PolicyType::Automatic);
    sidebar_scroll.set_min_content_width(340);
    sidebar_scroll.set_child(Some(&sidebar));

    let content_scroll = ScrolledWindow::new();
    content_scroll.set_policy(PolicyType::Never, PolicyType::Automatic);
    content_scroll.set_child(Some(&content));
    content_scroll.set_hexpand(true);

    root.append(&sidebar_scroll);
    root.append(&content_scroll);
    window.set_child(Some(&root));

    let intro_frame = Frame::new(Some("Connection"));
    let intro_box = GtkBox::new(Orientation::Vertical, 10);
    intro_box.set_margin_top(14);
    intro_box.set_margin_bottom(14);
    intro_box.set_margin_start(14);
    intro_box.set_margin_end(14);

    let intro_label = wrap_label(
        "Native GTK dashboard powered by the same local API used by CLI, Electron, Tauri, Flutter and Harmony demos.",
    );
    let base_url_entry = Entry::new();
    base_url_entry.set_text(&base_url);
    base_url_entry.set_placeholder_text(Some("http://127.0.0.1:7331"));

    let refresh_button = Button::with_label("Refresh");
    let seed_button = Button::with_label("Seed Demo");
    let clear_button = Button::with_label("Clear Completed");

    intro_box.append(&intro_label);
    intro_box.append(&field_label("Base URL"));
    intro_box.append(&base_url_entry);
    intro_box.append(&refresh_button);
    intro_box.append(&seed_button);
    intro_box.append(&clear_button);
    intro_frame.set_child(Some(&intro_box));
    sidebar.append(&intro_frame);

    let filters_frame = Frame::new(Some("Filters"));
    let filters_box = GtkBox::new(Orientation::Vertical, 10);
    filters_box.set_margin_top(14);
    filters_box.set_margin_bottom(14);
    filters_box.set_margin_start(14);
    filters_box.set_margin_end(14);

    let search_entry = Entry::new();
    search_entry.set_placeholder_text(Some("Search"));

    let status_combo = ComboBoxText::new();
    for option in ["all", "open", "in_progress", "done"] {
        status_combo.append(Some(option), option);
    }
    status_combo.set_active_id(Some("all"));

    let source_combo = ComboBoxText::new();
    for option in ["all", "agent", "human", "automation"] {
        source_combo.append(Some(option), option);
    }
    source_combo.set_active_id(Some("all"));

    filters_box.append(&field_label("Search"));
    filters_box.append(&search_entry);
    filters_box.append(&field_label("Status"));
    filters_box.append(&status_combo);
    filters_box.append(&field_label("Source"));
    filters_box.append(&source_combo);
    filters_frame.set_child(Some(&filters_box));
    sidebar.append(&filters_frame);

    let stats_frame = Frame::new(Some("Stats"));
    let stats_box = GtkBox::new(Orientation::Vertical, 8);
    stats_box.set_margin_top(14);
    stats_box.set_margin_bottom(14);
    stats_box.set_margin_start(14);
    stats_box.set_margin_end(14);

    let total_label = value_label("Total: 0");
    let open_label = value_label("Open: 0");
    let in_progress_label = value_label("In Progress: 0");
    let done_label = value_label("Done: 0");
    let high_label = value_label("High: 0");
    let critical_label = value_label("Critical: 0");
    let source_label = wrap_label("Source mix: human 0 · agent 0 · automation 0");
    let top_tags_label = wrap_label("Top tags: none yet");

    stats_box.append(&total_label);
    stats_box.append(&open_label);
    stats_box.append(&in_progress_label);
    stats_box.append(&done_label);
    stats_box.append(&high_label);
    stats_box.append(&critical_label);
    stats_box.append(&source_label);
    stats_box.append(&top_tags_label);
    stats_frame.set_child(Some(&stats_box));
    sidebar.append(&stats_frame);

    let editor_frame = Frame::new(Some("Editor"));
    let editor_box = GtkBox::new(Orientation::Vertical, 10);
    editor_box.set_margin_top(16);
    editor_box.set_margin_bottom(16);
    editor_box.set_margin_start(16);
    editor_box.set_margin_end(16);

    let editor_heading = heading_label("Create To Do");
    let editor_hint =
        wrap_label("Create or edit tasks by calling POST /todos and PATCH /todos/{id}.");
    let title_entry = Entry::new();
    title_entry.set_placeholder_text(Some("Title"));
    let description_view = TextView::new();
    description_view.set_wrap_mode(WrapMode::WordChar);
    description_view.set_vexpand(false);
    description_view.set_size_request(-1, 120);
    let tags_entry = Entry::new();
    tags_entry.set_placeholder_text(Some("Tags (comma separated)"));
    let submit_button = Button::with_label("Create");
    let cancel_button = Button::with_label("Cancel Edit");

    editor_box.append(&editor_heading);
    editor_box.append(&editor_hint);
    editor_box.append(&field_label("Title"));
    editor_box.append(&title_entry);
    editor_box.append(&field_label("Description"));
    editor_box.append(&description_view);
    editor_box.append(&field_label("Tags"));
    editor_box.append(&tags_entry);
    editor_box.append(&submit_button);
    editor_box.append(&cancel_button);
    editor_frame.set_child(Some(&editor_box));
    content.append(&editor_frame);

    let message_frame = Frame::new(Some("Status"));
    let message_box = GtkBox::new(Orientation::Vertical, 8);
    message_box.set_margin_top(14);
    message_box.set_margin_bottom(14);
    message_box.set_margin_start(14);
    message_box.set_margin_end(14);
    let message_label = wrap_label("Ready");
    message_box.append(&message_label);
    message_frame.set_child(Some(&message_box));
    content.append(&message_frame);

    let list_frame = Frame::new(Some("To Do List"));
    let list_box = ListBox::new();
    list_box.set_selection_mode(SelectionMode::None);
    let list_scroll = ScrolledWindow::new();
    list_scroll.set_policy(PolicyType::Never, PolicyType::Automatic);
    list_scroll.set_child(Some(&list_box));
    list_scroll.set_vexpand(true);
    let list_box_outer = GtkBox::new(Orientation::Vertical, 12);
    list_box_outer.set_margin_top(16);
    list_box_outer.set_margin_bottom(16);
    list_box_outer.set_margin_start(16);
    list_box_outer.set_margin_end(16);
    list_box_outer.append(&wrap_label(
        "Each row below is backed by the same JSON contract consumed by the other demos in this repository.",
    ));
    list_box_outer.append(&list_scroll);
    list_frame.set_child(Some(&list_box_outer));
    content.append(&list_frame);

    let widgets = Widgets {
        window: window.clone(),
        base_url_entry: base_url_entry.clone(),
        search_entry: search_entry.clone(),
        status_combo: status_combo.clone(),
        source_combo: source_combo.clone(),
        refresh_button: refresh_button.clone(),
        seed_button: seed_button.clone(),
        clear_button: clear_button.clone(),
        editor_heading: editor_heading.clone(),
        title_entry: title_entry.clone(),
        description_view: description_view.clone(),
        tags_entry: tags_entry.clone(),
        submit_button: submit_button.clone(),
        cancel_button: cancel_button.clone(),
        message_label: message_label.clone(),
        total_label: total_label.clone(),
        open_label: open_label.clone(),
        in_progress_label: in_progress_label.clone(),
        done_label: done_label.clone(),
        high_label: high_label.clone(),
        critical_label: critical_label.clone(),
        source_label: source_label.clone(),
        top_tags_label: top_tags_label.clone(),
        list_box: list_box.clone(),
    };

    let (sender, receiver) = glib::MainContext::channel(Priority::default());

    let widgets_for_receiver = widgets.clone();
    let state_for_receiver = state.clone();
    let sender_for_receiver = sender.clone();
    receiver.attach(None, move |message| {
        match message {
            AppMessage::Completed(result) => {
                set_busy(&widgets_for_receiver, false);

                match result {
                    Ok(outcome) => {
                        apply_outcome(
                            &widgets_for_receiver,
                            &state_for_receiver,
                            &sender_for_receiver,
                            outcome,
                        );
                    }
                    Err(error) => set_message(&widgets_for_receiver, &error),
                }
            }
        }

        ControlFlow::Continue
    });

    connect_handlers(&widgets, &state, &sender);

    window.present();
    dispatch_action(
        &widgets,
        &sender,
        WorkerAction::Refresh(collect_filters(&widgets)),
    );
}

fn connect_handlers(
    widgets: &Widgets,
    state: &Rc<RefCell<UiState>>,
    sender: &glib::Sender<AppMessage>,
) {
    let widgets_for_refresh = widgets.clone();
    let sender_for_refresh = sender.clone();
    widgets.refresh_button.connect_clicked(move |_| {
        let filters = collect_filters(&widgets_for_refresh);
        dispatch_action(
            &widgets_for_refresh,
            &sender_for_refresh,
            WorkerAction::Refresh(filters),
        );
    });

    let widgets_for_seed = widgets.clone();
    let sender_for_seed = sender.clone();
    widgets.seed_button.connect_clicked(move |_| {
        let filters = collect_filters(&widgets_for_seed);
        dispatch_action(
            &widgets_for_seed,
            &sender_for_seed,
            WorkerAction::Seed(filters),
        );
    });

    let widgets_for_clear = widgets.clone();
    let sender_for_clear = sender.clone();
    widgets.clear_button.connect_clicked(move |_| {
        let filters = collect_filters(&widgets_for_clear);
        dispatch_action(
            &widgets_for_clear,
            &sender_for_clear,
            WorkerAction::ClearCompleted(filters),
        );
    });

    let widgets_for_submit = widgets.clone();
    let state_for_submit = state.clone();
    let sender_for_submit = sender.clone();
    widgets.submit_button.connect_clicked(move |_| {
        let title = widgets_for_submit.title_entry.text().trim().to_string();
        if title.is_empty() {
            set_message(&widgets_for_submit, "Title is required");
            return;
        }

        let payload = SubmitPayload {
            editing_id: state_for_submit.borrow().editing_id.clone(),
            title,
            description: description_text(&widgets_for_submit.description_view),
            tags: split_tags(&widgets_for_submit.tags_entry.text()),
        };
        let filters = collect_filters(&widgets_for_submit);
        dispatch_action(
            &widgets_for_submit,
            &sender_for_submit,
            WorkerAction::Submit { filters, payload },
        );
    });

    let widgets_for_cancel = widgets.clone();
    let state_for_cancel = state.clone();
    widgets.cancel_button.connect_clicked(move |_| {
        clear_editor(&widgets_for_cancel, &state_for_cancel);
        set_message(&widgets_for_cancel, "Edit canceled");
    });

    let widgets_for_search = widgets.clone();
    let sender_for_search = sender.clone();
    widgets.search_entry.connect_activate(move |_| {
        let filters = collect_filters(&widgets_for_search);
        dispatch_action(
            &widgets_for_search,
            &sender_for_search,
            WorkerAction::Refresh(filters),
        );
    });

    let widgets_for_base_url = widgets.clone();
    let sender_for_base_url = sender.clone();
    widgets.base_url_entry.connect_activate(move |_| {
        let filters = collect_filters(&widgets_for_base_url);
        dispatch_action(
            &widgets_for_base_url,
            &sender_for_base_url,
            WorkerAction::Refresh(filters),
        );
    });

    let widgets_for_status = widgets.clone();
    let sender_for_status = sender.clone();
    widgets.status_combo.connect_changed(move |_| {
        let filters = collect_filters(&widgets_for_status);
        dispatch_action(
            &widgets_for_status,
            &sender_for_status,
            WorkerAction::Refresh(filters),
        );
    });

    let widgets_for_source = widgets.clone();
    let sender_for_source = sender.clone();
    widgets.source_combo.connect_changed(move |_| {
        let filters = collect_filters(&widgets_for_source);
        dispatch_action(
            &widgets_for_source,
            &sender_for_source,
            WorkerAction::Refresh(filters),
        );
    });
}

fn dispatch_action(widgets: &Widgets, sender: &glib::Sender<AppMessage>, action: WorkerAction) {
    let base_url = match &action {
        WorkerAction::Refresh(filters)
        | WorkerAction::Seed(filters)
        | WorkerAction::ClearCompleted(filters)
        | WorkerAction::Submit { filters, .. }
        | WorkerAction::UpdateStatus { filters, .. }
        | WorkerAction::Delete { filters, .. } => filters.base_url.clone(),
    };

    if let Err(error) = save_base_url(&base_url) {
        set_message(widgets, &format!("Failed to save Base URL: {error}"));
    }

    set_busy(widgets, true);
    let sender = sender.clone();
    thread::spawn(move || {
        let _ = sender.send(AppMessage::Completed(execute_action(action)));
    });
}

fn execute_action(action: WorkerAction) -> Result<ActionOutcome, String> {
    match action {
        WorkerAction::Refresh(filters) => {
            let client = ApiClient::new(filters.base_url.clone())?;
            let stats = client.fetch_stats()?;
            let todos = client.fetch_todos(&filters)?;
            Ok(ActionOutcome {
                success_message: "Refreshed dashboard".into(),
                stats,
                todos,
                clear_editor: false,
            })
        }
        WorkerAction::Submit { filters, payload } => {
            let client = ApiClient::new(filters.base_url.clone())?;
            if payload.editing_id.is_some() {
                client.update_todo(&payload)?;
            } else {
                client.create_todo(&payload)?;
            }

            let stats = client.fetch_stats()?;
            let todos = client.fetch_todos(&filters)?;
            Ok(ActionOutcome {
                success_message: if payload.editing_id.is_some() {
                    "Saved changes".into()
                } else {
                    "Created todo".into()
                },
                stats,
                todos,
                clear_editor: true,
            })
        }
        WorkerAction::Seed(filters) => {
            let client = ApiClient::new(filters.base_url.clone())?;
            client.seed_demo()?;
            let stats = client.fetch_stats()?;
            let todos = client.fetch_todos(&filters)?;
            Ok(ActionOutcome {
                success_message: "Seeded demo data".into(),
                stats,
                todos,
                clear_editor: false,
            })
        }
        WorkerAction::ClearCompleted(filters) => {
            let client = ApiClient::new(filters.base_url.clone())?;
            client.clear_completed()?;
            let stats = client.fetch_stats()?;
            let todos = client.fetch_todos(&filters)?;
            Ok(ActionOutcome {
                success_message: "Cleared completed todos".into(),
                stats,
                todos,
                clear_editor: false,
            })
        }
        WorkerAction::UpdateStatus {
            filters,
            id,
            status,
        } => {
            let client = ApiClient::new(filters.base_url.clone())?;
            client.update_status(&id, &status)?;
            let stats = client.fetch_stats()?;
            let todos = client.fetch_todos(&filters)?;
            Ok(ActionOutcome {
                success_message: "Updated status".into(),
                stats,
                todos,
                clear_editor: false,
            })
        }
        WorkerAction::Delete {
            filters,
            id,
            clear_editor,
        } => {
            let client = ApiClient::new(filters.base_url.clone())?;
            client.delete_todo(&id)?;
            let stats = client.fetch_stats()?;
            let todos = client.fetch_todos(&filters)?;
            Ok(ActionOutcome {
                success_message: "Deleted todo".into(),
                stats,
                todos,
                clear_editor,
            })
        }
    }
}

fn apply_outcome(
    widgets: &Widgets,
    state: &Rc<RefCell<UiState>>,
    sender: &glib::Sender<AppMessage>,
    outcome: ActionOutcome,
) {
    if outcome.clear_editor {
        clear_editor(widgets, state);
    }

    update_stats(widgets, &outcome.stats);
    {
        let mut ui_state = state.borrow_mut();
        ui_state.todos = outcome.todos;
    }
    render_todos(widgets, state, sender);
    set_message(widgets, &outcome.success_message);
}

fn render_todos(
    widgets: &Widgets,
    state: &Rc<RefCell<UiState>>,
    sender: &glib::Sender<AppMessage>,
) {
    while let Some(child) = widgets.list_box.first_child() {
        widgets.list_box.remove(&child);
    }

    let todos = state.borrow().todos.clone();
    if todos.is_empty() {
        let row = ListBoxRow::new();
        row.set_child(Some(&wrap_label(
            "No to dos yet. Create one above or seed demo data.",
        )));
        widgets.list_box.append(&row);
        return;
    }

    for todo in todos {
        let row = build_todo_row(todo, widgets, state, sender);
        widgets.list_box.append(&row);
    }
}

fn build_todo_row(
    todo: TodoItem,
    widgets: &Widgets,
    state: &Rc<RefCell<UiState>>,
    sender: &glib::Sender<AppMessage>,
) -> ListBoxRow {
    let row = ListBoxRow::new();
    let card = GtkBox::new(Orientation::Vertical, 8);
    card.set_margin_top(12);
    card.set_margin_bottom(12);

    let title = heading_label(&todo.title);
    let status = Label::new(Some(&format!("status: {}", todo.status)));
    status.set_xalign(0.0);

    let metadata = wrap_label(&format!(
        "{} priority · {} source",
        todo.priority, todo.source
    ));
    let description = wrap_label(
        todo.description
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or("No description"),
    );
    let tags = wrap_label(if todo.tags.is_empty() {
        "No tags"
    } else {
        &todo
            .tags
            .iter()
            .map(|tag| format!("#{tag}"))
            .collect::<Vec<_>>()
            .join("  ")
    });

    let actions = GtkBox::new(Orientation::Horizontal, 8);
    let start_button = Button::with_label("Start");
    let done_button = Button::with_label("Done");
    let reopen_button = Button::with_label("Reopen");
    let edit_button = Button::with_label("Edit");
    let delete_button = Button::with_label("Delete");

    start_button.set_sensitive(todo.status == "open");
    done_button.set_sensitive(todo.status != "done");
    reopen_button.set_sensitive(todo.status != "open");

    let widgets_for_start = widgets.clone();
    let sender_for_start = sender.clone();
    let id_for_start = todo.id.clone();
    start_button.connect_clicked(move |_| {
        let filters = collect_filters(&widgets_for_start);
        dispatch_action(
            &widgets_for_start,
            &sender_for_start,
            WorkerAction::UpdateStatus {
                filters,
                id: id_for_start.clone(),
                status: "in_progress".into(),
            },
        );
    });

    let widgets_for_done = widgets.clone();
    let sender_for_done = sender.clone();
    let id_for_done = todo.id.clone();
    done_button.connect_clicked(move |_| {
        let filters = collect_filters(&widgets_for_done);
        dispatch_action(
            &widgets_for_done,
            &sender_for_done,
            WorkerAction::UpdateStatus {
                filters,
                id: id_for_done.clone(),
                status: "done".into(),
            },
        );
    });

    let widgets_for_reopen = widgets.clone();
    let sender_for_reopen = sender.clone();
    let id_for_reopen = todo.id.clone();
    reopen_button.connect_clicked(move |_| {
        let filters = collect_filters(&widgets_for_reopen);
        dispatch_action(
            &widgets_for_reopen,
            &sender_for_reopen,
            WorkerAction::UpdateStatus {
                filters,
                id: id_for_reopen.clone(),
                status: "open".into(),
            },
        );
    });

    let widgets_for_edit = widgets.clone();
    let state_for_edit = state.clone();
    let todo_for_edit = todo.clone();
    edit_button.connect_clicked(move |_| {
        fill_editor(&widgets_for_edit, &state_for_edit, &todo_for_edit);
        set_message(
            &widgets_for_edit,
            &format!("Editing {}", todo_for_edit.title),
        );
    });

    let widgets_for_delete = widgets.clone();
    let state_for_delete = state.clone();
    let sender_for_delete = sender.clone();
    let id_for_delete = todo.id.clone();
    delete_button.connect_clicked(move |_| {
        let clear_editor =
            state_for_delete.borrow().editing_id.as_deref() == Some(id_for_delete.as_str());
        let filters = collect_filters(&widgets_for_delete);
        dispatch_action(
            &widgets_for_delete,
            &sender_for_delete,
            WorkerAction::Delete {
                filters,
                id: id_for_delete.clone(),
                clear_editor,
            },
        );
    });

    actions.append(&start_button);
    actions.append(&done_button);
    actions.append(&reopen_button);
    actions.append(&edit_button);
    actions.append(&delete_button);

    card.append(&title);
    card.append(&status);
    card.append(&metadata);
    card.append(&description);
    card.append(&tags);
    card.append(&actions);
    row.set_child(Some(&card));
    row
}

fn collect_filters(widgets: &Widgets) -> Filters {
    Filters {
        base_url: widgets.base_url_entry.text().trim().to_string(),
        search: widgets.search_entry.text().to_string(),
        status: widgets
            .status_combo
            .active_id()
            .map(|value| value.to_string())
            .unwrap_or_else(|| "all".into()),
        source: widgets
            .source_combo
            .active_id()
            .map(|value| value.to_string())
            .unwrap_or_else(|| "all".into()),
    }
}

fn fill_editor(widgets: &Widgets, state: &Rc<RefCell<UiState>>, todo: &TodoItem) {
    {
        let mut ui_state = state.borrow_mut();
        ui_state.editing_id = Some(todo.id.clone());
    }

    widgets.editor_heading.set_text("Edit To Do");
    widgets.submit_button.set_label("Save");
    widgets.title_entry.set_text(&todo.title);
    widgets
        .description_view
        .buffer()
        .set_text(todo.description.as_deref().unwrap_or_default());
    widgets.tags_entry.set_text(&todo.tags.join(", "));
}

fn clear_editor(widgets: &Widgets, state: &Rc<RefCell<UiState>>) {
    {
        let mut ui_state = state.borrow_mut();
        ui_state.editing_id = None;
    }

    widgets.editor_heading.set_text("Create To Do");
    widgets.submit_button.set_label("Create");
    widgets.title_entry.set_text("");
    widgets.description_view.buffer().set_text("");
    widgets.tags_entry.set_text("");
}

fn update_stats(widgets: &Widgets, stats: &TodoStats) {
    widgets
        .total_label
        .set_text(&format!("Total: {}", stats.total));
    widgets
        .open_label
        .set_text(&format!("Open: {}", stats.open));
    widgets
        .in_progress_label
        .set_text(&format!("In Progress: {}", stats.in_progress));
    widgets
        .done_label
        .set_text(&format!("Done: {}", stats.done));
    widgets
        .high_label
        .set_text(&format!("High: {}", stats.high_priority));
    widgets
        .critical_label
        .set_text(&format!("Critical: {}", stats.critical_priority));
    widgets.source_label.set_text(&format!(
        "Source mix: human {} · agent {} · automation {}",
        stats.by_source.human, stats.by_source.agent, stats.by_source.automation
    ));
    let top_tags = if stats.top_tags.is_empty() {
        "Top tags: none yet".to_string()
    } else {
        format!(
            "Top tags: {}",
            stats
                .top_tags
                .iter()
                .map(|bucket| format!("#{}({})", bucket.tag, bucket.count))
                .collect::<Vec<_>>()
                .join("  ")
        )
    };
    widgets.top_tags_label.set_text(&top_tags);
}

fn set_message(widgets: &Widgets, message: &str) {
    widgets.message_label.set_text(message);
}

fn set_busy(widgets: &Widgets, is_busy: bool) {
    widgets.refresh_button.set_sensitive(!is_busy);
    widgets.seed_button.set_sensitive(!is_busy);
    widgets.clear_button.set_sensitive(!is_busy);
    widgets.submit_button.set_sensitive(!is_busy);
    widgets.cancel_button.set_sensitive(!is_busy);
    widgets.base_url_entry.set_sensitive(!is_busy);
    widgets.search_entry.set_sensitive(!is_busy);
    widgets.status_combo.set_sensitive(!is_busy);
    widgets.source_combo.set_sensitive(!is_busy);
    widgets.title_entry.set_sensitive(!is_busy);
    widgets.description_view.set_sensitive(!is_busy);
    widgets.tags_entry.set_sensitive(!is_busy);
}

fn split_tags(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

fn description_text(view: &TextView) -> String {
    let buffer = view.buffer();
    let start = buffer.start_iter();
    let end = buffer.end_iter();
    buffer.text(&start, &end, true).to_string()
}

fn normalize_base_url(raw: &str) -> Result<String, String> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err("Base URL is required".into());
    }

    Ok(trimmed.to_string())
}

fn saved_base_url_path() -> Option<PathBuf> {
    dirs::config_dir().map(|path| path.join("agentodo").join("native-linux-base-url.txt"))
}

fn load_saved_base_url() -> String {
    saved_base_url_path()
        .and_then(|path| fs::read_to_string(path).ok())
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| DEFAULT_BASE_URL.to_string())
}

fn save_base_url(raw: &str) -> Result<(), String> {
    let normalized = normalize_base_url(raw)?;
    let path =
        saved_base_url_path().ok_or_else(|| "Cannot resolve config directory".to_string())?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    fs::write(path, normalized).map_err(|error| error.to_string())
}

fn field_label(text: &str) -> Label {
    let label = Label::new(Some(text));
    label.set_xalign(0.0);
    label
}

fn wrap_label(text: &str) -> Label {
    let label = Label::new(Some(text));
    label.set_wrap(true);
    label.set_wrap_mode(WrapMode::WordChar);
    label.set_xalign(0.0);
    label
}

fn heading_label(text: &str) -> Label {
    let label = Label::new(Some(text));
    label.set_xalign(0.0);
    label.add_css_class("title-2");
    label
}

fn value_label(text: &str) -> Label {
    let label = Label::new(Some(text));
    label.set_xalign(0.0);
    label.add_css_class("title-4");
    label
}
