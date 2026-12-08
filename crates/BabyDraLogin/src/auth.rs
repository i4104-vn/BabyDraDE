use common::constants::greeter::{
    GREETER_MAX_AUTH_STEPS, GREETER_MAX_RESPONSE_BYTES, GREETER_TOO_MANY_PROMPTS,
};
use common::enums::greeter::GreeterAuthStep;
use greetd_ipc::{AuthMessageType, Request, Response};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

fn write_req(stream: &mut UnixStream, req: &Request) -> Result<(), String> {
    let body = serde_json::to_vec(req).map_err(|err| err.to_string())?;
    let len = (body.len() as u32).to_ne_bytes();
    stream
        .write_all(&len)
        .and_then(|_| stream.write_all(&body))
        .map_err(|err| err.to_string())
}

fn read_res(stream: &mut UnixStream) -> Result<Response, String> {
    let mut len_bytes = [0u8; 4];
    stream
        .read_exact(&mut len_bytes)
        .map_err(|err| err.to_string())?;
    let len = u32::from_ne_bytes(len_bytes) as usize;
    if len > GREETER_MAX_RESPONSE_BYTES {
        return Err(format!("greetd response too large: {len} bytes"));
    }
    let mut body = vec![0u8; len];
    stream
        .read_exact(&mut body)
        .map_err(|err| err.to_string())?;
    serde_json::from_slice(&body).map_err(|err| err.to_string())
}

fn error_message(stage: &str, error_type: impl std::fmt::Debug, description: &str) -> String {
    format!("{stage} failed: {error_type:?}: {description}")
}

fn unexpected(stage: &str, response: Response) -> String {
    let message = format!("Unexpected response from greetd after {stage}: {response:?}");
    tracing::error!("{message}");
    message
}

fn status_error(stage: &str, response: Response) -> String {
    match response {
        Response::Error {
            error_type,
            description,
        } => {
            let message = error_message(stage, error_type, &description);
            tracing::error!("{message}");
            message
        }
        other => unexpected(stage, other),
    }
}

fn auth_step(stage: &str, response: Response) -> GreeterAuthStep {
    match response {
        Response::Success => GreeterAuthStep::Ready,
        Response::AuthMessage {
            auth_message_type,
            auth_message,
        } => match auth_message_type {
            AuthMessageType::Visible | AuthMessageType::Secret => {
                GreeterAuthStep::Answer(auth_message)
            }
            AuthMessageType::Info | AuthMessageType::Error => {
                GreeterAuthStep::Acknowledge(auth_message)
            }
        },
        Response::Error {
            error_type,
            description,
        } => GreeterAuthStep::Failed(error_message(stage, error_type, &description)),
    }
}

fn cancel_session(stream: &mut UnixStream) {
    if let Err(err) = write_req(stream, &Request::CancelSession) {
        tracing::warn!("could not cancel stale greetd session: {err}");
        return;
    }
    match read_res(stream) {
        Ok(Response::Success) => {}
        Ok(other) => {
            tracing::warn!("Unexpected response from greetd after CancelSession: {other:?}")
        }
        Err(err) => tracing::warn!("could not read greetd CancelSession response: {err}"),
    }
}

const DEFAULT_SESSION_COMMAND: &str = "BabyDraWM";

fn session_command_from(configured: Option<&str>) -> Vec<String> {
    configured
        .unwrap_or(DEFAULT_SESSION_COMMAND)
        .split_whitespace()
        .map(str::to_string)
        .filter(|part| !part.is_empty())
        .collect()
}

fn session_command() -> Vec<String> {
    session_command_from(std::env::var("BABYDRADE_GREETER_SESSION").ok().as_deref())
}

