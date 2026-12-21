use bevy::{camera::ScalingMode, prelude::*};

use avian2d::prelude::*;

use crate::states::PlayerStatus;

mod collision;
mod platforms;
mod player;
mod states;
mod walls;


// Screen Constants
const SCREEN_WIDTH: f32 = 800.0;
const SCREEN_HEIGHT: f32 = 600.0;

#[derive(PhysicsLayer, Default)]
enum GameLayer {
    #[default]
    Default, // Layer 0 - the default layer that objects are assigned to
    Player,   // Layer 1
    Enemy,    // Layer 2
    Ground,   // Layer 3
    Platform, // Layer 4
}

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            PhysicsPlugins::default(),
            player::player_plugin,
            collision::collision_plugin
        ))
        .init_resource::<PlayerStatus>()
        .add_systems(Startup, setup)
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
    for platform in platforms::StaticPlatforms::new(platforms::PlatformSection::Top) {
        commands.spawn(platform);
    }
    for platform in platforms::StaticPlatforms::new(platforms::PlatformSection::Center) {
        commands.spawn(platform);
    }
    for platform in platforms::StaticPlatforms::new(platforms::PlatformSection::Bottom) {
        commands.spawn(platform);
    }

    // Walls
    commands.spawn(walls::Wall::new(walls::WallLocation::Left));
    commands.spawn(walls::Wall::new(walls::WallLocation::Bottom));
    commands.spawn(walls::Wall::new(walls::WallLocation::Top));
    commands.spawn(walls::Wall::new(walls::WallLocation::Right));

    // Player
    commands.spawn(player::Player::new());
}
