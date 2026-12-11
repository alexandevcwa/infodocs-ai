pub mod models;

use sqlx::postgres::PgPoolOptions;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    dotenvy::dotenv().ok();
    tauri::Builder::default()
        .setup(|_app| {
            let port = std::env::var("POSTGRES_PORT").unwrap_or_else(|_| "5432".into());
            let host = std::env::var("POSTGRES_HOST").unwrap_or_else(|_| "localhost".into());
            let username = std::env::var("APP_DB_USER").unwrap_or_else(|_| "postgres".into());
            let password = std::env::var("APP_DB_PASSWORD").unwrap_or_else(|_| "postgres".into());
            let database = std::env::var("APP_DB_NAME").unwrap_or_else(|_| "postgres".into());

            let database_url = format!(
                "postgresql://{}:{}@{}:{}/{}",
                username, password, host, port, database
            );

            tauri::async_runtime::block_on(async move {
                let pool = PgPoolOptions::new()
                    .max_connections(3)
                    .connect(&database_url)
                    .await?;

                // Ejecuta todas las migraciones pendientes en ./migrations
                sqlx::migrate!("./migrations").run(&pool).await?;

                Ok::<_, Box<dyn std::error::Error>>(())
            })?;
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
