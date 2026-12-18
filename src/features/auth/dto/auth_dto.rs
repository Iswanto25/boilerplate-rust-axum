use serde::Deserialize;

#[derive(Deserialize)]
pub struct AuthPayload {
    pub email: String,
    pub password: String,
}
