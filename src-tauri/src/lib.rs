use std::sync::{Arc, Mutex};

use input::InputHandler;
use serde::{Deserialize, Serialize};
use tauri::Manager;

mod commands;
mod input;
mod websocket;

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
enum InputMethod {
    Keyboard,
    Controller,
}

struct AppState {
    input_method: Arc<Mutex<InputMethod>>,
    input_handler: Arc<Mutex<Option<InputHandler>>>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            input_method: Arc::new(Mutex::new(InputMethod::Controller)),
            input_handler: Arc::new(Mutex::new(None)),
        })
        .setup(|app| {
            let handle = app.handle();
            let window = handle.get_webview_window("main").unwrap();
            let window_clone = window.clone();
            let input_method = app.state::<AppState>().input_method.clone();

            let handler = InputHandler::new(window_clone, input_method);
            let app_state = app.state::<AppState>();
            *app_state.input_handler.lock().unwrap() = Some(handler);

            #[cfg(debug_assertions)]
            window.open_devtools();

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::set_input_method,
            commands::update_rover_ip
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
