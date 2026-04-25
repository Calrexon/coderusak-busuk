use poise::serenity_prelude as serenity;
use tracing::info;

pub async fn event_handler(
    ctx: &serenity::Context,
    event: &serenity::FullEvent,
    _framework: poise::FrameworkContext<'_, crate::data::Data, crate::error::Error>,
    _data: &crate::data::Data,
) -> Result<(), crate::error::Error> {
    match event {
        serenity::FullEvent::Ready { data_about_bot } => {
            info!("Bot online sebagai: {}", data_about_bot.user.name);
            set_presence(ctx).await;
        }

        serenity::FullEvent::GuildMemberAddition { new_member } => {
            info!("Member baru bergabung: {}", new_member.user.name);
        }

        _ => {}
    }

    Ok(())
}

async fn set_presence(ctx: &serenity::Context) {
    use serenity::gateway::ActivityData;

    // Pilih activity sesuai kebutuhan:
    let activity = ActivityData::playing("Rust is blazingly fast 🦀");
    // let activity = ActivityData::watching("over the server");
    // let activity = ActivityData::listening("to /help commands");
    // let activity = ActivityData::competing("a tournament");

    ctx.set_presence(
        Some(activity),
        serenity::OnlineStatus::Online,
        // serenity::OnlineStatus::Idle
        // serenity::OnlineStatus::DoNotDisturb
        // serenity::OnlineStatus::Invisible
    );
}
