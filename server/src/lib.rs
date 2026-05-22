mod dialogs;
mod map;

//use dialogs::*;
use map::*;
use spacetimedb::{Identity, ReducerContext, Table};

#[spacetimedb::table(accessor = player)]
#[spacetimedb::table(accessor = offline_player)]
pub struct Player {
    #[primary_key]
    #[auto_inc]
    id: u128,
    identity: Identity,
    name: String,
}

#[spacetimedb::table(accessor = session)]
/// Player's joined world
pub struct Session {
    #[primary_key]
    player: u128,
    world: u128,
}

#[spacetimedb::reducer(client_connected)]
pub fn identity_connected(_ctx: &ReducerContext) {}

#[spacetimedb::reducer(client_disconnected)]
pub fn identity_disconnected(_ctx: &ReducerContext) {}

fn init_world(ctx: &ReducerContext, owner: u128) -> World {
    // todo: world generation
    ctx.db.world().insert(World { id: 0, owner })
}

#[spacetimedb::reducer]
pub fn join(ctx: &ReducerContext, name: String) {
    let identity = ctx.sender();
    let player = ctx.db.player().insert(Player {
        id: 0,
        identity,
        name,
    });

    let world = init_world(ctx, player.id);

    ctx.db.session().insert(Session {
        player: player.id,
        world: world.id,
    });
}
