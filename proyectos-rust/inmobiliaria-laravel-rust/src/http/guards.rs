use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;
use sha2::{Digest, Sha256};

use crate::models::User;

/// Guard stateless para la API REST (UD8): valida `Authorization: Bearer <token>`
/// comparando el hash SHA-256 del token con la columna `users.api_token`.
#[singleton]
pub struct ApiTokens;

impl ApiTokens {
    pub fn hash_token(token_plano: &str) -> String {
        hex::encode(Sha256::digest(token_plano.as_bytes()))
    }
}

impl RequestGuard for ApiTokens {
    type User = User;

    async fn user(&self, request: &mut Request) -> laravel::Result<Option<User>> {
        let Some(token) = request.bearer_token() else {
            return Ok(None);
        };

        let hash = Self::hash_token(token);
        User::first_where(User::api_token.eq(hash)).await
    }
}
