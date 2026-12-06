use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Taxonomy {
    pub slug: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ArticleSummary {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub description: Option<String>,
    pub article_type: String,
    pub cover_path: Option<String>,
    pub categories: Vec<Taxonomy>,
    pub tags: Vec<Taxonomy>,
}

#[derive(Clone, Debug, Serialize)]
pub struct RelatedArticle {
    pub title: String,
    pub slug: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ArticleDetail {
    #[serde(flatten)]
    pub summary: ArticleSummary,
    pub body_markdown: String,
    pub spoiler: Option<String>,
    pub metadata: serde_json::Value,
    pub relations: Vec<RelatedArticle>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: u64,
    pub page_size: u64,
    pub total: u64,
}
