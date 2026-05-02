/// SPDX-FileCopyrightText: 2026 AnmiTaliDev <anmitalidev@nuros.org>
/// SPDX-License-Identifier: GPL-3.0-or-later
use thiserror::Error;

/// Main error type for the Math application.
#[derive(Debug, Error)]
pub enum MathError {
    #[error("Parse error: {0}")]
    ParseError(String),

    #[error("Evaluation error: {0}")]
    EvalError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    SerdeError(#[from] serde_json::Error),

    #[error("Division by zero")]
    DivisionByZero,

    #[error("Overflow error")]
    Overflow,

    #[error("Unknown operation: {0}")]
    UnknownOperation(String),
}

pub type MathResult<T> = Result<T, MathError>;
