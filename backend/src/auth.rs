use chrono::Utc;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use std::error::Error;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: i64,
    pub iat: i64,
    pub user_id: String,
}

#[derive(Clone)]
pub struct JwtConfig {
    pub secret: String,
    pub expiration_hours: i64,
}

impl JwtConfig {
    pub fn new(secret: String, expiration_hours: i64) -> Self {
        Self {
            secret,
            expiration_hours,
        }
    }

    pub fn generate_token(&self, user_id: &str, email: &str) -> Result<String, Box<dyn Error>> {
        let now = Utc::now();
        let exp = now.timestamp() + (self.expiration_hours * 3600);
        let iat = now.timestamp();

        let claims = Claims {
            sub: email.to_string(),
            exp,
            iat,
            user_id: user_id.to_string(),
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.secret.as_ref()),
        )?;

        Ok(token)
    }

    #[allow(dead_code)]
    pub fn verify_token(&self, token: &str) -> Result<Claims, Box<dyn Error>> {
        let data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.secret.as_ref()),
            &Validation::default(),
        )?;

        Ok(data.claims)
    }
}

pub fn hash_password(password: &str) -> Result<String, Box<dyn Error>> {
    let hash = bcrypt::hash(password, 12)?;
    Ok(hash)
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, Box<dyn Error>> {
    let is_valid = bcrypt::verify(password, hash)?;
    Ok(is_valid)
}
