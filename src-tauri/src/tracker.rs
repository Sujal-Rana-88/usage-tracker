// src-tauri/src/tracker.rs
use crate::db::{Db, Session};
use anyhow::Result;
use chrono::Utc;
use std::sync::Arc; // For shared database reference
use std::thread;
use std::time::Duration as StdDuration; // Aliased to avoid conflict

pub fn handle_track_daemon(db: &Arc<Db>) -> Result<()> { // NEW: Takes Arc<Db>
    println!("[Tracker] Starting tracking daemon...");

    let mut last_app: Option<String> = None;
    let mut last_title: Option<String> = None;
    let mut session_start_time: Option<chrono::DateTime<Utc>> = None;

    loop {
        let active_window = x_win::get_active_window();

        let (current_app_name, current_window_title) = match active_window {
            Ok(window) => (window.info.name, window.title),
            Err(_) => ("Idle".to_string(), "Idle".to_string()),
        };

        if last_app.as_deref() != Some(&current_app_name)
            || last_title.as_deref() != Some(&current_window_title)
        {
            let now = Utc::now();

            if let (Some(app), Some(title), Some(start_time)) =
                (last_app, last_title, session_start_time)
            {
                if (now - start_time).num_seconds() > 1 {
                    println!(
                        "[Tracker] Saving session: {} - {} ({}s)",
                        app,
                        title,
                        (now - start_time).num_seconds()
                    );
                    let session = Session {
                        app_name: app,
                        window_title: title,
                        started_at: start_time,
                        ended_at: now,
                    };
                    // Use the shared DB reference
                    if let Err(e) = db.insert_session(&session) {
                        eprintln!("[Tracker] Failed to insert session: {}", e);
                    }
                }
            }

            last_app = Some(current_app_name.to_string());
            last_title = Some(current_window_title.to_string());
            session_start_time = Some(now);
        }

        thread::sleep(StdDuration::from_secs(3));
    }
}