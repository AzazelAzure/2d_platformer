use crate::states::*;
use avian2d::prelude::*;
use bevy::prelude::*;

use crate::GameLayer;
use crate::SCREEN_WIDTH;
use crate::TILE;

//TODO Unfuck this.  To many consts for this.  Some of this should be in main.
const PLATFORM_THICKNESS: f32 = TILE;
const PLATFORM_COLOR: Color = Color::srgb(1.0, 1.0, 1.0);

#[derive(Component)]
pub struct StaticPlatforms;

impl StaticPlatforms{
    pub fn new(pos: Vec2) -> impl Bundle{(
        StaticPlatforms,
        Sprite::from_color(PLATFORM_COLOR, Vec2::splat(TILE)),
        Transform::from_translation(pos.extend(0.0)),
        CollisionLayers::new(
            GameLayer::Platform,
            [GameLayer::Player, GameLayer::Enemy],
        ),
        Collider::rectangle(TILE, TILE),
        CollidingEntities::default(),
        RigidBody::Static,
        )}
}

