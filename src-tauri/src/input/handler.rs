use device_query::{DeviceQuery, DeviceState, Keycode};
use gilrs::{Axis, Button, Event, GamepadId, Gilrs};
use serde::Serialize;
use std::{
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};
use tauri::WebviewWindow;
use tokio::runtime::Runtime;

use super::{ControllerState, KeyboardState};
use crate::{
    websocket::{InputState, WebSocketClient},
    InputMethod,
};

#[derive(Clone)]
pub struct InputHandler {
    gilrs: Arc<Mutex<Gilrs>>,
    device_state: DeviceState,
    active_gamepad: Option<GamepadId>,
    controller_state: Arc<Mutex<ControllerState>>,
    keyboard_state: Arc<Mutex<KeyboardState>>,
    window: WebviewWindow,
    input_method: Arc<Mutex<InputMethod>>,
    ws_client: Option<WebSocketClient>,
    runtime: Arc<Runtime>,
}

impl InputHandler {
    pub fn new(window: WebviewWindow, input_method: Arc<Mutex<InputMethod>>) -> Self {
        let runtime = Arc::new(Runtime::new().unwrap());

        Self {
            gilrs: Arc::new(Mutex::new(Gilrs::new().unwrap())),
            device_state: DeviceState::new(),
            active_gamepad: None,
            controller_state: Arc::new(Mutex::new(ControllerState::default())),
            keyboard_state: Arc::new(Mutex::new(KeyboardState::default())),
            window,
            input_method,
            ws_client: None,
            runtime,
        }
    }

    pub fn start_input_loop(&mut self) {
        let mut handler = self.clone();

        thread::spawn(move || loop {
            handler.update();
            thread::sleep(Duration::from_millis(10));
        });
    }

    pub fn connect_to_rover(&mut self, ip: &str) {
        let url = format!("ws://{}:8765", ip);
        let ws_client = self.runtime.block_on(async {
            match WebSocketClient::new(&url).await {
                Ok(client) => {
                    println!("Connected to WebSocket server at {}", url);
                    Some(client)
                }
                Err(e) => {
                    eprintln!("Failed to connect to WebSocket server: {:?}", e);
                    None
                }
            }
        });

        self.ws_client = ws_client;

        if self.ws_client.is_some() {
            self.start_input_loop();
        }
    }

    fn send_input_state(&self, state: impl Serialize, input_type: &str) {
        if let Some(ws_client) = self.ws_client.clone() {
            let input_state = InputState {
                input_type: input_type.to_string(),
                data: serde_json::to_value(state).unwrap(),
            };

            let ws_client = ws_client.clone();
            self.runtime.spawn(async move {
                if let Err(e) = ws_client.send_input(input_state).await {
                    eprintln!("Failed to send input state: {:?}", e);
                }
            });
        }
    }

    pub fn update(&mut self) {
        if !self.window.is_focused().unwrap_or(false) {
            return;
        }

        let input_method = *self.input_method.lock().unwrap();
        match input_method {
            InputMethod::Keyboard => self.update_keyboard(),
            InputMethod::Controller => self.update_controller(),
        }
    }

    fn update_keyboard(&mut self) {
        let keys: Vec<Keycode> = self.device_state.get_keys();
        let mut state = self.keyboard_state.lock().unwrap();

        state.key_w = keys.contains(&Keycode::W);
        state.key_a = keys.contains(&Keycode::A);
        state.key_s = keys.contains(&Keycode::S);
        state.key_d = keys.contains(&Keycode::D);

        let mut angle = 0;
        let speed = if state.key_w || state.key_a || state.key_s || state.key_d {
            100
        } else {
            0
        };

        if state.key_w && !state.key_a && !state.key_s && !state.key_d {
            angle = 0; // Forward
        } else if state.key_w && state.key_d && !state.key_a && !state.key_s {
            angle = 45; // Forward-right
        } else if state.key_d && !state.key_w && !state.key_a && !state.key_s {
            angle = 90; // Right
        } else if state.key_s && state.key_d && !state.key_w && !state.key_a {
            angle = 135; // Back-right
        } else if state.key_s && !state.key_w && !state.key_a && !state.key_d {
            angle = 180; // Back
        } else if state.key_s && state.key_a && !state.key_w && !state.key_d {
            angle = 225; // Back-left
        } else if state.key_a && !state.key_w && !state.key_s && !state.key_d {
            angle = 270; // Left
        } else if state.key_w && state.key_a && !state.key_s && !state.key_d {
            angle = 315; // Forward-left
        }

        if state.key_w || state.key_a || state.key_s || state.key_d {
            println!(
                "WASD state: W={} A={} S={} D={}",
                state.key_w, state.key_a, state.key_s, state.key_d
            );
        }

        if self.window.is_focused().unwrap_or(false) {
            let movement_data = serde_json::json!({
                "angle": angle,
                "speed": speed,
                "key_w": state.key_w,
                "key_a": state.key_a,
                "key_s": state.key_s,
                "key_d": state.key_d,
            });

            let input_state = InputState {
                input_type: "keyboard".to_string(),
                data: movement_data,
            };

            if let Some(ws_client) = self.ws_client.clone() {
                let ws_client = ws_client.clone();
                self.runtime.spawn(async move {
                    if let Err(e) = ws_client.send_input(input_state).await {
                        eprintln!("Failed to send input state: {:?}", e);
                    }
                });
            }
        }
    }

    fn update_controller(&mut self) {
        while let Some(Event { id, event, .. }) = self.gilrs.lock().unwrap().next_event() {
            println!("New event from {}: {:?}", id, event);
            self.active_gamepad = Some(id);
        }

        let gilrs = self.gilrs.lock().unwrap();
        if let Some(gamepad) = self.active_gamepad.map(|id| gilrs.gamepad(id)) {
            let mut state = self.controller_state.lock().unwrap();

            state.left_stick_x = gamepad.value(Axis::LeftStickX);
            state.left_stick_y = gamepad.value(Axis::LeftStickY);
            state.right_stick_x = gamepad.value(Axis::RightStickX);
            state.right_stick_y = gamepad.value(Axis::RightStickY);
            state.left_trigger = gamepad.value(Axis::LeftZ);
            state.right_trigger = gamepad.value(Axis::RightZ);

            state.button_south = gamepad.is_pressed(Button::South);
            state.button_north = gamepad.is_pressed(Button::North);
            state.button_east = gamepad.is_pressed(Button::East);
            state.button_west = gamepad.is_pressed(Button::West);
            state.left_bumper = gamepad.is_pressed(Button::LeftTrigger);
            state.right_bumper = gamepad.is_pressed(Button::RightTrigger);

            if state.left_stick_x.abs() > 0.1 || state.left_stick_y.abs() > 0.1 {
                println!(
                    "Left stick: X={:.2}, Y={:.2}",
                    state.left_stick_x, state.left_stick_y
                );
            }

            if self.window.is_focused().unwrap_or(false) {
                self.send_input_state(&*state, "controller");
            }
        }
    }

    pub fn get_controller_state(&self) -> Arc<Mutex<ControllerState>> {
        self.controller_state.clone()
    }

    pub fn get_keyboard_state(&self) -> Arc<Mutex<KeyboardState>> {
        self.keyboard_state.clone()
    }
}
