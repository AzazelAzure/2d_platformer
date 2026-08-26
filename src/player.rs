use crate::resources::PlayerStatus as status;
use avian2d::prelude::*;
use bevy::prelude::*;
use super::GameLayer;
use super::App;
use super::Commands;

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
                [GameLayer::Floor, GameLayer::Ground, GameLayer::Enemy],
                ),
            Transform {
                translation: Vec3::new(PLAYER_WIDTH, PLAYER_HEIGHT, 0.0),
                ..default()
            },
        )
    }
}

pub fn player_plugin(app: &mut App){
    app.add_systems(FixedUpdate, (player_movement, player_physics).chain());
}


// Player Constants
const COLOR: Color = Color::srgb(0.0, 1.0, 0.0);
const PLAYER_HEIGHT: f32 = 16.0;
const PLAYER_WIDTH: f32 = 16.0;
const PLAYER_SIZE: Vec2 = Vec2::new(PLAYER_WIDTH, PLAYER_HEIGHT);
const TERMINAL_VELOCITY: f32 = -1500.0;

// Player Speeds
const WALK_SPEED: f32 = 400.0;
const RUN_SPEED: f32 = 600.0;
const GRAVITY: f32 = -5000.0;

const JUMP_BASE: f32 = 75.0;
const JUMP_MOD: f32 = 125.0;
const JUMP_HEIGHT: f32 = 900.0;

pub fn player_movement(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut LinearVelocity, With<Player>>,
    time: Res<Time>,
    mut status: ResMut<status>,
) {
    let delta_secs = time.delta_secs();
    for mut linear_velocity in &mut query {
        // Move Left
        if keyboard_input.pressed(KeyCode::ArrowLeft) {
            if linear_velocity.x > -RUN_SPEED {
                if linear_velocity.x > 0.0 {
                    linear_velocity.x -= 100.0 * delta_secs.powf(0.4)
                } else {
                    linear_velocity.x -= 100.0 * delta_secs.powf(0.6)
                }
            } else {
                linear_velocity.x = -RUN_SPEED
            }
            status.moving = true;
        }

        // Move right
        if keyboard_input.pressed(KeyCode::ArrowRight) {
            if linear_velocity.x < RUN_SPEED {
                if linear_velocity.x < 0.0 {
                    linear_velocity.x += 100.0 * delta_secs.powf(0.4)
                } else {
                    linear_velocity.x += 100.0 * delta_secs.powf(0.6)
                }
            } else {
                linear_velocity.x = RUN_SPEED
            }
            status.moving = true;
        }

        if keyboard_input.just_released(KeyCode::ArrowLeft)
            || keyboard_input.just_released(KeyCode::ArrowRight)
        {
            status.moving = false;
        }

        // Jump
        if keyboard_input.pressed(KeyCode::ArrowUp)
            && !status.jumped && !status.falling {
                linear_velocity.y += JUMP_BASE * (JUMP_MOD * delta_secs);
                let y = linear_velocity.y;
                info!("current y velocity: {y}");
                status.onground = false;
            }
        if keyboard_input.just_released(KeyCode::ArrowUp) {
            status.jumped = true;
            status.falling = true;
        }
    }
}

pub fn player_physics(
    mut query: Query<&mut LinearVelocity, With<Player>>,
    time: Res<Time>,
    mut status: ResMut<status>,
) {
    let delta_secs = time.delta_secs();
    for mut linear_velocity in &mut query {
        // Player specific velocity handlers
        if linear_velocity.y >= JUMP_HEIGHT {
            status.falling = true;
        }
        if linear_velocity.y > TERMINAL_VELOCITY && !status.onground {
            if linear_velocity.y >= 0.0 {
                linear_velocity.y += GRAVITY * delta_secs
            } else {
                linear_velocity.y += GRAVITY * delta_secs
            }
        }
        if !status.moving {
            if linear_velocity.x > 0.0 {
                linear_velocity.x -= 400.0 * delta_secs.powf(0.2)
            };
            if linear_velocity.x < 0.0 {
                linear_velocity.x += 400.0 * delta_secs.powf(0.2)
            };
        }
        if linear_velocity.x == 0.0 {
            status.moving = false;
        }
    }
}
