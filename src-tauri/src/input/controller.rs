use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq)]
pub struct ControllerState {
    pub left_stick_x: f32,
    pub left_stick_y: f32,
    pub right_stick_x: f32,
    pub right_stick_y: f32,
    pub left_trigger: f32,
    pub right_trigger: f32,

    pub button_south: bool,
    pub button_north: bool,
    pub button_east: bool,
    pub button_west: bool,
    pub left_bumper: bool,
    pub right_bumper: bool,
}

impl Default for ControllerState {
    fn default() -> Self {
        ControllerState {
            left_stick_x: 0.0,
            left_stick_y: 0.0,
            right_stick_x: 0.0,
            right_stick_y: 0.0,
            left_trigger: 0.0,
            right_trigger: 0.0,

            button_south: false,
            button_north: false,
            button_east: false,
            button_west: false,
            left_bumper: false,
            right_bumper: false,
        }
    }
}