/// SPDX-FileCopyrightText: 2026 AnmiTaliDev <anmitalidev@nuros.org>
/// SPDX-License-Identifier: GPL-3.0-or-later
use crate::error::MathResult;
use std::fmt::Debug;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Associativity {
    Left,
    Right,
}

pub trait Operation: Debug + Send + Sync {
    fn symbol(&self) -> &str;

    fn arity(&self) -> usize;

    fn precedence(&self) -> i32;

    fn associativity(&self) -> Associativity;

    fn evaluate(&self, operands: &[f64]) -> MathResult<f64>;
}

#[derive(Debug)]
pub struct Add;

impl Operation for Add {
    fn symbol(&self) -> &str {
        "+"
    }
    fn arity(&self) -> usize {
        2
    }
    fn precedence(&self) -> i32 {
        10
    }
    fn associativity(&self) -> Associativity {
        Associativity::Left
    }
    fn evaluate(&self, operands: &[f64]) -> MathResult<f64> {
        Ok(operands[0] + operands[1])
    }
}

#[derive(Debug)]
pub struct Subtract;

impl Operation for Subtract {
    fn symbol(&self) -> &str {
        "-"
    }
    fn arity(&self) -> usize {
        2
    }
    fn precedence(&self) -> i32 {
        10
    }
    fn associativity(&self) -> Associativity {
        Associativity::Left
    }
    fn evaluate(&self, operands: &[f64]) -> MathResult<f64> {
        Ok(operands[0] - operands[1])
    }
}

#[derive(Debug)]
pub struct Multiply;

impl Operation for Multiply {
    fn symbol(&self) -> &str {
        "×"
    }
    fn arity(&self) -> usize {
        2
    }
    fn precedence(&self) -> i32 {
        20
    }
    fn associativity(&self) -> Associativity {
        Associativity::Left
    }
    fn evaluate(&self, operands: &[f64]) -> MathResult<f64> {
        Ok(operands[0] * operands[1])
    }
}

#[derive(Debug)]
pub struct Divide;

impl Operation for Divide {
    fn symbol(&self) -> &str {
        "÷"
    }
    fn arity(&self) -> usize {
        2
    }
    fn precedence(&self) -> i32 {
        20
    }
    fn associativity(&self) -> Associativity {
        Associativity::Left
    }
    fn evaluate(&self, operands: &[f64]) -> MathResult<f64> {
        if operands[1] == 0.0 {
            return Err(crate::error::MathError::DivisionByZero);
        }
        Ok(operands[0] / operands[1])
    }
}
