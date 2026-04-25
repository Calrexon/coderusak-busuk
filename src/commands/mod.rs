pub mod prefix;
pub mod slash;

pub fn all() -> Vec<poise::Command<crate::data::Data, crate::error::Error>> {
    let mut commands = vec![];

    commands.extend(prefix::all_commands());
    commands.extend(slash::all_commands());

    commands
}
