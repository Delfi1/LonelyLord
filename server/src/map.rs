//use spacetimedb::{Identity, ReducerContext, Table};
use spacetimedb::SpacetimeType;

#[derive(SpacetimeType)]
pub enum Tile {
    Water,
    Sand,
    Grass,
}

#[spacetimedb::table(accessor = world)]
// World structure data
pub struct World {
    #[primary_key]
    #[auto_inc]
    pub id: u128,
    pub owner: u128,
}

#[spacetimedb::table(accessor = chunk)]
// 2d 8x8 TileMap
pub struct Chunk {
    #[index(btree)]
    pub world: u128,
    pub x: i32,
    pub y: i32,
    tiles: Vec<Vec<Tile>>,
}
