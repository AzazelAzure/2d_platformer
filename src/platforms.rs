use bevy::prelude::*;
use avian2d::prelude::*;
use crate::states::*;

use super::GameLayer;

use super::SCREEN_HEIGHT;
use super::SCREEN_WIDTH;

const PLATFORM_THICKNESS: f32 = 10.0;
const PLATFORM_COLOR: Color = Color::srgb(1.0, 1.0, 1.0);

const SMALL_PLATFORM: f32 = 500.0;
const LARGE_PLATFORM: f32 = 250.0;

const BOTTOM_PLAT_HEIGHT: f32 = -(SCREEN_HEIGHT + 500.0);
const TOP_PLAT_HEIGHT: f32 = SCREEN_HEIGHT - 500.0;
const CENTER_PLAT_HEIGHT: f32 = SCREEN_HEIGHT/2.0;

#[derive(Component)]
#[require(Sprite, Transform)]
struct Platform;

impl Platform {
    fn new() -> (Platform, Sprite, Transform, CollisionLayers) {
        (
            Platform,
            Sprite::from_color(PLATFORM_COLOR, Vec2::new(500.0, PLATFORM_THICKNESS)),
            Transform {
                translation: Vec3::new(50.0, 10.0, 0.0),
                ..default()
            },
            CollisionLayers::new(GameLayer::Ground, [GameLayer::Player, GameLayer::Enemy]),
        )
    }
}

enum PlatformSection{
    Top(ThreePlats),
    Center(FourPlats),
    Bottom(ThreePlats),
}

enum ThreePlats{
    Left,
    Middle,
    Right,
}

enum FourPlats{
    Left,
    CenterLeft,
    CenterRight,
    Right,
}


fn platform_collision(
    collision: Query<(Entity, &mut CollidingEntities), With<Platform>>,
    mut query: Query<&mut LinearVelocity, Without<Platform>>,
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
