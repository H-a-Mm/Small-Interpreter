use std::ops::ControlFlow::{self, Break, Continue};

use crate::logging;
use crate::tokenizer::Token;
use crate::tokenizer::{self, tokenize};

#[derive(Debug)]
pub enum Expr {
    Int(isize),

    Variable(String),

    Macro {
        name: String,
        argument: Box<Expr>,
    },

    Assignment {
        name: String,
        value: Box<Expr>,
    },

    Binary {
        left: Box<Expr>,
        op: Token,
        right: Box<Expr>,
    },
}

pub fn parse_expr(token_vector: &mut Vec<Token>, min_bp: f32) -> Expr {
    // Store Left Hand Side expr
    let mut lhs = match tokenizer::next(token_vector) {
        Token::Int(value) => Expr::Int(value),
        Token::LParen => {
            let expr = parse_expr(token_vector, 0.0);

            match tokenizer::next(token_vector) {
                Token::RParen => {}
                token => {
                    logging::throw_error::extended_errors::syntax::expected::right_brace(token)
                }
            }
            expr
        }

        Token::Identifier(name) => {
            match tokenizer::peek(token_vector) {
                Token::Equal => {
                    tokenizer::next(token_vector);

                    let value = parse_expr(token_vector, 0.0);

                    Expr::Assignment {
                        name,
                        value: Box::new(value),
                    }
                }

                Token::Macro => {
                    tokenizer::next(token_vector);

                    match tokenizer::next(token_vector) {
                    Token::LParen => {}
                    token => logging::throw_error::extended_errors::syntax::expected::left_parenthesis(token),
                }

                    let argument = parse_expr(token_vector, 0.0);

                    match tokenizer::next(token_vector) {
                    Token::RParen => {}
                    token => logging::throw_error::extended_errors::syntax::expected::right_parenthesis(token),
                }

                    Expr::Macro {
                        name,
                        argument: Box::new(argument),
                    }
                }

                _ => Expr::Variable(name),
            }
        }
        _ => logging::throw_error::extended_errors::syntax::bad_token(token_vector),
    };
    loop {
        // Store Operator expr
        let op = match tokenizer::peek(token_vector) {
            Token::Eof => return lhs,
            Token::RParen => return lhs,

            Token::Add
            | Token::Dif
            | Token::Mul
            | Token::EqualToo
            | Token::Greater
            | Token::NotEqualTo
            | Token::Less
            | Token::Div => tokenizer::peek(token_vector),

            _ => panic!("Bad token {:?}", token_vector),
        };

        // Retrive binding power of operator
        let (l_bp, r_bp) = infix_binding_power(&op);
        if l_bp < min_bp {
            break;
        }

        tokenizer::next(token_vector); // consume operator

        //Store Right Hand side expr
        let rhs = parse_expr(token_vector, r_bp);

        lhs = Expr::Binary {
            left: Box::new(lhs),
            op,
            right: Box::new(rhs),
        };
    }
    lhs
}

// Returns the proper binding power for the operation
fn infix_binding_power(token: &Token) -> (f32, f32) {
    match token {
        Token::Add | Token::Dif => (1.0, 1.1),      // left associative
        Token::Mul | Token::Div => (2.0, 2.1),      // left associative
        Token::Greater | Token::Less => (1.0, 1.1), // left associative
        Token::EqualToo | Token::NotEqualTo => (1.0, 1.1),
        _ => logging::throw_error::unsupported_operation(logging::throw_error::InputFn1::TokenRef(
            token,
        )),
    }
}
