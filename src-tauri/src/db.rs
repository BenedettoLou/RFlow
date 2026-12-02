use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct News {
    pub id: i64,
    pub link: String,
    pub channel_feed: String,
    pub title: String,
    pub preview: String,
    pub image: String,
    pub pub_date: String,
    pub pub_timestamp: i64,
    pub is_saved: bool,
    pub tag_ids: Vec<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewsInput {
    pub link: String,
    pub channel_feed: String,
    pub title: String,
    pub preview: String,
    pub image: String,
    pub pub_date: String,
    pub pub_timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Channel {
    pub id: i64,
    pub title: String,
    pub feed_url: String,
    pub site_link: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tag {
    pub id: i64,
    pub name: String,
}

pub struct DbState(pub Mutex<Connection>);

impl DbState {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        let conn = Connection::open(path)?;
        init_schema(&conn)?;
        Ok(Self(Mutex::new(conn)))
    }
}

pub fn init_schema(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "
        PRAGMA foreign_keys = ON;
        PRAGMA journal_mode = WAL;

        CREATE TABLE IF NOT EXISTS channels (
            id        INTEGER PRIMARY KEY AUTOINCREMENT,
            title     TEXT NOT NULL,
            feed_url  TEXT NOT NULL UNIQUE,
            site_link TEXT NOT NULL DEFAULT ''
        );

        CREATE TABLE IF NOT EXISTS news (
            id            INTEGER PRIMARY KEY AUTOINCREMENT,
            link          TEXT NOT NULL,
            channel_feed  TEXT NOT NULL,
            title         TEXT NOT NULL DEFAULT '',
            preview       TEXT NOT NULL DEFAULT '',
            image         TEXT NOT NULL DEFAULT '',
            pub_date      TEXT NOT NULL DEFAULT '',
            pub_timestamp INTEGER NOT NULL DEFAULT 0,
            is_saved      INTEGER NOT NULL DEFAULT 0,
            UNIQUE(channel_feed, link),
            FOREIGN KEY (channel_feed) REFERENCES channels(feed_url) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS tags (
            id   INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE COLLATE NOCASE
        );

        CREATE TABLE IF NOT EXISTS news_tags (
            news_id INTEGER NOT NULL,
            tag_id  INTEGER NOT NULL,
            PRIMARY KEY (news_id, tag_id),
            FOREIGN KEY (news_id) REFERENCES news(id) ON DELETE CASCADE,
            FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE
        );

        CREATE INDEX IF NOT EXISTS idx_news_channel_feed ON news(channel_feed);
        CREATE INDEX IF NOT EXISTS idx_news_pub_timestamp ON news(pub_timestamp DESC);
        CREATE INDEX IF NOT EXISTS idx_news_tags_news_id ON news_tags(news_id);
        CREATE INDEX IF NOT EXISTS idx_news_tags_tag_id ON news_tags(tag_id);
        ",
    )?;

    // Safe migration for older databases created before `is_saved` existed
    let mut stmt = conn.prepare("PRAGMA table_info(news)")?;
    let has_is_saved = stmt
        .query_map([], |row| row.get::<_, String>(1))?
        .filter_map(Result::ok)
        .any(|col| col == "is_saved");

    if !has_is_saved {
        conn.execute(
            "ALTER TABLE news ADD COLUMN is_saved INTEGER NOT NULL DEFAULT 0",
            [],
        )?;
    }

    Ok(())
}

pub fn get_channels(conn: &Connection) -> rusqlite::Result<Vec<Channel>> {
    let mut stmt =
        conn.prepare("SELECT id, title, feed_url, site_link FROM channels ORDER BY id ASC")?;
    let rows = stmt.query_map([], |row| {
        Ok(Channel {
            id: row.get(0)?,
            title: row.get(1)?,
            feed_url: row.get(2)?,
            site_link: row.get(3)?,
        })
    })?;
    rows.collect()
}

pub fn get_tags(conn: &Connection) -> rusqlite::Result<Vec<Tag>> {
    let mut stmt =
        conn.prepare("SELECT id, name FROM tags ORDER BY name COLLATE NOCASE ASC, id ASC")?;
    let rows = stmt.query_map([], |row| {
        Ok(Tag {
            id: row.get(0)?,
            name: row.get(1)?,
        })
    })?;
    rows.collect()
}

pub fn create_tag(conn: &Connection, name: &str) -> rusqlite::Result<Tag> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(rusqlite::Error::InvalidParameterName(
            "Tag name cannot be empty".into(),
        ));
    }

    conn.execute(
        "INSERT OR IGNORE INTO tags (name) VALUES (?1)",
        params![trimmed],
    )?;

    conn.query_row(
        "SELECT id, name FROM tags WHERE name = ?1 COLLATE NOCASE",
        params![trimmed],
        |row| {
            Ok(Tag {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        },
    )
}

pub fn rename_tag(conn: &Connection, id: i64, name: &str) -> rusqlite::Result<()> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(rusqlite::Error::InvalidParameterName(
            "Tag name cannot be empty".into(),
        ));
    }
    conn.execute(
        "UPDATE tags SET name = ?1 WHERE id = ?2",
        params![trimmed, id],
    )?;
    Ok(())
}

