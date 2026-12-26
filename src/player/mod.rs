use super::App;
use super::GameLayer;
use crate::states::PlayerStatus as status;
use avian2d::prelude::*;
use bevy::prelude::*;
use leafwing_input_manager::prelude::*;
use crate::TILE;

mod movement;
mod collision;

#[derive(Component)]
#[require(Sprite, Transform)]
pub struct Player;

impl Player {
    pub fn new() -> (
        Player,
        Sprite,
        RigidBody,
        Collider,
        CollisionEventsEnabled,
        CollidingEntities,
        CollisionLayers,
        Transform,
        InputMap<movement::Action>,
        CustomPositionIntegration,
    ) {
        (
            Player,
            Sprite::from_color(COLOR, PLAYER_SIZE),
            RigidBody::Kinematic,
            Collider::rectangle(PLAYER_WIDTH, PLAYER_HEIGHT),
            CollisionEventsEnabled,
            CollidingEntities::default(),
            CollisionLayers::new(
                GameLayer::Player,
                [GameLayer::Platform, GameLayer::Ground, GameLayer::Enemy],
            ),
            Transform {
                translation: Vec3::new(PLAYER_WIDTH, PLAYER_HEIGHT, 0.0),
                ..default()
            },
            movement::player_input(),
            CustomPositionIntegration,
        )
    }
}

fn spawn_player(mut commands: Commands){
    commands.spawn(Player::new());
}

pub fn player_plugin(app: &mut App) {
    app.add_systems(Startup, spawn_player);
    app.add_systems(
        FixedUpdate, 
        (
            movement::player_movement, 
            player_physics, 
            collision::run_move_and_slide
        )
        .chain());
    app.add_plugins(InputManagerPlugin::<movement::Action>::default());
}

// Player Constants
const COLOR: Color = Color::srgb(0.0, 1.0, 0.0);
const PLAYER_HEIGHT: f32 = TILE;
const PLAYER_WIDTH: f32 = TILE;
const PLAYER_SIZE: Vec2 = Vec2::new(PLAYER_WIDTH, PLAYER_HEIGHT);
const TERMINAL_VELOCITY: f32 = -500.0;

// Player Speeds
pub const WALK_SPEED: f32 = 400.0;
pub const RUN_SPEED: f32 = 600.0;
pub const GRAVITY: f32 = -5000.0;

pub const JUMP_BASE: f32 = 100.0;
pub const JUMP_MOD: f32 = 125.0;
pub const JUMP_HEIGHT: f32 = 900.0;


// TODO Tweak physics to feel better
pub fn player_physics(
    mut query: Query<&mut LinearVelocity, With<Player>>,
    time: Res<Time>,
    mut status: ResMut<status>,
) {
    let delta_secs = time.delta_secs();
    for mut linear_velocity in &mut query {
        // Caps player jump height
        if linear_velocity.y >= JUMP_HEIGHT {
            status.falling = true;
            status.jumped = true;
        }
        // Sets gravity and caps at terminal velocity
        if linear_velocity.y > TERMINAL_VELOCITY {
            linear_velocity.y += GRAVITY * delta_secs;
        }
        // Player left/right deceleration
        if !status.moving {
            let direction = linear_velocity.x.signum();
            let mut speed = linear_velocity.x.abs();
            let mut friction: f32 = 200.0 * delta_secs.powf(0.6); // Create a global for this
            if !status.onground{
                friction = 100.0 * delta_secs; // And this
            }
            speed -= friction;
            speed = f32::max(speed, 0.0);
            linear_velocity.x = speed * direction;
        }
        if linear_velocity.x == 0.0 {
            status.moving = false;
        }
    }
}
