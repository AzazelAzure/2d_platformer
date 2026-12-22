use bevy::prelude::*;

#[derive(Resource, Default)]
pub struct PlayerStatus {
    pub jumped: bool,
    pub falling: bool,
    pub moving: bool,
    pub onground: bool,
    pub jump_held: f32,
    pub running: bool,
}
