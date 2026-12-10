use anyhow::{Context, Result, anyhow};
use serde_json::{Map, Value};
use sqlx::Row;
use std::{fs, path::Path};
use walkdir::WalkDir;

fn slugify(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if ch.is_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn split_frontmatter(text: &str) -> Result<(toml::Table, String)> {
    let trimmed = text.trim_start_matches('\u{feff}');
    if !trimmed.starts_with("+++") {
        return Ok((toml::Table::new(), trimmed.to_string()));
    }
    let rest = trimmed[3..]
        .trim_start_matches('\r')
        .trim_start_matches('\n');
    let end = rest
        .find("\n+++\n")
        .or_else(|| rest.find("\r\n+++\r\n"))
        .ok_or_else(|| anyhow!("frontmatter is missing its closing +++ delimiter"))?;
    let frontmatter = &rest[..end];
    let body = rest[end..]
        .trim_start_matches("\r\n+++\r\n")
        .trim_start_matches("\n+++\n")
        .trim()
        .to_string();
    let table: toml::Table = toml::from_str(frontmatter).context("invalid TOML frontmatter")?;
    Ok((table, body))
}

fn toml_value(value: &toml::Value) -> Value {
    match value {
        toml::Value::String(v) => Value::String(v.clone()),
        toml::Value::Integer(v) => Value::from(*v),
        toml::Value::Float(v) => Value::from(*v),
        toml::Value::Boolean(v) => Value::from(*v),
        toml::Value::Datetime(v) => Value::String(v.to_string()),
        toml::Value::Array(v) => Value::Array(v.iter().map(toml_value).collect()),
        toml::Value::Table(v) => {
            Value::Object(v.iter().map(|(k, v)| (k.clone(), toml_value(v))).collect())
        }
    }
}

fn string(table: &toml::Table, key: &str) -> Option<String> {
    table.get(key).and_then(|v| v.as_str()).map(str::to_string)
}

fn matches_import_target(path: &Path, source: &Path, only: Option<&str>) -> bool {
    let Some(target) = only else {
        return true;
    };
    path.strip_prefix(source)
        .map(|relative| {
            let relative = relative.to_string_lossy().replace('\\', "/");
            let target = target.trim_end_matches('/');
            relative == target || relative.starts_with(&format!("{target}/"))
        })
        .unwrap_or(false)
}

#[tokio::main]
async fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let only = match args.next() {
        None => None,
        Some(flag) if flag == "--only" => Some(
            args.next()
                .ok_or_else(|| {
                    anyhow!("usage: mangawiki_importer [--only <content-relative-path>]")
                })?
                .replace('\\', "/"),
        ),
        Some(_) => {
            return Err(anyhow!(
                "usage: mangawiki_importer [--only <content-relative-path>]"
            ));
        }
    };
    if args.next().is_some() {
        return Err(anyhow!(
            "usage: mangawiki_importer [--only <content-relative-path>]"
        ));
    }

    dotenvy::from_filename("../backend/.env").ok();
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL")
        .context("DATABASE_URL is missing; add it to Mangawiki-new/backend/.env")?;
    let source = Path::new("../../manga-wiki/content").to_path_buf();
    let source = if source.exists() {
        source
    } else {
        Path::new("B:/wiki manga/manga-wiki/content").to_path_buf()
    };
    if !source.is_dir() {
        return Err(anyhow!("source directory not found: {}", source.display()));
    }

    let pool = sqlx::mysql::MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .context("could not connect to MySQL; verify DATABASE_URL and migration status")?;

    let mut imported = 0usize;
    let mut updated = 0usize;
    let mut skipped = 0usize;
    let mut failed = 0usize;
    let mut seen = Vec::<(String, String)>::new();

    for entry in WalkDir::new(&source).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if !matches_import_target(path, &source, only.as_deref()) {
            continue;
        }
        if !path.is_file() || path.extension().and_then(|v| v.to_str()) != Some("md") {
            continue;
        }
        if path.file_name().and_then(|v| v.to_str()) == Some("_index.md") {
            skipped += 1;
            continue;
        }
        let rel = path.strip_prefix(&source).unwrap_or(path);
        let parent = rel
            .parent()
            .and_then(|p| p.components().next())
            .and_then(|c| c.as_os_str().to_str())
            .unwrap_or("articles");
        let file_stem = path
            .file_stem()
            .and_then(|v| v.to_str())
            .unwrap_or("article");
        let slug = format!("{}/{}", slugify(parent), slugify(file_stem));
        let article_type = match parent.to_ascii_lowercase().as_str() {
            "characters" => "character",
            "locations" => "location",
            "organizations" => "organization",
            "abilities" => "ability",
            "weapons" => "weapon",
            "events" => "event",
            "species" => "species",
            "story-arcs" => "story_arc",
            "chapters" => "chapter",
            "lore" => "lore",
            "clan" => "clan",
            "elements" => "element",
            _ => "article",
        };

        match fs::read_to_string(path)
            .context("read markdown")
            .and_then(|text| split_frontmatter(&text).map(|v| (text, v)))
        {
            Ok((_text, (table, body))) => {
                let title = string(&table, "title").unwrap_or_else(|| file_stem.to_string());
                let description = string(&table, "description");
                let extra = table
                    .get("extra")
                    .and_then(|v| v.as_table())
                    .cloned()
                    .unwrap_or_default();
                let cover = extra
                    .get("cover")
                    .or_else(|| extra.get("portrait"))
                    .and_then(|v| v.as_str())
                    .map(str::to_string);
                let spoiler = extra
                    .get("spoiler")
                    .and_then(|v| v.as_str())
                    .map(str::to_string);
                let article_extra = extra
                    .get("article_type")
                    .and_then(|v| v.as_str())
                    .unwrap_or(article_type);
                let mut metadata_map = Map::new();
                for (key, value) in &extra {
                    if !matches!(
                        key.as_str(),
                        "article_type" | "cover" | "portrait" | "spoiler"
                    ) {
                        metadata_map.insert(key.clone(), toml_value(value));
                    }
                }
                let metadata = serde_json::to_string(&Value::Object(metadata_map))?;
                let id = uuid::Uuid::new_v4().to_string();
                let existing = sqlx::query("SELECT id FROM articles WHERE slug=?")
                    .bind(&slug)
                    .fetch_optional(&pool)
                    .await?;
                match existing {
                    Some(row) => {
                        let existing_id: String = row.try_get("id")?;
                        sqlx::query("UPDATE articles SET title=?,description=?,body_markdown=?,article_type=?,cover_path=?,spoiler=?,metadata=?,is_published=TRUE,updated_at=CURRENT_TIMESTAMP WHERE id=?")
                            .bind(&title).bind(&description).bind(&body).bind(article_extra).bind(&cover).bind(&spoiler).bind(&metadata).bind(&existing_id).execute(&pool).await?;
                        updated += 1;
                        seen.push((slug.clone(), existing_id));
                    }
                    None => {
                        sqlx::query("INSERT INTO articles(id,slug,title,description,body_markdown,article_type,cover_path,spoiler,metadata,is_published) VALUES(?,?,?,?,?,?,?,?,?,TRUE)")
                            .bind(&id).bind(&slug).bind(&title).bind(&description).bind(&body).bind(article_extra).bind(&cover).bind(&spoiler).bind(&metadata).execute(&pool).await?;
                        imported += 1;
                        seen.push((slug.clone(), id));
                    }
                }
            }
            Err(error) => {
                eprintln!("{}: {error:#}", path.display());
                failed += 1;
            }
        }
    }

    if only.is_some() && seen.is_empty() {
        return Err(anyhow!(
            "the selected markdown file was not imported; check the path and importer output"
        ));
    }

    for entry in WalkDir::new(&source).into_iter().filter_map(|e| e.ok()) {
        let path = entry.path();
        if !matches_import_target(path, &source, only.as_deref()) {
            continue;
        }
        if !path.is_file()
            || path.extension().and_then(|v| v.to_str()) != Some("md")
            || path.file_name().and_then(|v| v.to_str()) == Some("_index.md")
        {
            continue;
        }
        let text = match fs::read_to_string(path) {
            Ok(v) => v,
            Err(_) => continue,
        };
        let (table, _) = match split_frontmatter(&text) {
            Ok(v) => v,
            Err(_) => continue,
        };
        let rel = path.strip_prefix(&source).unwrap_or(path);
        let parent = rel
            .parent()
            .and_then(|p| p.components().next())
            .and_then(|c| c.as_os_str().to_str())
            .unwrap_or("articles");
        let file_stem = path
            .file_stem()
            .and_then(|v| v.to_str())
            .unwrap_or("article");
        let slug = format!("{}/{}", slugify(parent), slugify(file_stem));
        let article_id = match seen.iter().find(|(s, _)| s == &slug) {
            Some((_, id)) => id.clone(),
            None => continue,
        };

        if let Some(tax) = table.get("taxonomies").and_then(|v| v.as_table()) {
            sqlx::query("DELETE FROM article_categories WHERE article_id=?")
                .bind(&article_id)
                .execute(&pool)
                .await?;
            if let Some(categories) = tax.get("categories").and_then(|v| v.as_array()) {
                for cat in categories.iter().filter_map(|v| v.as_str()) {
                    let cat_slug = slugify(cat);
                    sqlx::query("INSERT IGNORE INTO categories(slug,name) VALUES(?,?)")
                        .bind(&cat_slug)
                        .bind(cat)
                        .execute(&pool)
                        .await?;
                    let id: u64 = sqlx::query("SELECT id FROM categories WHERE slug=?")
                        .bind(&cat_slug)
                        .fetch_one(&pool)
                        .await?
                        .try_get("id")?;
                    sqlx::query(
                        "INSERT IGNORE INTO article_categories(article_id,category_id) VALUES(?,?)",
                    )
                    .bind(&article_id)
                    .bind(id)
                    .execute(&pool)
                    .await?;
                }
            }
            sqlx::query("DELETE FROM article_tags WHERE article_id=?")
                .bind(&article_id)
                .execute(&pool)
                .await?;
            if let Some(tags) = tax.get("tags").and_then(|v| v.as_array()) {
                for tag in tags.iter().filter_map(|v| v.as_str()) {
                    let tag_slug = slugify(tag);
                    sqlx::query("INSERT IGNORE INTO tags(slug,name) VALUES(?,?)")
                        .bind(&tag_slug)
                        .bind(tag)
                        .execute(&pool)
                        .await?;
                    let id: u64 = sqlx::query("SELECT id FROM tags WHERE slug=?")
                        .bind(&tag_slug)
                        .fetch_one(&pool)
                        .await?
                        .try_get("id")?;
                    sqlx::query("INSERT IGNORE INTO article_tags(article_id,tag_id) VALUES(?,?)")
                        .bind(&article_id)
                        .bind(id)
                        .execute(&pool)
                        .await?;
                }
            }
        }
        let extra = table.get("extra").and_then(|v| v.as_table());
        sqlx::query("DELETE FROM article_relations WHERE article_id=?")
            .bind(&article_id)
            .execute(&pool)
            .await?;
        if let Some(related) = extra
            .and_then(|v| v.get("related"))
            .and_then(|v| v.as_array())
        {
            for (index, item) in related.iter().enumerate() {
                if let Some(item_table) = item.as_table() {
                    let title = item_table
                        .get("title")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let url = item_table.get("url").and_then(|v| v.as_str()).unwrap_or("");
                    let related_slug = url.trim_matches('/').trim_end_matches('/');
                    if let Some(row) = sqlx::query("SELECT id FROM articles WHERE slug=?")
                        .bind(related_slug)
                        .fetch_optional(&pool)
                        .await?
                    {
                        let related_id: String = row.try_get("id")?;
                        sqlx::query("INSERT IGNORE INTO article_relations(article_id,related_article_id,label,sort_order) VALUES(?,?,?,?)")
                            .bind(&article_id).bind(&related_id).bind(title).bind(index as i32).execute(&pool).await?;
                    }
                }
            }
        }
    }

    let mut unpublished = 0usize;
    if only.is_none() && failed == 0 {
        let rows = sqlx::query("SELECT id,slug FROM articles WHERE is_published=TRUE")
            .fetch_all(&pool)
            .await?;
        for row in rows {
            let id: String = row.try_get("id")?;
            let slug: String = row.try_get("slug")?;
            if !seen.iter().any(|(source_slug, _)| source_slug == &slug) {
                sqlx::query("UPDATE articles SET is_published=FALSE WHERE id=?")
                    .bind(id)
                    .execute(&pool)
                    .await?;
                unpublished += 1;
            }
        }
    }

    println!(
        "Import summary: imported={imported}, updated={updated}, unpublished={unpublished}, skipped={skipped}, failed={failed}"
    );
    Ok(())
}
