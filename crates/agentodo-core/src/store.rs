use crate::model::{
    NewTodo, TodoFilter, TodoItem, TodoPriority, TodoSource, TodoStats, TodoStatus, UpdateTodo,
};
use chrono::{Duration, Utc};
use fs4::FileExt;
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions, create_dir_all};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("todo {0} was not found")]
    NotFound(Uuid),
    #[error("{0}")]
    Validation(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone)]
pub struct TodoStore {
    path: PathBuf,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
struct StoreSnapshot {
    version: u32,
    todos: Vec<TodoItem>,
}

impl TodoStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn list(&self, filter: &TodoFilter) -> Result<Vec<TodoItem>, StoreError> {
        let mut items = self
            .read_snapshot()?
            .todos
            .into_iter()
            .filter(|todo| todo.matches(filter))
            .collect::<Vec<_>>();

        items.sort_by(|left, right| right.created_at.cmp(&left.created_at));
        Ok(items)
    }

    pub fn stats(&self) -> Result<TodoStats, StoreError> {
        let snapshot = self.read_snapshot()?;
        Ok(TodoStats::from_items(&snapshot.todos))
    }

    pub fn get(&self, id: Uuid) -> Result<Option<TodoItem>, StoreError> {
        Ok(self
            .read_snapshot()?
            .todos
            .into_iter()
            .find(|todo| todo.id == id))
    }

    pub fn create(&self, input: NewTodo) -> Result<TodoItem, StoreError> {
        self.update_snapshot(|snapshot| {
            let now = Utc::now();
            let todo = TodoItem {
                id: Uuid::now_v7(),
                title: normalize_required_title(&input.title)?,
                description: normalize_optional_text(input.description),
                status: TodoStatus::Open,
                priority: input.priority,
                tags: normalize_tags(input.tags),
                source: input.source,
                created_at: now,
                updated_at: now,
                completed_at: None,
            };

            snapshot.todos.push(todo.clone());
            Ok(todo)
        })
    }

    pub fn update(&self, id: Uuid, patch: UpdateTodo) -> Result<TodoItem, StoreError> {
        self.update_snapshot(|snapshot| {
            let todo = snapshot
                .todos
                .iter_mut()
                .find(|current| current.id == id)
                .ok_or(StoreError::NotFound(id))?;

            if let Some(title) = patch.title.as_ref() {
                todo.title = normalize_required_title(title)?;
            }

            if patch.clear_description {
                todo.description = None;
            } else if let Some(description) = patch.description.as_ref() {
                todo.description = normalize_optional_text(Some(description.clone()));
            }

            if let Some(status) = patch.status {
                todo.status = status;
                if status == TodoStatus::Done {
                    todo.completed_at = Some(Utc::now());
                } else {
                    todo.completed_at = None;
                }
            }

            if let Some(priority) = patch.priority {
                todo.priority = priority;
            }

            if let Some(source) = patch.source {
                todo.source = source;
            }

            if let Some(tags) = patch.replace_tags.as_ref() {
                todo.tags = normalize_tags(tags.clone());
            } else if !patch.append_tags.is_empty() {
                todo.tags.extend(normalize_tags(patch.append_tags.clone()));
                todo.tags = normalize_tags(todo.tags.clone());
            }

            todo.updated_at = Utc::now();
            Ok(todo.clone())
        })
    }

    pub fn delete(&self, id: Uuid) -> Result<bool, StoreError> {
        self.update_snapshot(|snapshot| {
            let original_len = snapshot.todos.len();
            snapshot.todos.retain(|todo| todo.id != id);
            Ok(snapshot.todos.len() != original_len)
        })
    }

    pub fn clear_completed(&self) -> Result<usize, StoreError> {
        self.update_snapshot(|snapshot| {
            let original_len = snapshot.todos.len();
            snapshot
                .todos
                .retain(|todo| todo.status != TodoStatus::Done);
            Ok(original_len.saturating_sub(snapshot.todos.len()))
        })
    }

    pub fn seed_demo_data(&self, reset: bool) -> Result<Vec<TodoItem>, StoreError> {
        self.update_snapshot(|snapshot| {
            if !reset && !snapshot.todos.is_empty() {
                return Ok(Vec::new());
            }

            if reset {
                snapshot.todos.clear();
            }

            let demo_items = make_demo_items(Utc::now());
            snapshot.todos.extend(demo_items.clone());
            snapshot
                .todos
                .sort_by(|left, right| right.created_at.cmp(&left.created_at));

            Ok(demo_items)
        })
    }

    fn ensure_parent(&self) -> Result<(), StoreError> {
        if let Some(parent) = self.path.parent() {
            create_dir_all(parent)?;
        }

        Ok(())
    }

    fn read_snapshot(&self) -> Result<StoreSnapshot, StoreError> {
        self.ensure_parent()?;
        let mut file = open_data_file(&self.path)?;
        file.lock_exclusive()?;
        let snapshot = load_snapshot(&mut file);
        let _ = file.unlock();
        snapshot
    }

    fn update_snapshot<T>(
        &self,
        action: impl FnOnce(&mut StoreSnapshot) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        self.ensure_parent()?;
        let mut file = open_data_file(&self.path)?;
        file.lock_exclusive()?;

        let result = (|| {
            let mut snapshot = load_snapshot(&mut file)?;
            let output = action(&mut snapshot)?;
            file.seek(SeekFrom::Start(0))?;
            file.set_len(0)?;
            serde_json::to_writer_pretty(&mut file, &snapshot)?;
            file.write_all(b"\n")?;
            file.sync_all()?;
            Ok(output)
        })();

        let _ = file.unlock();
        result
    }
}

pub fn default_data_path() -> PathBuf {
    let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from(".agentodo"));
    base.join("agentodo").join("todos.json")
}

