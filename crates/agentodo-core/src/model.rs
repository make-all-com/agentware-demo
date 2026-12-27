use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TodoStatus {
    #[default]
    Open,
    InProgress,
    Done,
}

impl fmt::Display for TodoStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = match self {
            Self::Open => "open",
            Self::InProgress => "in_progress",
            Self::Done => "done",
        };

        write!(f, "{value}")
    }
}

impl FromStr for TodoStatus {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "open" => Ok(Self::Open),
            "in_progress" | "in-progress" => Ok(Self::InProgress),
            "done" => Ok(Self::Done),
            other => Err(format!("unsupported todo status: {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TodoPriority {
    Low,
    #[default]
    Medium,
    High,
    Critical,
}

impl fmt::Display for TodoPriority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Critical => "critical",
        };

        write!(f, "{value}")
    }
}

impl FromStr for TodoPriority {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "low" => Ok(Self::Low),
            "medium" => Ok(Self::Medium),
            "high" => Ok(Self::High),
            "critical" => Ok(Self::Critical),
            other => Err(format!("unsupported todo priority: {other}")),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TodoSource {
    Human,
    #[default]
    Agent,
    Automation,
}

impl fmt::Display for TodoSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = match self {
            Self::Human => "human",
            Self::Agent => "agent",
            Self::Automation => "automation",
        };

        write!(f, "{value}")
    }
}

impl FromStr for TodoSource {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "human" => Ok(Self::Human),
            "agent" => Ok(Self::Agent),
            "automation" => Ok(Self::Automation),
            other => Err(format!("unsupported todo source: {other}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TodoItem {
    pub id: Uuid,
    pub title: String,
    pub description: Option<String>,
    pub status: TodoStatus,
    pub priority: TodoPriority,
    pub tags: Vec<String>,
    pub source: TodoSource,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

impl TodoItem {
    pub fn matches(&self, filter: &TodoFilter) -> bool {
        if let Some(status) = filter.status {
            if self.status != status {
                return false;
            }
        }

        if let Some(source) = filter.source {
            if self.source != source {
                return false;
            }
        }

        if let Some(tag) = filter.tag.as_ref() {
            if !self.tags.iter().any(|current| current == tag) {
                return false;
            }
        }

        if let Some(search) = filter.search.as_ref() {
            let haystack = format!(
                "{} {} {}",
                self.title,
                self.description.as_deref().unwrap_or_default(),
                self.tags.join(" ")
            )
            .to_lowercase();

            if !haystack.contains(&search.to_lowercase()) {
                return false;
            }
        }

        true
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NewTodo {
    pub title: String,
    pub description: Option<String>,
    #[serde(default)]
    pub priority: TodoPriority,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub source: TodoSource,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct UpdateTodo {
    pub title: Option<String>,
    pub description: Option<String>,
    #[serde(default)]
    pub clear_description: bool,
    pub status: Option<TodoStatus>,
    pub priority: Option<TodoPriority>,
    pub source: Option<TodoSource>,
    #[serde(default)]
    pub append_tags: Vec<String>,
    pub replace_tags: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TodoFilter {
    pub status: Option<TodoStatus>,
    pub tag: Option<String>,
    pub search: Option<String>,
    pub source: Option<TodoSource>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct TodoSourceBreakdown {
    pub human: usize,
    pub agent: usize,
    pub automation: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TodoTagBreakdown {
    pub tag: String,
    pub count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TodoStats {
    pub total: usize,
    pub open: usize,
    pub in_progress: usize,
    pub done: usize,
    pub high_priority: usize,
    pub critical_priority: usize,
    pub by_source: TodoSourceBreakdown,
    pub top_tags: Vec<TodoTagBreakdown>,
}

impl TodoStats {
    pub fn from_items(items: &[TodoItem]) -> Self {
        let mut open = 0;
        let mut in_progress = 0;
        let mut done = 0;
        let mut high_priority = 0;
        let mut critical_priority = 0;
        let mut by_source = TodoSourceBreakdown::default();
        let mut tags = BTreeMap::<String, usize>::new();

        for item in items {
            match item.status {
                TodoStatus::Open => open += 1,
                TodoStatus::InProgress => in_progress += 1,
                TodoStatus::Done => done += 1,
            }

            match item.priority {
                TodoPriority::High => high_priority += 1,
                TodoPriority::Critical => critical_priority += 1,
                TodoPriority::Low | TodoPriority::Medium => {}
            }

            match item.source {
                TodoSource::Human => by_source.human += 1,
                TodoSource::Agent => by_source.agent += 1,
                TodoSource::Automation => by_source.automation += 1,
            }

            for tag in &item.tags {
                *tags.entry(tag.clone()).or_insert(0) += 1;
            }
        }

        let mut top_tags = tags
            .into_iter()
            .map(|(tag, count)| TodoTagBreakdown { tag, count })
            .collect::<Vec<_>>();
        top_tags.sort_by(|left, right| {
            right
                .count
                .cmp(&left.count)
                .then_with(|| left.tag.cmp(&right.tag))
        });
        top_tags.truncate(8);

        Self {
            total: items.len(),
            open,
            in_progress,
            done,
            high_priority,
            critical_priority,
            by_source,
            top_tags,
        }
    }
}
