mod contents;

pub use contents::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Article {
    pub name: String,
    pub content: ArticleContent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Paragraph {
    pub content: ParagraphContent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Letter {
    pub content: LetterContent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Number {
    pub content: NumberContent,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dash {
    pub content: DashContent,
}
