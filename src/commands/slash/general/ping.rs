use crate::error::Context;

/// Slash command: /ping
#[poise::command(
    slash_command,
    category = "General",
    description_localized("en-US", "Check bot latency")
)]
pub async fn ping(
    ctx: Context<'_>,
    #[description = "Show detailed info?"] verbose: Option<bool>,
) -> Result<(), crate::error::Error> {
    use poise::serenity_prelude as serenity;

    let start = std::time::Instant::now();

    ctx.defer().await?;

    let elapsed = start.elapsed().as_millis();
    let verbose = verbose.unwrap_or(false);

    let description = if verbose {
        format!(
            "🏓 **Pong!**\n\
             ⏱ Latency: **{}ms**\n\
             📡 Shard: **{}**\n\
             🤖 Prefix: **{}**",
            elapsed,
            ctx.serenity_context().shard_id,
            ctx.data().prefix,
        )
    } else {
        format!("🏓 Pong! Latency: **{}ms**", elapsed)
    };

    ctx.send(|reply| {
        reply.embed(|e| {
            e.title("Pong!")
                .description(description)
                .color(serenity::Color::BLURPLE)
        })
    })
    .await?;

    Ok(())
}
