pub mod general;

pub fn all_commands() -> Vec<poise::Command<crate::data::Data, crate::error::Error>> {
    let mut commands = vec![];

    commands.extend(general::commands());
    // commands.extend(moderation::commands());
    // commands.extend(music::commands());

    commands
}
