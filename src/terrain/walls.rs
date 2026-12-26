use bevy::prelude::*;
use avian2d::prelude::*;
use crate::GameLayer;
use crate::TILE;

const WALL_THICKNESS: f32 = TILE / 2.0;
const WALL_COLOR: Color = Color::srgb(1.0, 0.0, 0.0);

#[derive(Component)]
#[require(Sprite, Transform)]
pub struct Wall;

impl Wall {
    pub fn new(pos: Vec2) -> (
        Wall, 
        Sprite, 
        Transform,
        RigidBody,
        Collider,
        CollisionEventsEnabled,
        CollidingEntities,
        CollisionLayers,
        ) {
        (
            Wall,
            Sprite::from_color(WALL_COLOR, Vec2::splat(TILE)),
            Transform::from_translation(pos.extend(0.0)), 
            RigidBody::Static,
            Collider::rectangle(TILE, TILE),
            CollisionEventsEnabled,
            CollidingEntities::default(),
            CollisionLayers::new(
                GameLayer::Ground,
                [GameLayer::Player, GameLayer::Enemy],
                ),
        )
    }
}
