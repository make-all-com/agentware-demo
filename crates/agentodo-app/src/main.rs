use agentodo_core::{
    NewTodo, StoreError, TodoFilter, TodoItem, TodoPriority, TodoSource, TodoStats, TodoStatus,
    TodoStore, UpdateTodo, default_data_path,
};
use anyhow::{Context, Result};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get, post},
};
use clap::{Parser, Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::Arc;
use tokio::net::TcpListener;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::info;
use uuid::Uuid;

#[derive(Debug, Parser)]
#[command(
    name = "agentodo",
    version,
    about = "Agent-friendly to do CLI and local HTTP API"
)]
struct Cli {
    #[arg(long, global = true, env = "AGENTODO_DATA_FILE")]
    data_file: Option<PathBuf>,
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    List {
        #[arg(long, value_enum)]
        status: Option<StatusArg>,
        #[arg(long)]
        tag: Option<String>,
        #[arg(long)]
        search: Option<String>,
        #[arg(long, value_enum)]
        source: Option<SourceArg>,
    },
    Stats,
    Add {
        title: String,
        #[arg(long)]
        description: Option<String>,
        #[arg(long, value_enum, default_value_t = PriorityArg::Medium)]
        priority: PriorityArg,
        #[arg(long = "tag")]
        tags: Vec<String>,
        #[arg(long, value_enum, default_value_t = SourceArg::Agent)]
        source: SourceArg,
    },
    Update {
        id: Uuid,
        #[arg(long)]
        title: Option<String>,
        #[arg(long, conflicts_with = "clear_description")]
        description: Option<String>,
        #[arg(long)]
        clear_description: bool,
        #[arg(long, value_enum)]
        status: Option<StatusArg>,
        #[arg(long, value_enum)]
        priority: Option<PriorityArg>,
        #[arg(long, value_enum)]
        source: Option<SourceArg>,
        #[arg(long = "append-tag")]
        append_tags: Vec<String>,
        #[arg(long = "replace-tags", value_delimiter = ',')]
        replace_tags: Option<Vec<String>>,
    },
    Done {
        id: Uuid,
    },
    Reopen {
        id: Uuid,
    },
    Delete {
        id: Uuid,
    },
    ClearCompleted,
    SeedDemo {
        #[arg(long)]
        reset: bool,
    },
    Serve {
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 7331)]
        port: u16,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum StatusArg {
    Open,
    InProgress,
    Done,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum PriorityArg {
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum SourceArg {
    Human,
    Agent,
    Automation,
}

impl From<StatusArg> for TodoStatus {
    fn from(value: StatusArg) -> Self {
        match value {
            StatusArg::Open => Self::Open,
            StatusArg::InProgress => Self::InProgress,
            StatusArg::Done => Self::Done,
        }
    }
}

impl From<PriorityArg> for TodoPriority {
    fn from(value: PriorityArg) -> Self {
        match value {
            PriorityArg::Low => Self::Low,
            PriorityArg::Medium => Self::Medium,
            PriorityArg::High => Self::High,
            PriorityArg::Critical => Self::Critical,
        }
    }
}

impl From<SourceArg> for TodoSource {
    fn from(value: SourceArg) -> Self {
        match value {
            SourceArg::Human => Self::Human,
            SourceArg::Agent => Self::Agent,
            SourceArg::Automation => Self::Automation,
        }
    }
}

#[derive(Debug, Clone)]
struct AppState {
    store: Arc<TodoStore>,
    data_file: String,
}

#[derive(Debug, Serialize)]
struct ApiEnvelope<T> {
    ok: bool,
    data: T,
}

#[derive(Debug, Serialize)]
struct ApiErrorEnvelope {
    ok: bool,
    error: ApiErrorBody,
}

#[derive(Debug, Serialize)]
struct ApiErrorBody {
    code: &'static str,
    message: String,
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    service: &'static str,
    version: &'static str,
    data_file: String,
}

#[derive(Debug, Serialize)]
struct DeleteResponse {
    deleted: bool,
    id: Uuid,
}

#[derive(Debug, Serialize)]
struct ClearCompletedResponse {
    deleted: usize,
}

#[derive(Debug, Serialize)]
struct SeedDemoResponse {
    changed: bool,
    created: usize,
    todos: Vec<TodoItem>,
}

#[derive(Debug)]
struct ApiError {
    status: StatusCode,
    code: &'static str,
    message: String,
}

#[derive(Debug, Deserialize)]
struct TodoListQuery {
    status: Option<String>,
    tag: Option<String>,
    search: Option<String>,
    source: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct SeedDemoRequest {
    #[serde(default)]
    reset: bool,
}

impl TryFrom<TodoListQuery> for TodoFilter {
    type Error = ApiError;

    fn try_from(value: TodoListQuery) -> Result<Self, Self::Error> {
        Ok(Self {
            status: parse_status(value.status.as_deref())?,
            tag: value.tag.filter(|tag| !tag.trim().is_empty()),
            search: value.search.filter(|search| !search.trim().is_empty()),
            source: parse_source(value.source.as_deref())?,
        })
    }
}

impl ApiError {
    fn bad_request(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            code: "bad_request",
            message: message.into(),
        }
    }

    fn not_found(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            code: "not_found",
            message: message.into(),
        }
    }

    fn internal(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            code: "internal_error",
            message: message.into(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(ApiErrorEnvelope {
                ok: false,
                error: ApiErrorBody {
                    code: self.code,
                    message: self.message,
                },
            }),
        )
            .into_response()
    }
}

impl From<StoreError> for ApiError {
    fn from(value: StoreError) -> Self {
        match value {
            StoreError::NotFound(id) => Self::not_found(format!("todo {id} was not found")),
            StoreError::Validation(message) => Self::bad_request(message),
            other => Self::internal(other.to_string()),
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "agentodo_app=info,tower_http=info".into()),
        )
        .with_target(false)
        .init();

    let cli = Cli::parse();
    let store = TodoStore::new(cli.data_file.unwrap_or_else(default_data_path));

    match cli.command {
        Command::List {
            status,
            tag,
            search,
            source,
        } => {
            let todos = store.list(&TodoFilter {
                status: status.map(Into::into),
                tag,
                search,
                source: source.map(Into::into),
            })?;
            print_todos(&todos, cli.json)?;
        }
        Command::Stats => {
            let stats = store.stats()?;
            print_stats(&stats, cli.json)?;
        }
        Command::Add {
            title,
            description,
            priority,
            tags,
            source,
        } => {
            let todo = store.create(NewTodo {
                title,
                description,
                priority: priority.into(),
                tags,
                source: source.into(),
            })?;
            print_one(&todo, cli.json)?;
        }
        Command::Update {
            id,
            title,
            description,
            clear_description,
            status,
            priority,
            source,
            append_tags,
            replace_tags,
        } => {
            let todo = store.update(
                id,
                UpdateTodo {
                    title,
                    description,
                    clear_description,
                    status: status.map(Into::into),
                    priority: priority.map(Into::into),
                    source: source.map(Into::into),
                    append_tags,
                    replace_tags,
                },
            )?;
            print_one(&todo, cli.json)?;
        }
        Command::Done { id } => {
            let todo = store.update(
                id,
                UpdateTodo {
                    status: Some(TodoStatus::Done),
                    ..UpdateTodo::default()
                },
            )?;
            print_one(&todo, cli.json)?;
        }
        Command::Reopen { id } => {
            let todo = store.update(
                id,
                UpdateTodo {
                    status: Some(TodoStatus::Open),
                    ..UpdateTodo::default()
                },
            )?;
            print_one(&todo, cli.json)?;
        }
        Command::Delete { id } => {
            let deleted = store.delete(id)?;
            if cli.json {
                print_json(&DeleteResponse { deleted, id })?;
            } else if deleted {
                println!("deleted {id}");
            } else {
                println!("todo {id} did not exist");
            }
        }
        Command::ClearCompleted => {
            let deleted = store.clear_completed()?;
            if cli.json {
                print_json(&ClearCompletedResponse { deleted })?;
            } else {
                println!("removed {deleted} completed todos");
            }
        }
        Command::SeedDemo { reset } => {
            let todos = store.seed_demo_data(reset)?;
            if cli.json {
                print_json(&SeedDemoResponse {
                    changed: !todos.is_empty(),
                    created: todos.len(),
                    todos,
                })?;
            } else if todos.is_empty() {
                println!("demo data skipped because the store already contains todos");
            } else {
                println!("seeded {} demo todos", todos.len());
            }
        }
        Command::Serve { host, port } => serve_http(store, host, port).await?,
    }

    Ok(())
}

async fn serve_http(store: TodoStore, host: String, port: u16) -> Result<()> {
    let data_file = store.path().display().to_string();
    let state = AppState {
        store: Arc::new(store),
        data_file,
    };

    let app = Router::new()
        .route("/health", get(health))
        .route("/stats", get(get_stats))
        .route("/demo/seed", post(seed_demo))
        .route("/todos", get(list_todos).post(create_todo))
        .route("/todos/completed", delete(clear_completed))
        .route(
            "/todos/{id}",
            get(get_todo).patch(update_todo).delete(delete_todo),
        )
        .with_state(state)
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_headers(Any)
                .allow_methods(Any),
        )
        .layer(TraceLayer::new_for_http());

    let address: SocketAddr = format!("{host}:{port}")
        .parse()
        .with_context(|| format!("invalid bind address: {host}:{port}"))?;
    let listener = TcpListener::bind(address).await?;
    info!(
        "Agent To Do API listening on http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health(State(state): State<AppState>) -> Json<ApiEnvelope<HealthResponse>> {
    Json(ApiEnvelope {
        ok: true,
        data: HealthResponse {
            service: "agentodo",
            version: env!("CARGO_PKG_VERSION"),
            data_file: state.data_file,
        },
    })
}

async fn get_stats(
    State(state): State<AppState>,
) -> Result<Json<ApiEnvelope<TodoStats>>, ApiError> {
    let store = state.store.clone();
    let stats = run_store(move || store.stats()).await?;

    Ok(Json(ApiEnvelope {
        ok: true,
        data: stats,
    }))
}

async fn list_todos(
    State(state): State<AppState>,
    Query(query): Query<TodoListQuery>,
) -> Result<Json<ApiEnvelope<Vec<TodoItem>>>, ApiError> {
    let filter = TodoFilter::try_from(query)?;
    let store = state.store.clone();
    let todos = run_store(move || store.list(&filter)).await?;

    Ok(Json(ApiEnvelope {
        ok: true,
        data: todos,
    }))
}

async fn get_todo(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiEnvelope<TodoItem>>, ApiError> {
    let store = state.store.clone();
    let item = run_store(move || store.get(id)).await?;
    let todo = item.ok_or_else(|| ApiError::not_found(format!("todo {id} was not found")))?;

    Ok(Json(ApiEnvelope {
        ok: true,
        data: todo,
    }))
}

async fn create_todo(
    State(state): State<AppState>,
    Json(payload): Json<NewTodo>,
) -> Result<(StatusCode, Json<ApiEnvelope<TodoItem>>), ApiError> {
    let store = state.store.clone();
    let todo = run_store(move || store.create(payload)).await?;

    Ok((
        StatusCode::CREATED,
        Json(ApiEnvelope {
            ok: true,
            data: todo,
        }),
    ))
}

async fn update_todo(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateTodo>,
) -> Result<Json<ApiEnvelope<TodoItem>>, ApiError> {
    let store = state.store.clone();
    let todo = run_store(move || store.update(id, payload)).await?;

    Ok(Json(ApiEnvelope {
        ok: true,
        data: todo,
    }))
}

async fn delete_todo(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiEnvelope<DeleteResponse>>, ApiError> {
    let store = state.store.clone();
    let deleted = run_store(move || store.delete(id)).await?;
    if !deleted {
        return Err(ApiError::not_found(format!("todo {id} was not found")));
    }

    Ok(Json(ApiEnvelope {
        ok: true,
        data: DeleteResponse { deleted: true, id },
    }))
}

async fn clear_completed(
    State(state): State<AppState>,
) -> Result<Json<ApiEnvelope<ClearCompletedResponse>>, ApiError> {
    let store = state.store.clone();
    let deleted = run_store(move || store.clear_completed()).await?;

    Ok(Json(ApiEnvelope {
        ok: true,
        data: ClearCompletedResponse { deleted },
    }))
}

async fn seed_demo(
    State(state): State<AppState>,
    Json(payload): Json<SeedDemoRequest>,
) -> Result<Json<ApiEnvelope<SeedDemoResponse>>, ApiError> {
    let store = state.store.clone();
    let todos = run_store(move || store.seed_demo_data(payload.reset)).await?;

    Ok(Json(ApiEnvelope {
        ok: true,
        data: SeedDemoResponse {
            changed: !todos.is_empty(),
            created: todos.len(),
            todos,
        },
    }))
}

async fn run_store<T>(
    action: impl FnOnce() -> Result<T, StoreError> + Send + 'static,
) -> Result<T, ApiError>
where
    T: Send + 'static,
{
    tokio::task::spawn_blocking(action)
        .await
        .map_err(|error| ApiError::internal(error.to_string()))?
        .map_err(Into::into)
}

fn parse_status(value: Option<&str>) -> Result<Option<TodoStatus>, ApiError> {
    value
        .map(TodoStatus::from_str)
        .transpose()
        .map_err(ApiError::bad_request)
}

fn parse_source(value: Option<&str>) -> Result<Option<TodoSource>, ApiError> {
    value
        .map(TodoSource::from_str)
        .transpose()
        .map_err(ApiError::bad_request)
}

fn print_todos(items: &[TodoItem], as_json: bool) -> Result<()> {
    if as_json {
        return print_json(items);
    }

    if items.is_empty() {
        println!("no todos found");
        return Ok(());
    }

    for item in items {
        println!(
            "[{}|{}|{}] {} {}",
            item.status, item.priority, item.source, item.id, item.title
        );
        if let Some(description) = item.description.as_ref() {
            println!("  {}", description);
        }
        if !item.tags.is_empty() {
            println!("  tags: {}", item.tags.join(", "));
        }
    }

    Ok(())
}

fn print_one(item: &TodoItem, as_json: bool) -> Result<()> {
    if as_json {
        return print_json(item);
    }

    println!(
        "[{}|{}|{}] {} {}",
        item.status, item.priority, item.source, item.id, item.title
    );
    if let Some(description) = item.description.as_ref() {
        println!("  {}", description);
    }
    if !item.tags.is_empty() {
        println!("  tags: {}", item.tags.join(", "));
    }

    Ok(())
}

fn print_stats(stats: &TodoStats, as_json: bool) -> Result<()> {
    if as_json {
        return print_json(stats);
    }

    println!("total: {}", stats.total);
    println!("open: {}", stats.open);
    println!("in_progress: {}", stats.in_progress);
    println!("done: {}", stats.done);
    println!("high_priority: {}", stats.high_priority);
    println!("critical_priority: {}", stats.critical_priority);
    println!(
        "sources: human={}, agent={}, automation={}",
        stats.by_source.human, stats.by_source.agent, stats.by_source.automation
    );

    if !stats.top_tags.is_empty() {
        println!(
            "top_tags: {}",
            stats
                .top_tags
                .iter()
                .map(|bucket| format!("{}({})", bucket.tag, bucket.count))
                .collect::<Vec<_>>()
                .join(", ")
        );
    }

    Ok(())
}

fn print_json<T: Serialize + ?Sized>(value: &T) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}