fn authenticate(stream: &mut UnixStream, user: &str, password: &str) -> Result<(), String> {
    write_req(
        stream,
        &Request::CreateSession {
            username: user.to_string(),
        },
    )?;
    let mut response = read_res(stream)?;
    let mut stage = "CreateSession";
    let mut steps = 0;

    loop {
        match auth_step(stage, response) {
            GreeterAuthStep::Ready => break,
            GreeterAuthStep::Answer(message) => {
                tracing::debug!("greetd asks for a secret: {message}");
                steps += 1;
                if steps > GREETER_MAX_AUTH_STEPS {
                    return Err(GREETER_TOO_MANY_PROMPTS.to_string());
                }
                write_req(
                    stream,
                    &Request::PostAuthMessageResponse {
                        response: Some(password.to_string()),
                    },
                )?;
            }
            GreeterAuthStep::Acknowledge(message) => {
                tracing::debug!("greetd message: {message}");
                steps += 1;
                if steps > GREETER_MAX_AUTH_STEPS {
                    return Err(GREETER_TOO_MANY_PROMPTS.to_string());
                }
                write_req(stream, &Request::PostAuthMessageResponse { response: None })?;
            }
            GreeterAuthStep::Failed(message) => return Err(message),
        }
        stage = "Authentication";
        response = read_res(stream)?;
    }

    let command = session_command();
    if command.is_empty() {
        return Err("No desktop session command configured for the greeter".to_string());
    }
    tracing::debug!("greetd authentication succeeded; starting {command:?}");
    write_req(
        stream,
        &Request::StartSession {
            cmd: command.clone(),
            env: Vec::new(),
        },
    )?;
    match read_res(stream)? {
        Response::Success => {
            tracing::info!("greetd started session: {command:?}");
            Ok(())
        }
        other => Err(status_error("StartSession", other)),
    }
}

pub(crate) fn do_login(user: String, password: String) -> Result<(), String> {
    let socket_path = std::env::var("GREETD_SOCK")
        .map_err(|_| "GREETD_SOCK is not set; the greeter must run under greetd".to_string())?;
    let mut stream = UnixStream::connect(&socket_path)
        .map_err(|err| format!("Cannot connect to greetd socket {socket_path}: {err}"))?;

    cancel_session(&mut stream);

    let result = authenticate(&mut stream, &user, &password);
    if result.is_err() {
        cancel_session(&mut stream);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::auth_step;
    use common::enums::greeter::GreeterAuthStep;
    use greetd_ipc::{AuthMessageType, ErrorType, Response};

    #[test]
    fn success_means_ready_to_start_session() {
        assert_eq!(
            auth_step("Authentication", Response::Success),
            GreeterAuthStep::Ready
        );
    }

    #[test]
    fn password_prompts_are_answered_with_the_password() {
        for auth_message_type in [AuthMessageType::Visible, AuthMessageType::Secret] {
            let step = auth_step(
                "Authentication",
                Response::AuthMessage {
                    auth_message_type,
                    auth_message: "Password:".to_string(),
                },
            );
            assert_eq!(step, GreeterAuthStep::Answer("Password:".to_string()));
        }
    }

    #[test]
    fn info_and_error_messages_are_acknowledged() {
        for auth_message_type in [AuthMessageType::Info, AuthMessageType::Error] {
            let step = auth_step(
                "Authentication",
                Response::AuthMessage {
                    auth_message_type,
                    auth_message: "Login incorrect".to_string(),
                },
            );
            assert_eq!(
                step,
                GreeterAuthStep::Acknowledge("Login incorrect".to_string())
            );
        }
    }

    #[test]
    fn auth_error_is_reported_with_stage_and_description() {
        let step = auth_step(
            "Authentication",
            Response::Error {
                error_type: ErrorType::AuthError,
                description: "authenticate: AUTH_ERR".to_string(),
            },
        );
        assert_eq!(
            step,
            GreeterAuthStep::Failed(
                "Authentication failed: AuthError: authenticate: AUTH_ERR".to_string()
            )
        );
    }

    #[test]
    fn create_session_error_keeps_its_stage() {
        let step = auth_step(
            "CreateSession",
            Response::Error {
                error_type: ErrorType::Error,
                description: "a session is already being configured".to_string(),
            },
        );
        assert_eq!(
            step,
            GreeterAuthStep::Failed(
                "CreateSession failed: Error: a session is already being configured".to_string()
            )
        );
    }

    #[test]
    fn default_session_command_matches_installed_compositor() {
        assert_eq!(super::session_command_from(None), ["BabyDraWM"]);
    }

    #[test]
    fn configured_session_command_is_split_into_arguments() {
        assert_eq!(
            super::session_command_from(Some("  BabyDraWM   --settings  ")),
            ["BabyDraWM", "--settings"]
        );
    }
}
