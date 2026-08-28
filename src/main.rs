use bevy::{camera::ScalingMode, prelude::*};

use avian2d::prelude::*;

use crate::states::PlayerStatus;

//mod collision;
mod platforms;
mod player;
mod states;

// Screen Constants
const SCREEN_WIDTH: f32 = 1600.0;
const SCREEN_HEIGHT: f32 = 1200.0;

// Wall Constants
const LEFT_WALL: f32 = -(SCREEN_WIDTH / 2.0);
const RIGHT_WALL: f32 = SCREEN_WIDTH / 2.0;
const TOP_WALL: f32 = SCREEN_HEIGHT / 2.0;
const BOTTOM_WALL: f32 = -(SCREEN_HEIGHT / 2.0);
const WALL_THICKNESS: f32 = 10.0;
const WALL_COLOR: Color = Color::srgb(1.0, 0.0, 0.0);

#[derive(PhysicsLayer, Default)]
enum GameLayer {
    #[default]
    Default, // Layer 0 - the default layer that objects are assigned to
    Player,   // Layer 1
    Enemy,    // Layer 2
    Ground,   // Layer 3
    Platform, // Layer 4
}

#[derive(Component)]
#[require(Sprite, Transform)]
struct Wall;

enum WallLocation {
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
    fn new(location: WallLocation) -> (Wall, Sprite, Transform) {
        (
            Wall,
            Sprite::from_color(WALL_COLOR, Vec2::ONE),
            Transform {
                translation: location.position().extend(0.0),
                scale: location.size().extend(1.0),
                ..default()
            },
        )
    }
}

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            PhysicsPlugins::default(),
            player::player_plugin,
        ))
        .init_resource::<PlayerStatus>()
        .add_systems(Startup, setup)
        .add_systems(
            FixedPostUpdate, 
            platforms::platform_collision.after(PhysicsSystems::StepSimulation))
        .run();
}

fn setup(
    mut commands: Commands,
    _meshes: ResMut<Assets<Mesh>>,
    _materials: ResMut<Assets<ColorMaterial>>,
    _asset_server: Res<AssetServer>,
) {
    // Camera
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: SCREEN_WIDTH,
                min_height: SCREEN_HEIGHT,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));

    // Floor
    for platform in platforms::StaticPlatforms::new(platforms::PlatformSection::Top){
        commands.spawn(platform);
    }
    for platform in platforms::StaticPlatforms::new(platforms::PlatformSection::Center){
        commands.spawn(platform);
    }
    for platform in platforms::StaticPlatforms::new(platforms::PlatformSection::Bottom){
        commands.spawn(platform);
    }

    // Walls
    commands.spawn(Wall::new(WallLocation::Left));
    commands.spawn(Wall::new(WallLocation::Bottom));
    commands.spawn(Wall::new(WallLocation::Top));
    commands.spawn(Wall::new(WallLocation::Right));

    // Player
    commands.spawn(player::Player::new());
}

