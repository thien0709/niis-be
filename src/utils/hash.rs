use bcrypt::{DEFAULT_COST, hash, verify};

pub async fn hash_password(password: String) -> Result<String, ()> {
    tokio::task::spawn_blocking(move || hash(&password, DEFAULT_COST))
        .await
        .map_err(|_| ())?
        .map_err(|_| ())
}

pub async fn verify_password(password: String, hash_in_db: String) -> Result<bool, ()> {
    tokio::task::spawn_blocking(move || verify(&password, &hash_in_db).unwrap_or(false))
        .await
        .map_err(|_| ())
}