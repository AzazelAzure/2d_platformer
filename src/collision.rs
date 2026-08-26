use super::{App, Commands, GameLayer};
use crate::states::*;
use bevy::prelude::*;



fn floor_collision(
    collision: Query<(Entity, &mut CollidingEntities), With<Floor>>,
    mut query: Query<&mut LinearVelocity, Without<Floor>>,
    layer_query: Query<&CollisionLayers>,
    mut player_status: ResMut<PlayerStatus>,
) {
    for (_entity, colliding_entities) in &collision {
        if colliding_entities.is_empty() {
            player_status.onground = false;
            return;
        }
        for e in colliding_entities.iter() {
            if let Ok(layers) = layer_query.get(*e)
                && layers.memberships.has_all(GameLayer::Player)
            {
                player_status.onground = true;
                player_status.jumped = false;
                player_status.falling = false;
                player_status.jump_held = 5.0;
            }
            if query.contains(*e) {
                for mut linear_velocity in &mut query {
                    if linear_velocity.y < 0.0 {
                        linear_velocity.y = 0.0;
                    }
                }
            }
        }
    }
}
