// src-tauri/src/lib.rs
mod db;

use db::{Channel, DbState, News, NewsInput};
use tauri::{Manager, State};

#[tauri::command]
async fn fetch_rss(url: String) -> Result<String, String> {
    reqwest::get(&url)
        .await
        .map_err(|e| e.to_string())?
        .text()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_channels(state: State<'_, DbState>) -> Result<Vec<Channel>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::get_channels(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_news(state: State<'_, DbState>, channel_feed: Option<String>) -> Result<Vec<News>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::get_news(&conn, channel_feed.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_channel_and_news(
    state: State<'_, DbState>,
    title: String,
    feed_url: String,
    site_link: String,
    items: Vec<NewsInput>,
) -> Result<Channel, String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    db::save_channel_and_news(&mut conn, &title, &feed_url, &site_link, &items)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_news_saved(state: State<'_, DbState>, id: i64, is_saved: bool) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::set_news_saved(&conn, id, is_saved).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_channel(state: State<'_, DbState>, feed_url: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::delete_channel(&conn, &feed_url).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_dir)?;
            let db_path = app_dir.join("rss_reader.db");
            let db_state = DbState::open(&db_path)?;
            app.manage(db_state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            fetch_rss,
            get_channels,
            get_news,
            save_channel_and_news,
            set_news_saved,
            delete_channel,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
