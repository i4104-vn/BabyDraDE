pub trait PasswordVerifier {
    fn verify(&self, username: &str, password: &str) -> bool;
}
