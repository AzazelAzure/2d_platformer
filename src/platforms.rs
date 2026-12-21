use crate::states::*;
use avian2d::prelude::*;
use bevy::prelude::*;
use crate::walls::{LEFT_WALL, RIGHT_WALL};

use super::GameLayer;
use super::SCREEN_WIDTH;

//TODO Unfuck this.  To many consts for this.  Some of this should be in main.
const PLATFORM_THICKNESS: f32 = 20.0;
const PLATFORM_COLOR: Color = Color::srgb(1.0, 1.0, 1.0);

const SMALL_PLATFORM: f32 = 100.0;
const LARGE_PLATFORM: f32 = 200.0;
const SMALL_EDGE_OFFSET: f32 = (SCREEN_WIDTH / 2.0) * 0.75;
const SMALL_MID_OFFSET: f32 = (SCREEN_WIDTH / 2.0) * 0.25;

const BOTTOM_PLAT_HEIGHT: f32 = -200.0;
const TOP_PLAT_HEIGHT: f32 = 200.0;
const CENTER_PLAT_HEIGHT: f32 = 0.0;

const LARGE_LEFT_PLAT: f32 = LEFT_WALL + (LARGE_PLATFORM/2.0);
const LARGE_RIGHT_PLAT: f32 = RIGHT_WALL - (LARGE_PLATFORM/2.0);
const LARGE_CENTER_PLAT: f32 = 0.0;
const SMALL_LEFT_PLAT: f32 = -SMALL_EDGE_OFFSET;
const SMALL_RIGHT_PLAT: f32 = SMALL_EDGE_OFFSET;
const MID_LEFT_PLAT: f32 = -SMALL_MID_OFFSET;
const MID_RIGHT_PLAT: f32 = SMALL_MID_OFFSET;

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
        info!("
            const sizes: 
            Large left: {LARGE_LEFT_PLAT},
            Large right: {LARGE_RIGHT_PLAT},
            Large center: {LARGE_CENTER_PLAT},
            Small left: {SMALL_LEFT_PLAT},
            Small right: {SMALL_RIGHT_PLAT},
            Mid left: {MID_LEFT_PLAT},
            Mid right: {MID_RIGHT_PLAT}
            ");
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


