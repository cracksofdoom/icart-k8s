use super::{
    model::{Claims, Tokens},
    repository,
};
use crate::bootstrap::AppState;
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use identity_service_domain::{Credentials, RefreshRequest, Role, UserView};
use jsonwebtoken::{EncodingKey, Header};
use rand::RngCore;
use rust_common::error::AppError;
use sha2::{Digest, Sha256};
use std::fmt::Write;
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

const ACCESS_TOKEN_SECONDS: i64 = 15 * 60;
const REFRESH_TOKEN_DAYS: i64 = 30;

fn internal(error: impl std::fmt::Display) -> AppError {
    tracing::error!(error = %error, "identity operation failed");
    AppError::Internal
}

fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut rand_core::OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(internal)
}

fn verify_password(password: &str, hash: &str) -> bool {
    PasswordHash::new(hash).ok().is_some_and(|parsed| {
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    })
}

fn new_refresh_token() -> (String, [u8; 32]) {
    let mut random = [0_u8; 32];
    rand::rng().fill_bytes(&mut random);
    let mut token = String::with_capacity(64);
    for byte in random {
        let _ = write!(&mut token, "{byte:02x}");
    }
    let hash: [u8; 32] = Sha256::digest(token.as_bytes()).into();
    (token, hash)
}

fn token_hash(token: &str) -> [u8; 32] {
    Sha256::digest(token.as_bytes()).into()
}

fn access_token(state: &AppState, user_id: Uuid, role: &str) -> Result<String, AppError> {
    let now = OffsetDateTime::now_utc().unix_timestamp();
    let claims = Claims {
        sub: user_id,
        role: role.to_owned(),
        iat: now,
        exp: now + ACCESS_TOKEN_SECONDS,
    };
    jsonwebtoken::encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(state.jwt_secret.as_bytes()),
    )
    .map_err(internal)
}

pub async fn signup(state: &AppState, credentials: Credentials) -> Result<UserView, AppError> {
    let email = credentials.email.trim().to_lowercase();
    let hash = hash_password(&credentials.password)?;
    let user = repository::insert_user(&state.pool, Uuid::now_v7(), &email, &hash)
        .await
        .map_err(|error| {
            if error
                .as_database_error()
                .and_then(|db| db.code())
                .as_deref()
                == Some("23505")
            {
                AppError::Conflict
            } else {
                internal(error)
            }
        })?;
    repository::audit(&state.pool, Some(user.id), "user.signup")
        .await
        .map_err(internal)?;
    Ok(UserView {
        id: user.id,
        email: user.email,
        role: Role::Customer,
    })
}

pub async fn signin(state: &AppState, credentials: Credentials) -> Result<Tokens, AppError> {
    let email = credentials.email.trim().to_lowercase();
    let user = repository::user_by_email(&state.pool, &email)
        .await
        .map_err(internal)?;
    let Some(user) = user else {
        repository::audit(&state.pool, None, "user.signin_failed")
            .await
            .map_err(internal)?;
        return Err(AppError::Unauthorized);
    };
    if !verify_password(&credentials.password, &user.password_hash) {
        repository::audit(&state.pool, Some(user.id), "user.signin_failed")
            .await
            .map_err(internal)?;
        return Err(AppError::Unauthorized);
    }
    let (refresh_token, hash) = new_refresh_token();
    let mut tx = state.pool.begin().await.map_err(internal)?;
    repository::insert_session(
        &mut tx,
        &hash,
        user.id,
        OffsetDateTime::now_utc() + Duration::days(REFRESH_TOKEN_DAYS),
    )
    .await
    .map_err(internal)?;
    tx.commit().await.map_err(internal)?;
    repository::audit(&state.pool, Some(user.id), "user.signin")
        .await
        .map_err(internal)?;
    Ok(Tokens {
        access_token: access_token(state, user.id, &user.role)?,
        refresh_token,
        token_type: "Bearer",
        expires_in: ACCESS_TOKEN_SECONDS,
    })
}

pub async fn refresh(state: &AppState, request: RefreshRequest) -> Result<Tokens, AppError> {
    let old_hash = token_hash(&request.refresh_token);
    let mut tx = state.pool.begin().await.map_err(internal)?;
    let session = repository::session_for_update(&mut tx, &old_hash)
        .await
        .map_err(internal)?;
    let Some(session) = session else {
        return Err(AppError::Unauthorized);
    };
    if session.expires_at <= OffsetDateTime::now_utc() {
        return Err(AppError::Unauthorized);
    }
    let (refresh_token, new_hash) = new_refresh_token();
    repository::revoke_session(&mut tx, &old_hash)
        .await
        .map_err(internal)?;
    repository::insert_session(
        &mut tx,
        &new_hash,
        session.user_id,
        OffsetDateTime::now_utc() + Duration::days(REFRESH_TOKEN_DAYS),
    )
    .await
    .map_err(internal)?;
    tx.commit().await.map_err(internal)?;
    Ok(Tokens {
        access_token: access_token(state, session.user_id, &session.role)?,
        refresh_token,
        token_type: "Bearer",
        expires_in: ACCESS_TOKEN_SECONDS,
    })
}

pub async fn logout(state: &AppState, request: RefreshRequest) -> Result<(), AppError> {
    let mut tx = state.pool.begin().await.map_err(internal)?;
    repository::revoke_session(&mut tx, &token_hash(&request.refresh_token))
        .await
        .map_err(internal)?;
    tx.commit().await.map_err(internal)
}
