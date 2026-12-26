use super::App;
use super::GameLayer;
use bevy::prelude::*;
use crate::TILE;

pub mod platforms;
pub mod walls;
pub mod grid;

pub fn terrain_plugin(app: &mut App){
    app.add_systems(Startup, spawn_terrain);
}

fn spawn_terrain(mut commands: Commands){
    let arena = grid::build_arena();
    for (row, tiles) in arena.iter().enumerate(){
        for (col, tile) in tiles.iter().enumerate(){
            let pos = grid::tile_to_world(col, row);
            match tile{
                grid::Tile::Wall => {
                    commands.spawn(walls::Wall::new(pos)); // fix this
                }
                grid::Tile::Platform =>{
                    commands.spawn(platforms::StaticPlatforms::new(pos)); // And this
                }
                grid::Tile::Empty => continue,
            }
        }
    }
}


