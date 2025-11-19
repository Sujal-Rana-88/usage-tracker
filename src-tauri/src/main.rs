// src-tauri/src/main.rs

// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod db;
mod queries;
mod tracker;

use std::sync::Arc;
use tauri::Manager; // For app.state()

fn main() {
    // Initialize the database connection, wrapped in Arc for sharing
    // The database file will be created relative to the executable path
    let db_path = "../usage_tracker.db";
    let db_arc = db::Db::open(db_path)
        .expect("Failed to open or initialize the database");

    let db_for_tracker = Arc::clone(&db_arc); // Clone for the tracker thread

    tauri::Builder::default()
        .setup(move |_app| {
            // Spawn the tracking daemon in a separate thread
            // It needs its own clone of the Arc<Db>
            std::thread::spawn(move || {
                if let Err(e) = tracker::handle_track_daemon(&db_for_tracker) {
                    eprintln!("Error in tracking daemon: {}", e);
                }
            });

            Ok(())
        })
        .manage(db_arc) // Make the Arc<Db> available to Tauri commands
        .invoke_handler(tauri::generate_handler![
            queries::get_today_stats,
            queries::get_week_stats,
            queries::get_range_stats,
            queries::generate_fake_data, // Optional: for testing via UI
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}