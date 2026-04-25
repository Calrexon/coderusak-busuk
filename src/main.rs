mod commands;
mod data;
mod error;
mod handler;

use data::Data;
use dotenvy::dotenv;
use poise::serenity_prelude as serenity;
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv().ok();

    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let token = std::env::var("DISCORD_TOKEN")
        .expect("DISCORD_TOKEN harus di-set di .env");

    let prefix = std::env::var("PREFIX").unwrap_or_else(|_| "!".to_string());

    let commands = commands::all();
    info!("Total commands terdaftar: {}", commands.len());

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands,
            prefix_options: poise::PrefixFrameworkOptions {
                prefix: Some(prefix.clone()),
                edit_tracker: Some(poise::EditTracker::for_timespan(
                    std::time::Duration::from_secs(3600),
                )),
                case_insensitive_commands: true,
                ..Default::default()
            },
            event_handler: |ctx, event, framework, data| {
                Box::pin(handler::event_handler(ctx, event, framework, data))
            },
            on_error: |error| Box::pin(on_error(error)),
            ..Default::default()
        })
        .setup(move |ctx, _ready, framework| {
            Box::pin(async move {
                info!("Registering slash commands...");
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                Ok(Data::new(prefix))
            })
        })
        .build();

    let intents = serenity::GatewayIntents::non_privileged()
        | serenity::GatewayIntents::MESSAGE_CONTENT
        | serenity::GatewayIntents::GUILD_MEMBERS;

    let mut client = serenity::ClientBuilder::new(&token, intents)
        .framework(framework)
        .await?;

    info!("Memulai bot...");
    client.start().await?;

    Ok(())
}

async fn on_error(error: poise::FrameworkError<'_, Data, error::Error>) {
    use poise::FrameworkError::*;

    match error {
        Setup { error, .. } => {
            tracing::error!("Error saat setup: {:?}", error);
        }
        Command { error, ctx, .. } => {
            tracing::error!("Error di command '{}': {:?}", ctx.command().name, error);
            let _ = ctx
                .say(format!("❌ Terjadi error: `{}`", error))
                .await;
        }
        CommandCheckFailed { error, ctx, .. } => {
            if let Some(err) = error {
                tracing::warn!("Check gagal di '{}': {:?}", ctx.command().name, err);
            }
        }
        _ => {
            tracing::warn!("Error tidak tertangani: {:?}", error);
        }
    }
}
