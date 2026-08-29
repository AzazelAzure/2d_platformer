use super::{App, GameLayer};
use avian2d::prelude::*;
use bevy::prelude::*;

mod player_collision;


pub fn collision_plugin(app: &mut App){
    app.add_systems(
        FixedPostUpdate, 
        player_collision::player_collision.after(PhysicsSystems::StepSimulation)
    );
}

