use crate::model::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ActContent {
    Books(Vec<Provision<Book>>),
    Parts(Vec<Provision<Part>>),
    Titles(Vec<Provision<Title>>),
    Chapters(Vec<Provision<Chapter>>),
    Sections(Vec<Provision<Section>>),
    Articles(Vec<Provision<Article>>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BookContent {
    Parts(Vec<Provision<Part>>),
    Titles(Vec<Provision<Title>>),
    Chapters(Vec<Provision<Chapter>>),
    Sections(Vec<Provision<Section>>),
    Articles(Vec<Provision<Article>>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PartContent {
    Titles(Vec<Provision<Title>>),
    Chapters(Vec<Provision<Chapter>>),
    Sections(Vec<Provision<Section>>),
    Articles(Vec<Provision<Article>>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TitleContent {
    Chapters(Vec<Provision<Chapter>>),
    Sections(Vec<Provision<Section>>),
    Articles(Vec<Provision<Article>>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ChapterContent {
    Sections(Vec<Provision<Section>>),
    Articles(Vec<Provision<Article>>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SectionContent(Vec<Provision<Article>>);
