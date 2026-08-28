use crate::states::*;
use avian2d::prelude::*;
use bevy::prelude::*;

use super::GameLayer;

use super::LEFT_WALL;
use super::RIGHT_WALL;

const PLATFORM_THICKNESS: f32 = 30.0;
const PLATFORM_COLOR: Color = Color::srgb(1.0, 1.0, 1.0);

const SMALL_PLATFORM: f32 = 250.0;
const LARGE_PLATFORM: f32 = 500.0;

const BOTTOM_PLAT_HEIGHT: f32 = -400.0;
const TOP_PLAT_HEIGHT: f32 = 400.0;
const CENTER_PLAT_HEIGHT: f32 = 0.0;

const LARGE_LEFT_PLAT: f32 = -(LEFT_WALL + LARGE_PLATFORM);
const LARGE_RIGHT_PLAT: f32 = RIGHT_WALL- LARGE_PLATFORM;
const LARGE_CENTER_PLAT: f32 = 0.0;
const SMALL_LEFT_PLAT: f32 = LARGE_LEFT_PLAT - SMALL_PLATFORM;
const SMALL_RIGHT_PLAT: f32 = -(LARGE_RIGHT_PLAT + SMALL_PLATFORM);
const MID_LEFT_PLAT: f32 = (SMALL_LEFT_PLAT - SMALL_RIGHT_PLAT) / 4.0;
const MID_RIGHT_PLAT: f32 = (SMALL_LEFT_PLAT - SMALL_RIGHT_PLAT) * 0.75;

#[derive(Component)]
pub struct StaticPlatforms;

impl StaticPlatforms {
    pub fn new(section: PlatformSection) -> Vec<impl Bundle> {
        let sec = section.position();
        sec.into_iter()
            .map(|s| {
                (
                    StaticPlatforms,
                    Sprite::from_color(PLATFORM_COLOR, s.size),
                    Transform::from_translation(s.pos.extend(0.0)),
                    CollisionLayers::new(
                        GameLayer::Platform,
                        [GameLayer::Player, GameLayer::Enemy],
                    ),
                    Collider::rectangle(s.size.x, s.size.y),
                    CollidingEntities::default(),
                    RigidBody::Static,
                )
            })
            .collect()
    }
}
#[derive(Component)]
struct StaticPlatformSpawndata {
    pos: Vec2,
    size: Vec2,
}

pub enum PlatformSection {
    Top,
    Center,
    Bottom,
}

impl PlatformSection {
    fn position(&self) -> Vec<StaticPlatformSpawndata> {
        let size = self.size();
        match self {
            PlatformSection::Top => [ThreePlats::Left, ThreePlats::Middle, ThreePlats::Right]
                .into_iter()
                .map(|section| StaticPlatformSpawndata {
                    pos: section.position(TOP_PLAT_HEIGHT),
                    size,
                })
                .collect(),
            PlatformSection::Center => [
                FourPlats::SmallLeft,
                FourPlats::CenterLeft,
                FourPlats::CenterRight,
                FourPlats::SmallRight,
            ]
            .into_iter()
            .map(|section| StaticPlatformSpawndata {
                pos: section.position(),
                size,
            })
            .collect(),
            PlatformSection::Bottom => [ThreePlats::Left, ThreePlats::Middle, ThreePlats::Right]
                .into_iter()
                .map(|section| StaticPlatformSpawndata {
                    pos: section.position(BOTTOM_PLAT_HEIGHT),
                    size,
                })
                .collect(),
        }
    }
    fn size(&self) -> Vec2 {
        match self {
            PlatformSection::Top | PlatformSection::Bottom => {
                Vec2::new(LARGE_PLATFORM, PLATFORM_THICKNESS)
            }
            PlatformSection::Center => Vec2::new(SMALL_PLATFORM, PLATFORM_THICKNESS),
        }
    }
}

enum ThreePlats {
    Left,
    Middle,
    Right,
}

impl ThreePlats {
    fn position(&self, loc: f32) -> Vec2 {
        match self {
            ThreePlats::Left => Vec2::new(LARGE_LEFT_PLAT, loc),
            ThreePlats::Middle => Vec2::new(LARGE_CENTER_PLAT, loc),
            ThreePlats::Right => Vec2::new(LARGE_RIGHT_PLAT, loc),
        }
    }
}

enum FourPlats {
    SmallLeft,
    CenterLeft,
    CenterRight,
    SmallRight,
}

impl FourPlats {
    fn position(&self) -> Vec2 {
        match self {
            FourPlats::SmallLeft => Vec2::new(SMALL_LEFT_PLAT, CENTER_PLAT_HEIGHT),
            FourPlats::SmallRight => Vec2::new(SMALL_RIGHT_PLAT, CENTER_PLAT_HEIGHT),
            FourPlats::CenterLeft => Vec2::new(MID_LEFT_PLAT, CENTER_PLAT_HEIGHT),
            FourPlats::CenterRight => Vec2::new(MID_RIGHT_PLAT, CENTER_PLAT_HEIGHT),
        }
    }
}

pub fn platform_collision(
    collision: Query<(Entity, &mut CollidingEntities), With<StaticPlatforms>>,
    mut query: Query<&mut LinearVelocity, Without<StaticPlatforms>>,
    layer_query: Query<&CollisionLayers>,
    mut player_status: ResMut<PlayerStatus>,
) {
    for (_entity, colliding_entities) in &collision {
        for e in colliding_entities.iter() {
            info!("Colliding {e}");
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
