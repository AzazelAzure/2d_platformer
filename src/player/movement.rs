use bevy::prelude::*;
use leafwing_input_manager::prelude::*;
use avian2d::prelude::*;
use crate::states::PlayerStatus as status;
use crate::player::Player;

// Player Speeds
const WALK_SPEED: f32 = 400.0;
const RUN_SPEED: f32 = 600.0;
const GRAVITY: f32 = -5000.0;

const JUMP_BASE: f32 = 100.0;
const JUMP_MOD: f32 = 125.0;
const JUMP_HEIGHT: f32 = 900.0;

#[derive(Actionlike, Debug, Clone, Copy, PartialEq, Eq, Hash, Reflect)]
pub enum Action{
    #[actionlike(Axis)]
    Move,
    Run,
    Jump,
    Dash,
}

pub fn player_input() -> InputMap<Action> {
    InputMap::new([
        (Action::Run, KeyCode::ShiftLeft),
        (Action::Run, KeyCode::ShiftRight),
        (Action::Jump, KeyCode::ArrowUp),
    ])
        .with_axis(Action::Move, VirtualAxis::horizontal_arrow_keys())
    // TODO: once I have config files, change this to globals extracted from configs that are
    // reloaded regularly so that it's not hard coded values
}

pub fn player_movement(
    mut query: Query<(&mut LinearVelocity, &ActionState<Action>), With<Player>>,
    time: Res<Time>,
    mut status: ResMut<status>,

) {
    let delta_secs = time.delta_secs();
    for (mut linear_velocity, action_state) in &mut query {
        if action_state.pressed(&Action::Jump){
            linear_velocity.y += JUMP_BASE * (JUMP_MOD * delta_secs);
        }
    }
}



// TODO finish this out. 
// Need to figure out how to flesh this out.
// Likely similar match case or nested if lets
