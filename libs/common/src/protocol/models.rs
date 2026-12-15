use super::MessageId;
use crate::{ShortcutBinding, ShortcutTarget};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveWindowInfo {
    pub app_id: String,
    pub title: String,
    pub process_id: Option<u32>,
}

impl ActiveWindowInfo {
    pub fn is_empty(&self) -> bool {
        self.app_id.trim().is_empty() && self.title.trim().is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowTarget {
    Focused,
    AppId(String),
    Title(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WindowAction {
    Close,
    Minimize,
    Maximize,
    Fullscreen,
}

impl WindowAction {
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "close" => Some(Self::Close),
            "minimize" => Some(Self::Minimize),
            "maximize" => Some(Self::Maximize),
            "fullscreen" => Some(Self::Fullscreen),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Close => "close",
            Self::Minimize => "minimize",
            Self::Maximize => "maximize",
            Self::Fullscreen => "fullscreen",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Request {
    PointerControl {
        state: PointerState,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        position: Option<(f64, f64)>,
    },
    WindowAction {
        action: WindowAction,
    },
    CloseTargeted {
        target: WindowTarget,
    },
    ActivateTargeted {
        target: WindowTarget,
    },
    CloseAllByApp {
        app_id: String,
    },
    WindowList,
    ShortcutRegister {
        owner: String,
        binding: ShortcutBinding,
    },
    ShortcutUnregister {
        owner: String,
        id: String,
    },
    ShortcutList,
    RunCommand {
        command: String,
    },
    SystemAction {
        target: ShortcutTarget,
    },
    ImeSetLanguage {
        language: String,
    },
    ImeSetMethod {
        method: String,
    },
    ImeSetCharset {
        charset: String,
    },
    LockTransition {
        exiting: bool,
    },
    ActiveWindow,
    Ping,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PointerState {
    HiddenLocked,
    Loading,
    Normal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolError {
    UnsupportedVersion,
    UnsupportedRequest,
    NotFound,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Response {
    Ok {
        request_id: MessageId,
    },
    Shortcuts {
        request_id: MessageId,
        entries: Vec<(String, ShortcutBinding)>,
    },
    ActiveWindow {
        request_id: MessageId,
        info: Option<ActiveWindowInfo>,
    },
    WindowList {
        request_id: MessageId,
        windows: Vec<ActiveWindowInfo>,
    },
    Error {
        request_id: MessageId,
        error: ProtocolError,
    },
}

impl Response {
    pub fn request_id(&self) -> MessageId {
        match self {
            Self::Ok { request_id }
            | Self::Shortcuts { request_id, .. }
            | Self::ActiveWindow { request_id, .. }
            | Self::WindowList { request_id, .. }
            | Self::Error { request_id, .. } => *request_id,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    ActiveWindowChanged {
        info: ActiveWindowInfo,
    },
    ShortcutsChanged {
        owner: String,
        revision: u64,
    },
    CompositorReady,
    Shutdown,
    ConfigReloaded,
    LockScreen,
    ImeStateChanged {
        language: String,
        method: String,
        #[serde(default)]
        charset: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_legacy_action_names() {
        assert_eq!(WindowAction::parse("close"), Some(WindowAction::Close));
        assert_eq!(
            WindowAction::parse(" MINIMIZE "),
            Some(WindowAction::Minimize)
        );
        assert_eq!(
            WindowAction::parse("maximize"),
            Some(WindowAction::Maximize)
        );
        assert_eq!(
            WindowAction::parse("fullscreen"),
            Some(WindowAction::Fullscreen)
        );
        assert_eq!(WindowAction::parse("unknown"), None);
    }

    #[test]
    fn round_trips_action_name() {
        for action in [
            WindowAction::Close,
            WindowAction::Minimize,
            WindowAction::Maximize,
            WindowAction::Fullscreen,
        ] {
            assert_eq!(WindowAction::parse(action.as_str()), Some(action));
        }
    }

    #[test]
    fn lock_screen_event_round_trips() {
        let encoded = serde_json::to_string(&Event::LockScreen).expect("lock event serializes");
        assert_eq!(encoded, "\"lock_screen\"");
        let decoded: Event = serde_json::from_str(&encoded).expect("lock event decodes");
        assert_eq!(decoded, Event::LockScreen);
    }

    #[test]
    fn pointer_state_request_round_trips() {
        let request = Request::PointerControl {
            state: PointerState::HiddenLocked,
            position: Some((960.0, 360.0)),
        };
        let encoded = serde_json::to_string(&request).expect("pointer request serializes");
        let decoded: Request = serde_json::from_str(&encoded).expect("pointer request decodes");
        assert_eq!(decoded, request);
    }

    #[test]
    fn window_management_requests_round_trip() {
        let activate = Request::ActivateTargeted {
            target: WindowTarget::Title("main.rs - Code".to_string()),
        };
        let decoded: Request =
            serde_json::from_str(&serde_json::to_string(&activate).expect("serialize")).unwrap();
        assert_eq!(decoded, activate);

        let close_all = Request::CloseAllByApp {
            app_id: "code".to_string(),
        };
        let decoded: Request =
            serde_json::from_str(&serde_json::to_string(&close_all).expect("serialize")).unwrap();
        assert_eq!(decoded, close_all);

        let list_response = Response::WindowList {
            request_id: 7,
            windows: vec![ActiveWindowInfo {
                app_id: "code".to_string(),
                title: "main.rs - Code".to_string(),
                process_id: Some(42),
            }],
        };
        let decoded: Response =
            serde_json::from_str(&serde_json::to_string(&list_response).expect("serialize"))
                .unwrap();
        assert_eq!(decoded, list_response);
        assert_eq!(decoded.request_id(), list_response.request_id());
    }

    #[test]
    fn lock_transition_request_round_trips() {
        let request = Request::LockTransition { exiting: true };
        let encoded = serde_json::to_string(&request).expect("lock transition serializes");
        let decoded: Request = serde_json::from_str(&encoded).expect("lock transition decodes");
        assert_eq!(decoded, request);
    }
}
