use anyhow::Context;

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub redis_url: String,
    pub jwt_secret: String,
    pub google_client_id: String,
    pub google_client_secret: String,
    pub google_redirect_uri: String,
    pub github_client_id: String,
    pub github_client_secret: String,
    pub github_redirect_uri: String,
    pub frontend_url: String,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        Ok(Self {
            database_url: std::env::var("DATABASE_URL").context("DATABASE_URL missing")?,
            redis_url: std::env::var("REDIS_URL").unwrap_or_default(),
            jwt_secret: std::env::var("JWT_SECRET").context("JWT_SECRET missing")?,
            google_client_id: std::env::var("GOOGLE_CLIENT_ID").context("GOOGLE_CLIENT_ID missing")?,
            google_client_secret: std::env::var("GOOGLE_CLIENT_SECRET").context("GOOGLE_CLIENT_SECRET missing")?,
            google_redirect_uri: std::env::var("GOOGLE_REDIRECT_URI").context("GOOGLE_REDIRECT_URI missing")?,
            github_client_id: std::env::var("GITHUB_CLIENT_ID").context("GITHUB_CLIENT_ID missing")?,
            github_client_secret: std::env::var("GITHUB_CLIENT_SECRET").context("GITHUB_CLIENT_SECRET missing")?,
            github_redirect_uri: std::env::var("GITHUB_REDIRECT_URI").context("GITHUB_REDIRECT_URI missing")?,
            frontend_url: std::env::var("FRONTEND_URL")
                .unwrap_or_else(|_| "http://localhost:5173".into()),
        })
    }
}
