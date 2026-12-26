use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Snippet {
    pub id: String,
    pub title: String,
    pub content: String,
    pub tag: Option<String>,
    pub pinned: bool,
    pub created_at: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnippetInput {
    pub title: String,
    pub content: String,
    pub tag: Option<String>,
    pub pinned: Option<bool>,
}

impl SnippetInput {
    pub fn validate(&self) -> Result<(), String> {
        let title = self.title.trim();
        let content = self.content.trim();

        if title.is_empty() {
            return Err("El titulo no puede estar vacio.".into());
        }
        if title.chars().count() > 100 {
            return Err("El titulo no puede superar los 100 caracteres.".into());
        }
        if content.is_empty() {
            return Err("El contenido no puede estar vacio.".into());
        }
        if content.chars().count() > 50_000 {
            return Err("El contenido no puede superar los 50.000 caracteres.".into());
        }
        if let Some(tag) = &self.tag {
            if tag.trim().chars().count() > 30 {
                return Err("La etiqueta no puede superar los 30 caracteres.".into());
            }
        }

        Ok(())
    }

    pub fn normalized(&self) -> (String, String, Option<String>, bool) {
        let tag = self
            .tag
            .as_deref()
            .map(str::trim)
            .filter(|tag| !tag.is_empty())
            .map(str::to_owned);

        (
            self.title.trim().to_owned(),
            self.content.trim().to_owned(),
            tag,
            self.pinned.unwrap_or(false),
        )
    }
}
