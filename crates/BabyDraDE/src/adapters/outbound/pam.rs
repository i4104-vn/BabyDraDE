use crate::application::ports::PasswordVerifier;
use services::auth::verify_password;

pub struct PamPasswordVerifier;

impl PasswordVerifier for PamPasswordVerifier {
    fn verify(&self, username: &str, password: &str) -> bool {
        verify_password(username, password)
    }
}
