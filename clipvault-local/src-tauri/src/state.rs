use std::sync::RwLock;

use crate::models::Snippet;

pub struct AppState {
    pub snippets: RwLock<Vec<Snippet>>,
}

impl AppState {
    pub fn empty() -> Self {
        Self {
            snippets: RwLock::new(Vec::new()),
        }
    }
}
