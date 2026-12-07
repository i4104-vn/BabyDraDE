#[derive(Debug, PartialEq, Eq)]
pub enum GreeterAuthStep {
    Answer(String),
    Acknowledge(String),
    Ready,
    Failed(String),
}
