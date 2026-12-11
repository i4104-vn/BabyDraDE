#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SwipeDirection {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowIntent {
    Consumed,
    CycleFocus { forward: bool },
    Maximize,
    Minimize,
    Fullscreen,
    Close,
    MiddleClick,
    ShowDesktop,
    OpenLauncher,
    Back,
}

impl SwipeDirection {
    pub fn from_delta(dx: f64, dy: f64, threshold: f64) -> Option<Self> {
        let abs_x = dx.abs();
        let abs_y = dy.abs();
        if abs_x < threshold && abs_y < threshold {
            return None;
        }
        match true {
            _ if abs_x >= abs_y => {
                if dx > 0.0 {
                    Some(Self::Right)
                } else {
                    Some(Self::Left)
                }
            }
            _ if dy > 0.0 => Some(Self::Down),
            _ => Some(Self::Up),
        }
    }
}
