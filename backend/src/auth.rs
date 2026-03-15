//! JWT creation & verification helpers.

use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

/// JWT claims payload.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    /// Subject (username or device_id).
    pub sub: String,
    /// Expiration (UNIX timestamp).
    pub exp: usize,
    /// Optional scope to distinguish user vs device tokens.
    #[serde(default)]
    pub scope: Option<String>,
}

/// Create a signed JWT.
pub fn create_access_token(
    secret_key: &str,
    subject: &str,
    expire_minutes: u64,
    scope: Option<&str>,
) -> String {
    let expiration = chrono::Utc::now()
        .checked_add_signed(chrono::Duration::minutes(expire_minutes as i64))
        .expect("valid timestamp")
        .timestamp() as usize;

    let claims = Claims {
        sub: subject.to_owned(),
        exp: expiration,
        scope: scope.map(|s| s.to_owned()),
    };

    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret_key.as_bytes()),
    )
    .expect("JWT encoding should not fail")
}

/// Decode & validate a JWT, returning claims on success.
pub fn verify_token(secret_key: &str, token: &str) -> Option<Claims> {
    let mut validation = Validation::default();
    validation.validate_exp = true;

    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret_key.as_bytes()),
        &validation,
    )
    .ok()
    .map(|data| data.claims)
}
