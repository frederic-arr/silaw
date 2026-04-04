use crate::model::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ArticleContent {
    Text { description: String },
    Paragraphs { children: Vec<Provision<Paragraph>> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ParagraphContent {
    Text {
        description: String,
    },
    Letters {
        description: String,
        children: Vec<Provision<Letter>>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LetterContent {
    Text {
        description: String,
    },
    Numbers {
        description: String,
        children: Vec<Provision<Number>>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NumberContent {
    Text {
        description: String,
    },
    Dashes {
        description: String,
        children: Vec<Provision<Dash>>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashContent {
    pub description: String,
}
