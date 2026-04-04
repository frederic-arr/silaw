mod contents;

pub use contents::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Act {
    pub full_name: String,
    pub short_name: String,
    pub authority: String,
    pub in_force: u64,
    pub content: ActContent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Book {
    pub name: String,
    pub content: BookContent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Part {
    pub name: String,
    pub content: PartContent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Title {
    pub name: String,
    pub content: TitleContent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chapter {
    pub name: String,
    pub content: ChapterContent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Section {
    pub name: String,
    pub content: SectionContent,
}
