use super::GameLayer;
use crate::states::*;
use avian2d::prelude::*;
use bevy::prelude::*;

use crate::player::Player;
/*
 * Reinstate this once enemies exist to handle that.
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
*/
pub fn run_move_and_slide(
    mut query: Query<
        (
            Entity,
            &mut Transform,
            &mut LinearVelocity,
            &Collider,
        ),
        With<Player>,
    >,
    mut player_status: ResMut<PlayerStatus>,
    move_and_slide: MoveAndSlide,
    time: Res<Time>,
){
    player_status.onground = false;
    for (
        entity, 
        mut transform, 
        mut linear_velocity, 
        collider
        ) in &mut query{
            let MoveAndSlideOutput {
                position,
                projected_velocity,
            } = move_and_slide.move_and_slide(
                    collider,
                    transform.translation.xy(),
                    0.0,
                    linear_velocity.0,
                    time.delta(),
                    &MoveAndSlideConfig::default(),
                    &SpatialQueryFilter::from_mask([
                        GameLayer::Ground,
                        GameLayer::Platform
                    ]).with_excluded_entities([entity]),
                    |hit| {
                        if hit.normal.y > 0.7{
                            player_status.onground = true;
                            player_status.falling = false;
                            player_status.jumped = false;
                        }
                        if hit.normal.y < -0.7{
                            player_status.falling = true;
                            player_status.jumped = true;
                        }
                        MoveAndSlideHitResponse::Accept
                    },
                );
            transform.translation = position.extend(0.0);
            linear_velocity.0 = projected_velocity;
    }
}
// TODO: Build rest of collision handlers once more things exist. 