pub fn delete_tag(conn: &Connection, id: i64) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM tags WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn add_news_tag(conn: &Connection, news_id: i64, tag_id: i64) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE news SET is_saved = 1 WHERE id = ?1",
        params![news_id],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO news_tags (news_id, tag_id) VALUES (?1, ?2)",
        params![news_id, tag_id],
    )?;
    Ok(())
}

pub fn remove_news_tag(conn: &Connection, news_id: i64, tag_id: i64) -> rusqlite::Result<()> {
    conn.execute(
        "DELETE FROM news_tags WHERE news_id = ?1 AND tag_id = ?2",
        params![news_id, tag_id],
    )?;
    Ok(())
}

pub fn clear_news_tags(conn: &Connection, news_id: i64) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM news_tags WHERE news_id = ?1", params![news_id])?;
    Ok(())
}

fn load_news_tags_map(conn: &Connection) -> rusqlite::Result<HashMap<i64, Vec<i64>>> {
    let mut stmt = conn.prepare("SELECT news_id, tag_id FROM news_tags ORDER BY tag_id ASC")?;
    let rows = stmt.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))?;

    let mut map: HashMap<i64, Vec<i64>> = HashMap::new();
    for row in rows {
        let (news_id, tag_id) = row?;
        map.entry(news_id).or_default().push(tag_id);
    }
    Ok(map)
}

pub fn get_news(conn: &Connection, channel_feed: Option<&str>) -> rusqlite::Result<Vec<News>> {
    let mut tags_map = load_news_tags_map(conn)?;
    let mut items = Vec::new();

    if let Some(feed) = channel_feed {
        let mut stmt = conn.prepare(
            "SELECT id, link, channel_feed, title, preview, image, pub_date, pub_timestamp, is_saved
             FROM news
             WHERE channel_feed = ?1
             ORDER BY pub_timestamp DESC, id DESC",
        )?;
        let rows = stmt.query_map(params![feed], map_news_row)?;
        for row in rows {
            let mut item = row?;
            if let Some(tids) = tags_map.remove(&item.id) {
                item.tag_ids = tids;
            }
            items.push(item);
        }
    } else {
        let mut stmt = conn.prepare(
            "SELECT id, link, channel_feed, title, preview, image, pub_date, pub_timestamp, is_saved
             FROM news
             ORDER BY pub_timestamp DESC, id DESC",
        )?;
        let rows = stmt.query_map([], map_news_row)?;
        for row in rows {
            let mut item = row?;
            if let Some(tids) = tags_map.remove(&item.id) {
                item.tag_ids = tids;
            }
            items.push(item);
        }
    }
    Ok(items)
}

fn map_news_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<News> {
    Ok(News {
        id: row.get(0)?,
        link: row.get(1)?,
        channel_feed: row.get(2)?,
        title: row.get(3)?,
        preview: row.get(4)?,
        image: row.get(5)?,
        pub_date: row.get(6)?,
        pub_timestamp: row.get(7)?,
        is_saved: row.get::<_, i64>(8)? != 0,
        tag_ids: Vec::new(),
    })
}

pub fn save_channel_and_news(
    conn: &mut Connection,
    title: &str,
    feed_url: &str,
    site_link: &str,
    items: &[NewsInput],
) -> rusqlite::Result<Channel> {
    let tx = conn.transaction()?;

    tx.execute(
        "INSERT INTO channels (title, feed_url, site_link)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(feed_url) DO UPDATE SET
             title = excluded.title,
             site_link = excluded.site_link",
        params![title, feed_url, site_link],
    )?;

    {
        let mut stmt = tx.prepare(
            "INSERT INTO news (link, channel_feed, title, preview, image, pub_date, pub_timestamp)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(channel_feed, link) DO UPDATE SET
                 title = excluded.title,
                 preview = excluded.preview,
                 image = excluded.image,
                 pub_date = excluded.pub_date,
                 pub_timestamp = excluded.pub_timestamp",
        )?;

        for item in items {
            let item_feed = if item.channel_feed.is_empty() {
                feed_url
            } else {
                item.channel_feed.as_str()
            };
            stmt.execute(params![
                item.link,
                item_feed,
                item.title,
                item.preview,
                item.image,
                item.pub_date,
                item.pub_timestamp,
            ])?;
        }
    }

    let channel = tx.query_row(
        "SELECT id, title, feed_url, site_link FROM channels WHERE feed_url = ?1",
        params![feed_url],
        |row| {
            Ok(Channel {
                id: row.get(0)?,
                title: row.get(1)?,
                feed_url: row.get(2)?,
                site_link: row.get(3)?,
            })
        },
    )?;

    tx.commit()?;
    Ok(channel)
}

