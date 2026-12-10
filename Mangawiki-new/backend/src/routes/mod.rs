use axum::{
    Json,
    extract::{Path, Query, State},
};
use serde::Deserialize;
use sqlx::{MySqlPool, Row};

use crate::{
    error::ApiError,
    models::{ArticleDetail, ArticleSummary, Page, RelatedArticle, Taxonomy},
};

pub async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status":"ok"}))
}

#[derive(Deserialize, Default)]
pub struct ArticleQuery {
    #[serde(rename = "type")]
    article_type: Option<String>,
    category: Option<String>,
    tag: Option<String>,
    page: Option<u64>,
    page_size: Option<u64>,
}

async fn taxonomies(
    db: &MySqlPool,
    article_id: &str,
    kind: &str,
) -> Result<Vec<Taxonomy>, sqlx::Error> {
    let sql = if kind == "category" {
        "SELECT c.slug, c.name FROM categories c JOIN article_categories ac ON ac.category_id=c.id WHERE ac.article_id=?"
    } else {
        "SELECT t.slug, t.name FROM tags t JOIN article_tags at ON at.tag_id=t.id WHERE at.article_id=?"
    };
    let rows = sqlx::query(sql).bind(article_id).fetch_all(db).await?;
    Ok(rows
        .into_iter()
        .map(|row| Taxonomy {
            slug: row.try_get("slug").unwrap_or_default(),
            name: row.try_get("name").unwrap_or_default(),
        })
        .collect())
}

pub async fn articles(
    State(db): State<MySqlPool>,
    Query(q): Query<ArticleQuery>,
) -> Result<Json<Page<ArticleSummary>>, ApiError> {
    let page = q.page.unwrap_or(1).max(1);
    let page_size = q.page_size.unwrap_or(24).clamp(1, 100);
    let offset = (page - 1) * page_size;

    let mut sql = String::from(
        "SELECT id,slug,title,description,article_type,cover_path FROM articles WHERE is_published=TRUE",
    );
    if q.article_type.is_some() {
        sql.push_str(" AND LOWER(REPLACE(REPLACE(article_type,' ','_'),'-','_'))=LOWER(REPLACE(REPLACE(?,' ','_'),'-','_'))");
    }
    if q.category.is_some() {
        sql.push_str(" AND EXISTS (SELECT 1 FROM article_categories ac JOIN categories c ON c.id=ac.category_id WHERE ac.article_id=articles.id AND c.slug=?)");
    }
    if q.tag.is_some() {
        sql.push_str(" AND EXISTS (SELECT 1 FROM article_tags at JOIN tags t ON t.id=at.tag_id WHERE at.article_id=articles.id AND t.slug=?)");
    }
    sql.push_str(" ORDER BY title LIMIT ? OFFSET ?");

    let mut query = sqlx::query(sqlx::AssertSqlSafe(sql));
    if let Some(v) = &q.article_type {
        query = query.bind(v);
    }
    if let Some(v) = &q.category {
        query = query.bind(v);
    }
    if let Some(v) = &q.tag {
        query = query.bind(v);
    }
    let rows = query
        .bind(page_size)
        .bind(offset)
        .fetch_all(&db)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let mut items = Vec::new();
    for row in rows {
        let id: String = row.try_get("id").unwrap_or_default();
        items.push(ArticleSummary {
            id: id.clone(),
            slug: row.try_get("slug").unwrap_or_default(),
            title: row.try_get("title").unwrap_or_default(),
            description: row.try_get("description").ok(),
            article_type: row
                .try_get("article_type")
                .unwrap_or_else(|_| "article".into()),
            cover_path: row.try_get("cover_path").ok(),
            categories: taxonomies(&db, &id, "category").await.unwrap_or_default(),
            tags: taxonomies(&db, &id, "tag").await.unwrap_or_default(),
        });
    }
    Ok(Json(Page {
        items,
        page,
        page_size,
        total: 0,
    }))
}

pub async fn random_article(State(db): State<MySqlPool>) -> Result<Json<ArticleDetail>, ApiError> {
    let row = sqlx::query("SELECT * FROM articles WHERE is_published=TRUE ORDER BY RAND() LIMIT 1")
        .fetch_optional(&db)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("No articles found"))?;
    article_from_row(&db, row).await
}

pub async fn article_detail(
    State(db): State<MySqlPool>,
    Path(slug): Path<String>,
) -> Result<Json<ArticleDetail>, ApiError> {
    let row = sqlx::query("SELECT * FROM articles WHERE slug=? AND is_published=TRUE")
        .bind(&slug)
        .fetch_optional(&db)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found(format!("Article '{}' was not found", slug)))?;
    article_from_row(&db, row).await
}

