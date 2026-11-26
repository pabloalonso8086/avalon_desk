//! Reference to any item of the hierarchy: projects > epics > macros > tasks.

use serde::{Deserialize, Serialize};

use super::slug::SlugTable;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemKind {
    Project,
    Epic,
    Macro,
    Task,
}

impl ItemKind {
    /// Table of the item. Fixed names, so SQL is never built from free text.
    pub fn table(self) -> &'static str {
        match self {
            Self::Project => "projects",
            Self::Epic => "epics",
            Self::Macro => "macros",
            Self::Task => "tasks",
        }
    }

    pub fn slug_table(self) -> SlugTable {
        match self {
            Self::Project => SlugTable::Projects,
            Self::Epic => SlugTable::Epics,
            Self::Macro => SlugTable::Macros,
            Self::Task => SlugTable::Tasks,
        }
    }
}

/// One item: its type and its id (ids repeat between tables).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemRef {
    pub kind: ItemKind,
    pub id: i64,
}

impl ItemRef {
    pub fn new(kind: ItemKind, id: i64) -> Self {
        Self { kind, id }
    }
}