pub fn set_news_saved(conn: &Connection, id: i64, is_saved: bool) -> rusqlite::Result<()> {
    if is_saved {
        conn.execute("UPDATE news SET is_saved = 1 WHERE id = ?1", params![id])?;
    } else {
        conn.execute("UPDATE news SET is_saved = 0 WHERE id = ?1", params![id])?;
        conn.execute("DELETE FROM news_tags WHERE news_id = ?1", params![id])?;
    }
    Ok(())
}

pub fn delete_channel(conn: &Connection, feed_url: &str) -> rusqlite::Result<()> {
    conn.execute(
        "DELETE FROM channels WHERE feed_url = ?1",
        params![feed_url],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_save_query_multi_tags_and_cascade_delete() {
        let mut conn = Connection::open_in_memory().unwrap();
        init_schema(&conn).unwrap();

        let feed = "https://example.com/feed.xml";
        let items = vec![
            NewsInput {
                link: "https://example.com/1".into(),
                channel_feed: feed.into(),
                title: "Older".into(),
                preview: "Old preview".into(),
                image: "".into(),
                pub_date: "2026-01-01T00:00:00Z".into(),
                pub_timestamp: 1000,
            },
            NewsInput {
                link: "https://example.com/2".into(),
                channel_feed: feed.into(),
                title: "Newer".into(),
                preview: "New preview".into(),
                image: "https://example.com/img.png".into(),
                pub_date: "2026-01-02T00:00:00Z".into(),
                pub_timestamp: 2000,
            },
        ];

        let ch = save_channel_and_news(&mut conn, "Example", feed, "https://example.com", &items)
            .unwrap();
        assert_eq!(ch.feed_url, feed);

        let news = get_news(&conn, None).unwrap();
        assert_eq!(news.len(), 2);
        assert_eq!(news[0].title, "Newer");
        assert!(!news[0].is_saved);
        assert!(news[0].tag_ids.is_empty());

        // Create multiple tags and assign both to the same news article
        let t_rust = create_tag(&conn, "Rust").unwrap();
        let t_work = create_tag(&conn, "Work").unwrap();
        // Case-insensitive duplicate returns existing tag
        let t_rust_dup = create_tag(&conn, "rust").unwrap();
        assert_eq!(t_rust.id, t_rust_dup.id);
        assert_eq!(get_tags(&conn).unwrap().len(), 2);

        add_news_tag(&conn, news[0].id, t_rust.id).unwrap();
        add_news_tag(&conn, news[0].id, t_work.id).unwrap();

        // Feed refresh upsert preserves is_saved and all assigned tags
        save_channel_and_news(&mut conn, "Example", feed, "https://example.com", &items).unwrap();
        let refreshed = get_news(&conn, None).unwrap();
        assert!(refreshed[0].is_saved);
        assert_eq!(refreshed[0].tag_ids, vec![t_rust.id, t_work.id]);

        // Removing one tag keeps the other
        remove_news_tag(&conn, refreshed[0].id, t_rust.id).unwrap();
        let after_remove = get_news(&conn, None).unwrap();
        assert_eq!(after_remove[0].tag_ids, vec![t_work.id]);

        // Deleting a tag keeps the article saved, now untagged
        delete_tag(&conn, t_work.id).unwrap();
        let after_delete_tag = get_news(&conn, None).unwrap();
        assert!(after_delete_tag[0].is_saved);
        assert!(after_delete_tag[0].tag_ids.is_empty());

        // Re-tag then unsave clears tags too
        add_news_tag(&conn, after_delete_tag[0].id, t_rust.id).unwrap();
        set_news_saved(&conn, after_delete_tag[0].id, false).unwrap();
        let unsaved = get_news(&conn, None).unwrap();
        assert!(!unsaved[0].is_saved);
        assert!(unsaved[0].tag_ids.is_empty());

        delete_channel(&conn, feed).unwrap();
        assert!(get_channels(&conn).unwrap().is_empty());
        assert!(get_news(&conn, None).unwrap().is_empty());
    }
}
