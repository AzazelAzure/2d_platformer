use bevy::prelude::*;
use avian2d::prelude::*;
use super::SCREEN_HEIGHT;
use super::SCREEN_WIDTH;
use super::GameLayer;


pub const LEFT_WALL: f32 = -(SCREEN_WIDTH / 2.0);
pub const RIGHT_WALL: f32 = SCREEN_WIDTH / 2.0;
const TOP_WALL: f32 = SCREEN_HEIGHT / 2.0;
const BOTTOM_WALL: f32 = -(SCREEN_HEIGHT / 2.0);
const WALL_THICKNESS: f32 = 10.0;
const WALL_COLOR: Color = Color::srgb(1.0, 0.0, 0.0);

#[derive(Component)]
#[require(Sprite, Transform)]
pub struct Wall;

pub enum WallLocation {
    Left,
    Right,
    Top,
    Bottom,
}

impl WallLocation {
    fn position(&self) -> Vec2 {
        match self {
            WallLocation::Left => Vec2::new(LEFT_WALL, 0.0),
            WallLocation::Top => Vec2::new(0.0, TOP_WALL),
            WallLocation::Right => Vec2::new(RIGHT_WALL, 0.0),
            WallLocation::Bottom => Vec2::new(0.0, BOTTOM_WALL),
        }
    }
    fn size(&self) -> Vec2 {
        let arena_height = TOP_WALL - BOTTOM_WALL;
        let arena_width = RIGHT_WALL - LEFT_WALL;
        match self {
            WallLocation::Left | WallLocation::Right => {
                Vec2::new(WALL_THICKNESS, arena_height + WALL_THICKNESS)
            }
            WallLocation::Top | WallLocation::Bottom => {
                Vec2::new(arena_width + WALL_THICKNESS, WALL_THICKNESS)
            }
        }
    }
}

impl Wall {
    pub fn new(location: WallLocation) -> (
        Wall, 
        Sprite, 
        Transform,
        RigidBody,
        Collider,
        CollisionEventsEnabled,
        CollidingEntities,
        CollisionLayers,
        ) {
        let size = location.size();
        let pos = location.position();
        (
            Wall,
            Sprite::from_color(WALL_COLOR, size),
            Transform {
                translation: Vec3::new(pos.x, pos.y, 0.0),
                ..default()
            },
            RigidBody::Static,
            Collider::rectangle(size.x, size.y),
            CollisionEventsEnabled,
            CollidingEntities::default(),
            CollisionLayers::new(
                GameLayer::Ground,
                [GameLayer::Player, GameLayer::Enemy],
                ),
        )
    }
}
