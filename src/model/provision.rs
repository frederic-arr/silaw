use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Provision<T> {
    pub id: String,
    pub in_force: Option<u64>,
    pub content: T,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterializedProvision<T> {
    pub id: String,
    pub number: String,
    pub in_force: u64,
    pub content: T,
}
