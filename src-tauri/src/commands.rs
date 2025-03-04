use tauri::State;

use crate::{AppState, InputMethod};

#[tauri::command]
pub fn set_input_method(method: String, state: State<AppState>) -> String {
    let mut input = state.input_method.lock().unwrap();
    *input = match method.as_str() {
        "keyboard" => InputMethod::Keyboard,
        "controller" => InputMethod::Controller,
        _ => return "invalid input method".to_string()
    };

    format!("input method set to {:?}", *input)
}

#[tauri::command]
pub fn update_rover_ip(ip: String, state: State<AppState>) -> Result<String, String> {
    if let Some(handler) = &mut *state.input_handler.lock().unwrap() {
        handler.connect_to_rover(&ip);
        Ok(format!("Connected to {}", ip))
    } else {
        Err("Input handler not initialized".to_string())
    }
}