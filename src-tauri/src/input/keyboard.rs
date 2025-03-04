use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct KeyboardState {
    pub key_w: bool,
    pub key_a: bool,
    pub key_s: bool,
    pub key_d: bool,
}

impl Default for KeyboardState {
    fn default() -> Self {
        KeyboardState {
            key_w: false,
            key_a: false,
            key_s: false,
            key_d: false,
        }
    }
}