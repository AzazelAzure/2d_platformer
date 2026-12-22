// TODO: Utilize new leafwing-input-manager

use super::App;
use super::GameLayer;
use crate::states::PlayerStatus as status;
use avian2d::prelude::*;
use bevy::prelude::*;
use leafwing_input_manager::prelude::*;

mod movement;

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
        )
    }
}

pub fn player_plugin(app: &mut App) {
    app.add_systems(FixedUpdate, (movement::player_movement, player_physics).chain());
    app.add_plugins(InputManagerPlugin::<movement::Action>::default());
}

// Player Constants
const COLOR: Color = Color::srgb(0.0, 1.0, 0.0);
const PLAYER_HEIGHT: f32 = 24.0;
const PLAYER_WIDTH: f32 = 24.0;
const PLAYER_SIZE: Vec2 = Vec2::new(PLAYER_WIDTH, PLAYER_HEIGHT);
const TERMINAL_VELOCITY: f32 = -500.0;

// Player Speeds
const WALK_SPEED: f32 = 400.0;
const RUN_SPEED: f32 = 600.0;
const GRAVITY: f32 = -5000.0;

const JUMP_BASE: f32 = 100.0;
const JUMP_MOD: f32 = 125.0;
const JUMP_HEIGHT: f32 = 900.0;


// TODO Tweak physics to feel better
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
            info!("Left/Right released triggered");
            status.moving = false;
        }

        // Jump
        if keyboard_input.pressed(KeyCode::ArrowUp) && !status.jumped && !status.falling {
            linear_velocity.y += JUMP_BASE * (JUMP_MOD * delta_secs);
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
        // Caps player jump height
        if linear_velocity.y >= JUMP_HEIGHT {
            status.falling = true;
            status.jumped = true;
        }
        // Sets gravity and caps at terminal velocity
        if linear_velocity.y > TERMINAL_VELOCITY && !status.onground {
            linear_velocity.y += GRAVITY * delta_secs;
        }
        // Player left/right deceleration
        if !status.moving {
            if linear_velocity.x > 0.0 {
                linear_velocity.x -= (linear_velocity.x / 100.0) + 1.0
            };
            if linear_velocity.x < 0.0 {
                linear_velocity.x += -(linear_velocity.x / 100.0) + 1.0
            };
            /*if linear_velocity.x < 1.0 {
                linear_velocity.x = 0.0
            }*/
        }
        if linear_velocity.x == 0.0 {
            status.moving = false;
        }
    }
}
