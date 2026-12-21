use super::GameLayer;
use crate::states::*;
use avian2d::prelude::*;
use bevy::prelude::*;

use crate::player::Player;

pub fn player_collision(
    collision: Query<(Entity, &mut CollidingEntities), With<Player>>,
    layers: Query<&CollisionLayers>,
    mut velocity: Query<&mut LinearVelocity, With<Player>>,
    mut player_status: ResMut<PlayerStatus>
) {
    for (_entity, colliding_entities) in &collision {
        for e in colliding_entities.iter() {
            if let Ok(layer) = layers.get(*e)
                && layer.memberships.has_all(GameLayer::Ground){
                collided_ground(&mut velocity, &mut player_status);
            } else{player_status.onground = false;}
            if let Ok(layer) = layers.get(*e)
                && layer.memberships.has_all(GameLayer::Platform){
                // Placeholder for testing until built.
                collided_ground(&mut velocity, &mut player_status);
            }else {player_status.onground = false;}
        }
    }
}


fn collided_ground(
    velocity: &mut Query<&mut LinearVelocity, With<Player>>,
    player_status: &mut ResMut<PlayerStatus>,
    ){
    for mut v in velocity.iter_mut(){
        v.y = 0.0;
    }
    player_status.jumped = false;
    player_status.falling = false;
    player_status.onground = true;
}

// TODO: Build rest of collision handlers once more things exist. 
