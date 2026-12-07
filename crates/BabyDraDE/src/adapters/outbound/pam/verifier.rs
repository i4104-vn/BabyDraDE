use crate::domain::ports::PasswordVerifier;

pub struct PamPasswordVerifier;

impl PasswordVerifier for PamPasswordVerifier {
    fn verify(&self, username: &str, password: &str) -> bool {
        services::auth::verify_password(username, password)
    }
}
