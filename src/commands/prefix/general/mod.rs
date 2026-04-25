pub mod ping;

pub use ping::ping;

pub fn commands() -> Vec<poise::Command<crate::data::Data, crate::error::Error>> {
    vec![
        ping(),
        // tambahkan command lain di sini:
        // help(),
        // info(),
    ]
}
