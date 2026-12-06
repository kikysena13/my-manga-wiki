mod app;
mod config;
mod db;
mod error;
mod models;
mod routes;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_target(false)
        .compact()
        .init();
    let config = config::Config::from_env()?;
    let pool = db::connect(&config.database_url).await?;
    let app = app::create_app(pool);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    tracing::info!("Mayien Archive API listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await?;
    Ok(())
}
