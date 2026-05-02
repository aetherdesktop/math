/// SPDX-FileCopyrightText: 2026 AnmiTaliDev <anmitalidev@nuros.org>
/// SPDX-License-Identifier: GPL-3.0-or-later
use crate::engine::operation::Associativity;
use crate::engine::OperationRegistry;
use crate::error::{MathError, MathResult};

pub struct Parser<'a> {
    registry: &'a OperationRegistry,
}

#[derive(Debug, Clone)]
enum Token {
    Number(f64),
    Operator(String),
    LeftParen,
    RightParen,
}

impl<'a> Parser<'a> {
    #[must_use]
    pub fn new(registry: &'a OperationRegistry) -> Self {
        Self { registry }
    }

    pub fn evaluate(&self, expression: &str) -> MathResult<f64> {
        let tokens = self.tokenize(expression)?;
        let rpn = self.shunting_yard(tokens)?;
        self.evaluate_rpn(rpn)
    }

    fn tokenize(&self, expression: &str) -> MathResult<Vec<Token>> {
        let mut tokens = Vec::new();
        let mut chars = expression.chars().peekable();

        while let Some(&c) = chars.peek() {
            match c {
                '0'..='9' | '.' => {
                    let mut num_str = String::new();
                    while let Some(&nc) = chars.peek() {
                        if nc.is_ascii_digit() || nc == '.' {
                            num_str.push(chars.next().unwrap());
                        } else {
                            break;
                        }
                    }
                    let num = num_str
                        .parse::<f64>()
                        .map_err(|_| MathError::ParseError(format!("Invalid number: {num_str}")))?;
                    tokens.push(Token::Number(num));
                }
                '(' => {
                    tokens.push(Token::LeftParen);
                    chars.next();
                }
                ')' => {
                    tokens.push(Token::RightParen);
                    chars.next();
                }
                c if c.is_whitespace() => {
                    chars.next();
                }
                _ => {
                    let mut op_str = String::new();
                    while let Some(&nc) = chars.peek() {
                        if !nc.is_ascii_digit()
                            && nc != '.'
                            && nc != '('
                            && nc != ')'
                            && !nc.is_whitespace()
                        {
                            op_str.push(chars.next().unwrap());
                            if self.registry.get(&op_str).is_some() {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                    if self.registry.get(&op_str).is_some() {
                        tokens.push(Token::Operator(op_str));
                    } else {
                        return Err(MathError::UnknownOperation(op_str));
                    }
                }
            }
        }
        Ok(tokens)
    }

    fn shunting_yard(&self, tokens: Vec<Token>) -> MathResult<Vec<Token>> {
        let mut output_queue = Vec::new();
        let mut operator_stack = Vec::new();

        for token in tokens {
            match token {
                Token::Number(_) => output_queue.push(token),
                Token::Operator(ref symbol) => {
                    let op1 = self.registry.get(symbol).unwrap();
                    while let Some(Token::Operator(ref top_symbol)) = operator_stack.last() {
                        let op2 = self.registry.get(top_symbol).unwrap();
                        if (op1.associativity() == Associativity::Left
                            && op1.precedence() <= op2.precedence())
                            || (op1.associativity() == Associativity::Right
                                && op1.precedence() < op2.precedence())
                        {
                            output_queue.push(operator_stack.pop().unwrap());
                        } else {
                            break;
                        }
                    }
                    operator_stack.push(token);
                }
                Token::LeftParen => operator_stack.push(token),
                Token::RightParen => {
                    while let Some(top) = operator_stack.pop() {
                        if matches!(top, Token::LeftParen) {
                            break;
                        }
                        output_queue.push(top);
                        if operator_stack.is_empty() {
                            return Err(MathError::ParseError("Mismatched parentheses".into()));
                        }
                    }
                }
            }
        }

        while let Some(op) = operator_stack.pop() {
            if matches!(op, Token::LeftParen) {
                return Err(MathError::ParseError("Mismatched parentheses".into()));
            }
            output_queue.push(op);
        }

        Ok(output_queue)
    }

    fn evaluate_rpn(&self, rpn: Vec<Token>) -> MathResult<f64> {
        let mut stack = Vec::new();

        for token in rpn {
            match token {
                Token::Number(n) => stack.push(n),
                Token::Operator(symbol) => {
                    let op = self.registry.get(&symbol).unwrap();
                    let arity = op.arity();
                    if stack.len() < arity {
                        return Err(MathError::EvalError(format!(
                            "Insufficient operands for {symbol}"
                        )));
                    }
                    let mut operands = Vec::with_capacity(arity);
                    for _ in 0..arity {
                        operands.push(stack.pop().unwrap());
                    }
                    operands.reverse();
                    stack.push(op.evaluate(&operands)?);
                }
                _ => unreachable!("RPN should only contain numbers and operators"),
            }
        }

        if stack.len() == 1 {
            Ok(stack.pop().unwrap())
        } else {
            Err(MathError::EvalError("Invalid expression".into()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::OperationRegistry;

    #[test]
    fn test_basic_arithmetic() {
        let registry = OperationRegistry::new();
        let parser = Parser::new(&registry);

        assert_eq!(parser.evaluate("2 + 2").unwrap(), 4.0);
        assert_eq!(parser.evaluate("10 - 5").unwrap(), 5.0);
        assert_eq!(parser.evaluate("3 × 4").unwrap(), 12.0);
        assert_eq!(parser.evaluate("20 ÷ 5").unwrap(), 4.0);
    }

    #[test]
    fn test_precedence() {
        let registry = OperationRegistry::new();
        let parser = Parser::new(&registry);

        assert_eq!(parser.evaluate("2 + 3 × 4").unwrap(), 14.0);
        assert_eq!(parser.evaluate("(2 + 3) × 4").unwrap(), 20.0);
    }

    #[test]
    fn test_division_by_zero() {
        let registry = OperationRegistry::new();
        let parser = Parser::new(&registry);

        assert!(matches!(
            parser.evaluate("5 ÷ 0"),
            Err(MathError::DivisionByZero)
        ));
    }
}