async fn article_from_row(
    db: &MySqlPool,
    row: sqlx::mysql::MySqlRow,
) -> Result<Json<ArticleDetail>, ApiError> {
    let id: String = row.try_get("id").unwrap_or_default();
    let categories = taxonomies(db, &id, "category").await.unwrap_or_default();
    let tags = taxonomies(db, &id, "tag").await.unwrap_or_default();
    let relation_rows = sqlx::query(
        "SELECT ar.label,a.title,a.slug FROM article_relations ar JOIN articles a ON a.id=ar.related_article_id WHERE ar.article_id=? ORDER BY ar.sort_order"
    ).bind(&id).fetch_all(db).await.map_err(|e| ApiError::internal(e.to_string()))?;
    let relations = relation_rows
        .into_iter()
        .map(|r| RelatedArticle {
            title: r
                .try_get::<Option<String>, _>("label")
                .ok()
                .flatten()
                .or_else(|| r.try_get("title").ok())
                .unwrap_or_default(),
            slug: r.try_get("slug").unwrap_or_default(),
        })
        .collect();
    let metadata = if let Ok(raw) = row.try_get::<serde_json::Value, _>("metadata") {
        raw
    } else if let Ok(raw) = row.try_get::<String, _>("metadata") {
        serde_json::from_str(&raw).unwrap_or_else(|_| serde_json::json!({}))
    } else if let Ok(raw) = row.try_get::<Vec<u8>, _>("metadata") {
        serde_json::from_slice(&raw).unwrap_or_else(|_| serde_json::json!({}))
    } else {
        serde_json::json!({})
    };
    Ok(Json(ArticleDetail {
        summary: ArticleSummary {
            id: id.clone(),
            slug: row.try_get("slug").unwrap_or_default(),
            title: row.try_get("title").unwrap_or_default(),
            description: row.try_get("description").ok(),
            article_type: row
                .try_get("article_type")
                .unwrap_or_else(|_| "article".into()),
            cover_path: row.try_get("cover_path").ok(),
            categories,
            tags,
        },
        body_markdown: row.try_get("body_markdown").unwrap_or_default(),
        spoiler: row.try_get("spoiler").ok(),
        metadata,
        relations,
    }))
}

#[derive(Deserialize, Default)]
pub struct SearchQuery {
    q: Option<String>,
    page: Option<u64>,
    page_size: Option<u64>,
}

pub async fn search(
    State(db): State<MySqlPool>,
    Query(q): Query<SearchQuery>,
) -> Result<Json<Page<ArticleSummary>>, ApiError> {
    let term = q.q.unwrap_or_default().trim().to_lowercase();
    let page = q.page.unwrap_or(1).max(1);
    let page_size = q.page_size.unwrap_or(24).clamp(1, 100);
    if term.is_empty() {
        return Ok(Json(Page {
            items: vec![],
            page,
            page_size,
            total: 0,
        }));
    }
    let pattern = format!("%{}%", term);
    let offset = (page - 1) * page_size;
    let rows = sqlx::query(
        "SELECT id,slug,title,description,article_type,cover_path FROM articles
         WHERE is_published=TRUE AND (LOWER(title) LIKE ? OR LOWER(description) LIKE ? OR LOWER(body_markdown) LIKE ? OR LOWER(CAST(metadata AS CHAR)) LIKE ?)
         ORDER BY title LIMIT ? OFFSET ?"
    ).bind(&pattern).bind(&pattern).bind(&pattern).bind(&pattern).bind(page_size).bind(offset)
        .fetch_all(&db).await.map_err(|e| ApiError::internal(e.to_string()))?;
    let mut items = Vec::new();
    for row in rows {
        let id: String = row.try_get("id").unwrap_or_default();
        items.push(ArticleSummary {
            id: id.clone(),
            slug: row.try_get("slug").unwrap_or_default(),
            title: row.try_get("title").unwrap_or_default(),
            description: row.try_get("description").ok(),
            article_type: row
                .try_get("article_type")
                .unwrap_or_else(|_| "article".into()),
            cover_path: row.try_get("cover_path").ok(),
            categories: taxonomies(&db, &id, "category").await.unwrap_or_default(),
            tags: taxonomies(&db, &id, "tag").await.unwrap_or_default(),
        });
    }
    let total = items.len() as u64;
    Ok(Json(Page {
        items,
        page,
        page_size,
        total,
    }))
}

pub async fn categories(State(db): State<MySqlPool>) -> Result<Json<Vec<Taxonomy>>, ApiError> {
    let rows = sqlx::query("SELECT slug,name FROM categories ORDER BY name")
        .fetch_all(&db)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;
    Ok(Json(
        rows.into_iter()
            .map(|r| Taxonomy {
                slug: r.try_get("slug").unwrap_or_default(),
                name: r.try_get("name").unwrap_or_default(),
            })
            .collect(),
    ))
}

pub async fn tags(State(db): State<MySqlPool>) -> Result<Json<Vec<Taxonomy>>, ApiError> {
    let rows = sqlx::query("SELECT slug,name FROM tags ORDER BY name")
        .fetch_all(&db)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;
    Ok(Json(
        rows.into_iter()
            .map(|r| Taxonomy {
                slug: r.try_get("slug").unwrap_or_default(),
                name: r.try_get("name").unwrap_or_default(),
            })
            .collect(),
    ))
}
