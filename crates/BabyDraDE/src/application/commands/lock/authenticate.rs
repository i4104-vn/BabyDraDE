use crate::application::ports::PasswordVerifier;
use common::enums::LockAuthenticationOutcome;

pub struct AuthenticateCommand {
    pub username: String,
    pub password: String,
}

pub struct AuthenticateHandler<V: PasswordVerifier> {
    verifier: V,
}

impl<V: PasswordVerifier> AuthenticateHandler<V> {
    pub fn new(verifier: V) -> Self {
        Self { verifier }
    }

    pub fn execute(&self, command: &AuthenticateCommand) -> LockAuthenticationOutcome {
        if self.verifier.verify(&command.username, &command.password) {
            LockAuthenticationOutcome::Granted
        } else {
            LockAuthenticationOutcome::Denied
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeVerifier;

    impl PasswordVerifier for FakeVerifier {
        fn verify(&self, username: &str, password: &str) -> bool {
            username == "babydra" && password == "secret"
        }
    }

    fn command(password: &str) -> AuthenticateCommand {
        AuthenticateCommand {
            username: "babydra".to_string(),
            password: password.to_string(),
        }
    }

    #[test]
    fn valid_credentials_are_granted() {
        let handler = AuthenticateHandler::new(FakeVerifier);

        assert_eq!(
            handler.execute(&command("secret")),
            LockAuthenticationOutcome::Granted
        );
    }

    #[test]
    fn invalid_credentials_are_denied() {
        let handler = AuthenticateHandler::new(FakeVerifier);

        assert_eq!(
            handler.execute(&command("wrong")),
            LockAuthenticationOutcome::Denied
        );
    }
}
