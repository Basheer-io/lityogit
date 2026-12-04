use std::fmt;

#[derive(Debug)]
pub enum AppError {
    Input(String),
    Output(String),
    Network(String),
}

impl std::error::Error for AppError {}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Input(m) => write!(f, "{m}"),
            AppError::Output(m) => write!(f, "{m}"),
            AppError::Network(m) => write!(f, "{m}"),
        }
    }
}

impl AppError {
    pub fn input(msg: impl Into<String>) -> Self {
        AppError::Input(msg.into())
    }
    pub fn output(msg: impl Into<String>) -> Self {
        AppError::Output(msg.into())
    }
    pub fn network(msg: impl Into<String>) -> Self {
        AppError::Network(msg.into())
    }
    pub fn exit_code(&self) -> i32 {
        match self {
            AppError::Input(_) => 2,
            AppError::Output(_) => 1,
            AppError::Network(_) => 1,
        }
    }
}

impl From<String> for AppError {
    fn from(s: String) -> Self {
        AppError::Input(s)
    }
}

impl From<std::io::Error> for AppError {
    fn from(error: std::io::Error) -> Self {
        AppError::input(format!("io error: {}", error))
    }
}
