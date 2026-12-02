// src-tauri/src/lib.rs
mod db;

use db::{Channel, DbState, News, NewsInput, Tag};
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
fn get_tags(state: State<'_, DbState>) -> Result<Vec<Tag>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::get_tags(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
fn create_tag(state: State<'_, DbState>, name: String) -> Result<Tag, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::create_tag(&conn, &name).map_err(|e| e.to_string())
}

#[tauri::command]
fn rename_tag(state: State<'_, DbState>, id: i64, name: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::rename_tag(&conn, id, &name).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_tag(state: State<'_, DbState>, id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::delete_tag(&conn, id).map_err(|e| e.to_string())
}

#[tauri::command]
fn add_news_tag(state: State<'_, DbState>, news_id: i64, tag_id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::add_news_tag(&conn, news_id, tag_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn remove_news_tag(state: State<'_, DbState>, news_id: i64, tag_id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::remove_news_tag(&conn, news_id, tag_id).map_err(|e| e.to_string())
}

#[tauri::command]
fn clear_news_tags(state: State<'_, DbState>, news_id: i64) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    db::clear_news_tags(&conn, news_id).map_err(|e| e.to_string())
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
            get_tags,
            create_tag,
            rename_tag,
            delete_tag,
            add_news_tag,
            remove_news_tag,
            clear_news_tags,
            get_news,
            save_channel_and_news,
            set_news_saved,
            delete_channel,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
