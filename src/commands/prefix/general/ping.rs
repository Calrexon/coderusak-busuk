use crate::error::Context;

/// Prefix command: !ping
#[poise::command(
    prefix_command,
    track_edits,
    category = "General"
)]
pub async fn ping(ctx: Context<'_>) -> Result<(), crate::error::Error> {
    let start = std::time::Instant::now();

    let msg = ctx.say("Pinging...").await?;

    let elapsed = start.elapsed().as_millis();

    msg.edit(ctx, |m| {
        m.content(format!("🏓 Pong! Latency: **{}ms**", elapsed))
    })
    .await?;

    Ok(())
}
