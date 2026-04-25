#[derive(Debug)]
pub struct Data {
    pub prefix: String,
    // Contoh field tambahan di masa depan:
    // pub db: sqlx::PgPool,
    // pub http_client: reqwest::Client,
}

impl Data {
    pub fn new(prefix: String) -> Self {
        Self { prefix }
    }
}
