// src-tauri/src/queries.rs
use crate::db::{Db, Session};
use anyhow::Result;
use chrono::{DateTime, Duration, Local, NaiveDateTime, TimeZone, Utc};
use std::collections::HashMap;
use std::sync::Arc; // For shared database reference

// NEW: This struct will be serialized and sent to the frontend
#[derive(serde::Serialize, Clone)]
pub struct UsageStat {
    app_name: String,
    minutes: f64,
    percentage: f64,
    bar_chars: String, // To help with simple UI bar
}

// Helper to convert chrono::DateTime<Utc> to an expected string format
fn parse_datetime_local(datetime_str: &str) -> Result<DateTime<Utc>, String> {
    let fmt = "%Y-%m-%d %H:%M";
    let naive = NaiveDateTime::parse_from_str(datetime_str, fmt)
        .map_err(|e| format!("Failed to parse date-time string: {}", e))?;
    Local.from_local_datetime(&naive)
        .single()
        .map(|dt| dt.with_timezone(&Utc))
        .ok_or_else(|| "Ambiguous or non-existent local time".to_string())
}

// Main function to calculate and return usage stats
fn get_usage_for_range_internal(
    db: &Arc<Db>, // NEW: Takes Arc<Db>
    from_utc: DateTime<Utc>,
    to_utc: DateTime<Utc>,
    top_n: usize,
) -> Result<Vec<UsageStat>, anyhow::Error> {
    let sessions = db.sessions_between(from_utc, to_utc)?;

    let mut per_app: HashMap<String, i64> = HashMap::new();
    let mut total_ms: i64 = 0;

    for s in sessions {
        let start = s.started_at.max(from_utc);
        let end = s.ended_at.min(to_utc);
        let dur = end - start;
        let ms = dur.num_milliseconds().max(0);

        *per_app.entry(s.app_name).or_default() += ms;
        total_ms += ms;
    }

    if total_ms == 0 {
        return Ok(Vec::new()); // Return empty if no usage
    }

    let mut items: Vec<(String, i64)> = per_app.into_iter().collect();
    items.sort_by_key(|(_, ms)| -ms);

    let mut stats = Vec::new();
    let mut count = 0;
    for (app, ms) in items {
        if count >= top_n {
            break;
        }
        let percentage = (ms as f64 / total_ms as f64) * 100.0;
        let minutes = ms as f64 / 1000.0 / 60.0;

        let bar_len = (percentage / 2.0).round() as usize; // max ~50 chars
        let bar = "█".repeat(bar_len);

        stats.push(UsageStat {
            app_name: app,
            minutes,
            percentage,
            bar_chars: bar,
        });
        count += 1;
    }

    Ok(stats)
}

// --- Tauri Commands (callable from JavaScript frontend) ---

#[tauri::command]
pub fn get_today_stats(
    db_state: tauri::State<'_, Arc<Db>> // NEW: Tauri manages the DB state
) -> Result<Vec<UsageStat>, String> { // Return type includes String for errors to JS
    let now_local = Local::now();
    let start_of_day_local = now_local.date_naive().and_hms_opt(0, 0, 0).unwrap();

    let start_utc = Local
        .from_local_datetime(&start_of_day_local)
        .single()
        .unwrap()
        .with_timezone(&Utc);
    let end_utc = now_local.with_timezone(&Utc);

    get_usage_for_range_internal(&db_state, start_utc, end_utc, usize::MAX)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_week_stats(
    db_state: tauri::State<'_, Arc<Db>>,
    top: u32, // Passed from frontend
) -> Result<Vec<UsageStat>, String> {
    let now = Utc::now();
    let one_week_ago = now - Duration::days(7);

    get_usage_for_range_internal(&db_state, one_week_ago, now, top as usize)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_range_stats(
    db_state: tauri::State<'_, Arc<Db>>,
    from_str: String, // Received as string from JS
    to_str: String,   // Received as string from JS
) -> Result<Vec<UsageStat>, String> {
    let from_utc = parse_datetime_local(&from_str)?;
    let to_utc = parse_datetime_local(&to_str)?;

    get_usage_for_range_internal(&db_state, from_utc, to_utc, usize::MAX)
        .map_err(|e| e.to_string())
}


// Optional: For generating fake data from the UI (e.g., a dev button)
#[tauri::command]
pub fn generate_fake_data(db_state: tauri::State<'_, Arc<Db>>) -> Result<String, String> {
    println!("[Frontend] Generating fake data...");

    let now_local = Local::now();
    let date = now_local.date_naive();

    let make_time = |hour: u32, minute: u32| {
        let naive = date.and_hms_opt(hour, minute, 0).unwrap();
        let local_dt = Local.from_local_datetime(&naive).single().unwrap();
        local_dt.with_timezone(&Utc)
    };

    let sessions = vec![
        Session {
            app_name: "VSCode".to_string(),
            window_title: "project-usage-tracker".to_string(),
            started_at: make_time(9, 0),
            ended_at: make_time(11, 0),
        },
        Session {
            app_name: "Chrome".to_string(),
            window_title: "YouTube".to_string(),
            started_at: make_time(11, 0),
            ended_at: make_time(12, 0),
        },
        Session {
            app_name: "Chrome".to_string(),
            window_title: "StackOverflow".to_string(),
            started_at: make_time(13, 0),
            ended_at: make_time(14, 30),
        },
        Session {
            app_name: "Discord".to_string(),
            window_title: "Friends server".to_string(),
            started_at: make_time(21, 0),
            ended_at: make_time(22, 0),
        },
    ];

    for s in &sessions {
        db_state.insert_session(s).map_err(|e| e.to_string())?;
    }

    Ok(format!("Inserted {} fake sessions.", sessions.len()))
}