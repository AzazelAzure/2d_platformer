use bevy::prelude::*;
use leafwing_input_manager::prelude::*;
use avian2d::prelude::*;
use crate::states::PlayerStatus as status;


#[derive(Actionlike, Debug, Clone, Copy, PartialEq, Eq, Hash, Reflect)]
enum Action{
    #[actionlike(DualAxis)]
    Move,
    Run,
    Jump,
    Dash,
}

fn player_input() -> InputMap<Action> {
    let input_map = InputMap::new([
        (Action::Run, KeyCode::ShiftLeft),
        (Action::Run, KeyCode::ShiftRight),
        (Action::Jump, KeyCode::ArrowUp),
        (Action::Move, KeyCode::ArrowLeft),
        (Action::Move, KeyCode::ArrowRight),
    ]);
    input_map
}

pub fn player_movement(
    mut query: Query<&mut LinearVelocity, With<Player>>,
    time: Res<Time>,
    mut status: ResMut<status>,

) {
    }


// TODO finish this out. 
// Need to figure out how to flesh this out.
// Likely similar match case or nested if lets
