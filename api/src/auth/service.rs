use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::Utc;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use uuid::Uuid;

use crate::core::errors::AppError;
use super::model::{Claims, GitHubEmail, GitHubUser, GoogleUser};

pub fn __hash_pwd(pwd: &str) -> Result<String, AppError> {
    let _salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(pwd.as_bytes(), &_salt)
        .map(|h| h.to_string())
        .map_err(|_| AppError::Internal("failed to hash pwd".into()))
}

pub fn __verify_pwd(pwd: &str, hash: &str) -> Result<bool, AppError> {
    let _parsed = PasswordHash::new(hash)
        .map_err(|_| AppError::Internal("invalid pwd hash".into()))?;
    Ok(Argon2::default().verify_password(pwd.as_bytes(), &_parsed).is_ok())
}

pub fn __sign_tok(uid: Uuid, secret: &str) -> Result<String, AppError> {
    let _now = Utc::now().timestamp() as usize;
    let _claims = Claims { sub: uid, iat: _now, exp: _now + 15 * 60 };
    encode(&Header::default(), &_claims, &EncodingKey::from_secret(secret.as_bytes()))
        .map_err(|_| AppError::Internal("failed to sign tok".into()))
}

pub fn __sign_refresh(uid: Uuid, secret: &str) -> Result<String, AppError> {
    let _now = Utc::now().timestamp() as usize;
    let _claims = Claims { sub: uid, iat: _now, exp: _now + 30 * 24 * 60 * 60 };
    encode(&Header::default(), &_claims, &EncodingKey::from_secret(secret.as_bytes()))
        .map_err(|_| AppError::Internal("failed to sign refresh".into()))
}

pub fn __verify_tok(tok: &str, secret: &str) -> Result<Claims, AppError> {
    decode::<Claims>(tok, &DecodingKey::from_secret(secret.as_bytes()), &Validation::default())
        .map(|d| d.claims)
        .map_err(|_| AppError::Unauthorized("invalid or expired tok".into()))
}

pub fn __gen_state() -> String {
    use rand::Rng;
    rand::thread_rng()
        .sample_iter(&rand::distributions::Alphanumeric)
        .take(32)
        .map(char::from)
        .collect()
}

pub fn __google_url(client_id: &str, redirect_uri: &str, state: &str) -> String {
    format!(
        "https://accounts.google.com/o/oauth2/v2/auth\
        ?client_id={client_id}\
        &redirect_uri={redirect_uri}\
        &response_type=code\
        &scope=openid%20email%20profile\
        &state={state}\
        &access_type=offline"
    )
}

pub fn __github_url(client_id: &str, redirect_uri: &str, state: &str) -> String {
    format!(
        "https://github.com/login/oauth/authorize\
        ?client_id={client_id}\
        &redirect_uri={redirect_uri}\
        &scope=user:email\
        &state={state}"
    )
}

pub async fn __fetch_google_usr(
    http: &reqwest::Client,
    cfg: &crate::core::config::Config,
    code: &str,
) -> Result<GoogleUser, AppError> {
    let _tok_res = http
        .post("https://oauth2.googleapis.com/token")
        .json(&serde_json::json!({
            "client_id":     cfg.google_client_id,
            "client_secret": cfg.google_client_secret,
            "redirect_uri":  cfg.google_redirect_uri,
            "grant_type":    "authorization_code",
            "code":          code,
        }))
        .send().await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let _tok: serde_json::Value = _tok_res.json().await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let _access = _tok["access_token"].as_str()
        .ok_or_else(|| AppError::Internal("no access_token from Google".into()))?;

    http.get("https://www.googleapis.com/oauth2/v2/userinfo")
        .bearer_auth(_access)
        .send().await
        .map_err(|e| AppError::Internal(e.to_string()))?
        .json::<GoogleUser>().await
        .map_err(|e| AppError::Internal(e.to_string()))
}

pub async fn __fetch_github_usr(
    http: &reqwest::Client,
    cfg: &crate::core::config::Config,
    code: &str,
) -> Result<GitHubUser, AppError> {
    let _tok_res = http
        .post("https://github.com/login/oauth/access_token")
        .header("Accept", "application/json")
        .json(&serde_json::json!({
            "client_id":     cfg.github_client_id,
            "client_secret": cfg.github_client_secret,
            "redirect_uri":  cfg.github_redirect_uri,
            "code":          code,
        }))
        .send().await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let _tok: serde_json::Value = _tok_res.json().await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let _access = _tok["access_token"].as_str()
        .ok_or_else(|| AppError::Internal("no access_token from GitHub".into()))?;

    let mut _usr = http
        .get("https://api.github.com/user")
        .bearer_auth(_access)
        .header("User-Agent", "reverie-api")
        .send().await
        .map_err(|e| AppError::Internal(e.to_string()))?
        .json::<GitHubUser>().await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    if _usr.email.is_none() {
        let _emails = http
            .get("https://api.github.com/user/emails")
            .bearer_auth(_access)
            .header("User-Agent", "reverie-api")
            .send().await
            .map_err(|e| AppError::Internal(e.to_string()))?
            .json::<Vec<GitHubEmail>>().await
            .map_err(|e| AppError::Internal(e.to_string()))?;

        _usr.email = _emails.into_iter()
            .find(|e| e.primary && e.verified)
            .map(|e| e.email);
    }

    Ok(_usr)
}
