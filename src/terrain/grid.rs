use bevy::prelude::*;
use crate::TILE;

const ARENA_H: usize = 19; // 19 tiles high
const ARENA_W: usize = 25; // 25 tiles wide

#[derive(Clone, Copy, PartialEq)]
pub enum Tile{
    Empty,
    Wall,
    Platform,
}

pub fn build_grid() -> Vec<Vec<Tile>>{
    vec![vec![Tile::Empty; ARENA_W ]; ARENA_H]
}

pub fn build_walls(grid: &mut Vec<Vec<Tile>>){
    for i in 0..ARENA_W{
        grid[0][i] = Tile::Wall;
        grid[ARENA_H - 1][i] = Tile::Wall;
    }
    for i in 0..ARENA_H{
        grid[i][0] = Tile::Wall;
        grid[i][ARENA_W - 1] = Tile::Wall;
    }
}

pub fn build_platforms(grid: &mut Vec<Vec<Tile>>){
    for i in 0..ARENA_W{
        grid[ARENA_H / 2][i] = Tile::Platform;
    }
}

pub fn build_arena() -> Vec<Vec<Tile>>{
    let mut grid = build_grid();
    build_walls(&mut grid);
    build_platforms(&mut grid);
    grid
}

pub fn tile_to_world(col:usize, row:usize) -> Vec2{
    let left_edge = -(ARENA_W as f32* TILE) / 2.0;
    let bottom_edge = -(ARENA_H as f32* TILE) / 2.0;
    let coord_x = left_edge + (col as f32 + 0.5) * TILE;
    let coord_y = bottom_edge +  (row as f32 + 0.5) * TILE;
    Vec2::new(coord_x, coord_y)
}