fn open_data_file(path: &Path) -> Result<File, StoreError> {
    Ok(OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .open(path)?)
}

fn load_snapshot(file: &mut File) -> Result<StoreSnapshot, StoreError> {
    file.seek(SeekFrom::Start(0))?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    if contents.trim().is_empty() {
        return Ok(StoreSnapshot {
            version: 1,
            todos: Vec::new(),
        });
    }

    Ok(serde_json::from_str(&contents)?)
}

fn normalize_required_title(value: &str) -> Result<String, StoreError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(StoreError::Validation("title must not be empty".into()));
    }

    Ok(trimmed.to_string())
}

fn normalize_tags(tags: Vec<String>) -> Vec<String> {
    let mut tags = tags
        .into_iter()
        .map(|tag| tag.trim().to_lowercase())
        .filter(|tag| !tag.is_empty())
        .collect::<Vec<_>>();
    tags.sort();
    tags.dedup();
    tags
}

fn normalize_optional_text(value: Option<String>) -> Option<String> {
    value.and_then(|text| {
        let trimmed = text.trim().to_string();
        (!trimmed.is_empty()).then_some(trimmed)
    })
}

fn make_demo_items(now: chrono::DateTime<Utc>) -> Vec<TodoItem> {
    let demo = [
        (
            "Read local workspace",
            Some("Scan the repo, identify active files, and summarize the next coding step."),
            TodoStatus::Open,
            TodoPriority::High,
            vec!["agent", "workspace"],
            TodoSource::Agent,
        ),
        (
            "Review unresolved PR comments",
            Some(
                "Go through the latest review thread and convert open comments into actionable todos.",
            ),
            TodoStatus::InProgress,
            TodoPriority::Medium,
            vec!["review", "github"],
            TodoSource::Human,
        ),
        (
            "Run nightly smoke test",
            Some("Validate CLI, localhost API, and mobile shells against the demo dataset."),
            TodoStatus::Done,
            TodoPriority::Critical,
            vec!["automation", "ci", "smoke"],
            TodoSource::Automation,
        ),
        (
            "Publish release notes",
            Some(
                "Document current feature coverage across Electron, Tauri, Flutter, and HarmonyOS.",
            ),
            TodoStatus::Open,
            TodoPriority::Medium,
            vec!["docs", "release"],
            TodoSource::Human,
        ),
    ];

    demo.into_iter()
        .enumerate()
        .map(
            |(index, (title, description, status, priority, tags, source))| {
                let created_at = now - Duration::minutes((index as i64) * 12);
                let completed_at =
                    (status == TodoStatus::Done).then_some(created_at + Duration::minutes(7));

                TodoItem {
                    id: Uuid::now_v7(),
                    title: title.to_string(),
                    description: description.map(str::to_string),
                    status,
                    priority,
                    tags: tags.into_iter().map(str::to_string).collect(),
                    source,
                    created_at,
                    updated_at: completed_at.unwrap_or(created_at),
                    completed_at,
                }
            },
        )
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{TodoPriority, TodoSource};
    use tempfile::tempdir;

    #[test]
    fn create_and_update_todo() {
        let dir = tempdir().expect("tempdir");
        let store = TodoStore::new(dir.path().join("todos.json"));

        let todo = store
            .create(NewTodo {
                title: "Ship template".into(),
                description: Some("Add CLI and HTTP".into()),
                priority: TodoPriority::High,
                tags: vec!["release".into(), "agent".into()],
                source: TodoSource::Automation,
            })
            .expect("todo created");

        assert_eq!(todo.status, TodoStatus::Open);

        let updated = store
            .update(
                todo.id,
                UpdateTodo {
                    status: Some(TodoStatus::Done),
                    append_tags: vec!["done".into()],
                    ..UpdateTodo::default()
                },
            )
            .expect("todo updated");

        assert_eq!(updated.status, TodoStatus::Done);
        assert!(updated.completed_at.is_some());
        assert!(updated.tags.contains(&"done".to_string()));
    }

    #[test]
    fn list_filters_by_tag() {
        let dir = tempdir().expect("tempdir");
        let store = TodoStore::new(dir.path().join("todos.json"));

        let _ = store.create(NewTodo {
            title: "Agent task".into(),
            description: None,
            priority: TodoPriority::Medium,
            tags: vec!["agent".into()],
            source: TodoSource::Agent,
        });

        let _ = store.create(NewTodo {
            title: "Human task".into(),
            description: None,
            priority: TodoPriority::Low,
            tags: vec!["human".into()],
            source: TodoSource::Human,
        });

        let result = store
            .list(&TodoFilter {
                tag: Some("agent".into()),
                ..TodoFilter::default()
            })
            .expect("list");

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].title, "Agent task");
    }

    #[test]
    fn seed_and_stats_are_available() {
        let dir = tempdir().expect("tempdir");
        let store = TodoStore::new(dir.path().join("todos.json"));

        let seeded = store.seed_demo_data(false).expect("seed demo data");
        let stats = store.stats().expect("stats");

        assert_eq!(seeded.len(), 4);
        assert_eq!(stats.total, 4);
        assert_eq!(stats.done, 1);
        assert_eq!(stats.by_source.agent, 1);
        assert!(!stats.top_tags.is_empty());
    }

    #[test]
    fn clear_completed_removes_done_items() {
        let dir = tempdir().expect("tempdir");
        let store = TodoStore::new(dir.path().join("todos.json"));
        let _ = store.seed_demo_data(true).expect("seed demo data");

        let removed = store.clear_completed().expect("clear completed");
        let stats = store.stats().expect("stats");

        assert_eq!(removed, 1);
        assert_eq!(stats.done, 0);
    }
}
