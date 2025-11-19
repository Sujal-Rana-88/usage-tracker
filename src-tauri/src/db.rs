// src-tauri/src/db.rs
use anyhow::Result;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use std::sync::{Arc, Mutex}; // NEW: For thread-safe DB access

pub struct Db {
    // NEW: Wrap the connection in a Mutex for safe multi-threaded access
    conn: Mutex<Connection>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)] // NEW: Added serde traits for frontend
pub struct Session {
    pub app_name: String,
    pub window_title: String,
    pub started_at: DateTime<Utc>,
    pub ended_at: DateTime<Utc>,
}

impl Db {
    pub fn open(path: &str) -> Result<Arc<Db>> { // NEW: Returns Arc<Db>
        let conn = Connection::open(path)?;
        let db = Self { conn: Mutex::new(conn) }; // NEW: Wrap in Mutex
        db.init_schema()?;
        Ok(Arc::new(db)) // NEW: Wrap in Arc
    }

    fn init_schema(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap(); // NEW: Lock the mutex to access connection
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS events (
                id            INTEGER PRIMARY KEY AUTOINCREMENT,
                app_name      TEXT NOT NULL,
                window_title  TEXT NOT NULL,
                started_at    TEXT NOT NULL, -- ISO 8601
                ended_at      TEXT NOT NULL  -- ISO 8601
            );
            CREATE INDEX IF NOT EXISTS idx_started_at ON events (started_at);
            CREATE INDEX IF NOT EXISTS idx_ended_at ON events (ended_at);
            "#,
        )?;
        Ok(())
    }

    /// Insert a finished session.
    pub fn insert_session(&self, session: &Session) -> Result<()> {
        let conn = self.conn.lock().unwrap(); // NEW: Lock the mutex
        conn.execute(
            r#"
            INSERT INTO events (app_name, window_title, started_at, ended_at)
            VALUES (?1, ?2, ?3, ?4)
            "#,
            params![
                session.app_name,
                session.window_title,
                session.started_at.to_rfc3339(),
                session.ended_at.to_rfc3339()
            ],
        )?;
        Ok(())
    }

    /// Query sessions between from and to (UTC).
    pub fn sessions_between(
        &self,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
    ) -> Result<Vec<Session>> {
        let conn = self.conn.lock().unwrap(); // NEW: Lock the mutex
        let mut stmt = conn.prepare(
            r#"
            SELECT app_name, window_title, started_at, ended_at
            FROM events
            WHERE started_at < ?2 AND ended_at > ?1
            "#,
        )?;

        let rows = stmt.query_map(
            params![from.to_rfc3339(), to.to_rfc3339()],
            |row| {
                let app_name: String = row.get(0)?;
                let window_title: String = row.get(1)?;
                let started_at_str: String = row.get(2)?;
                let ended_at_str: String = row.get(3)?;

                let started_at = started_at_str.parse::<DateTime<Utc>>().unwrap();
                let ended_at = ended_at_str.parse::<DateTime<Utc>>().unwrap();

                Ok(Session {
                    app_name,
                    window_title,
                    started_at,
                    ended_at,
                })
            },
        )?;

        let mut sessions = Vec::new();
        for r in rows {
            sessions.push(r?);
        }

        Ok(sessions)
    }
}