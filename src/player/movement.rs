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
        info!(
            "y={} falling={} jumped={} onground={}",
            linear_velocity.y, status.falling, status.jumped, status.onground
            );
        if action_state.pressed(&Action::Jump) && !status.jumped && !status.falling{
            // TODO: Add logic to allow small height max if jumping
            linear_velocity.y += JUMP_BASE * (JUMP_MOD * delta_secs);
            status.onground = false;
            linear_velocity.y = linear_velocity.y.clamp(0.0, (JUMP_HEIGHT + 100.0));
        }
        if action_state.just_released(&Action::Jump){
            status.jumped = true;
            status.falling = true;
        }
        if action_state.pressed(&Action::Run){
            status.running = true;
        }
        if action_state.just_released(&Action::Run){
            status.running = false;
        }
        if action_state.clamped_value(&Action::Move) != 0.0{
            status.moving = true;
            // Check direction and if running
            let direction = action_state.clamped_value(&Action::Move);
            let speed = if status.running {RUN_SPEED} else {WALK_SPEED};
            // Adjust accel based on if we're turning around or not.
            let mut accel: f32 = 0.6;
            if (linear_velocity.x > 0.0 && direction < 0.0) || (linear_velocity.x < 0.0 && direction > 0.0){
                accel = 0.4;
            }
            linear_velocity.x += (100.0 * direction) * delta_secs.powf(accel);
            // Clamps speed within speed limits 
            linear_velocity.x = linear_velocity.x.clamp(-speed, speed);
        }
        if action_state.clamped_value(&Action::Move) == 0.0{
            status.moving = false;
        }
    }
}



// TODO finish this out. 
// Need to figure out how to flesh this out.
// Likely similar match case or nested if lets
