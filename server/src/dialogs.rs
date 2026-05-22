//! Dialogs, notifications etc.

#[spacetimedb::table(accessor = dialog)]
// Dialog window text
pub struct Dialog {
    pub player: u128,
    //category: Category, todo
    pub text: u128,
}
