use std::collections::HashMap;
use std::fmt;

use crate::logging;
use crate::parser::Expr;
use crate::tokenizer::Token;

#[derive(Debug)]
pub enum Output {
    Int(isize),
    String(String),
    Bool(bool),
    None(),
}

impl fmt::Display for Output {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Output::Int(v) => write!(f, "{v}"),
            Output::String(v) => write!(f, "{v}"),
            Output::Bool(v) => write!(f, "{v}"),
            Output::None() => write!(f, ""),
        }
    }
}

pub fn eval(expr: Expr, variables: &mut HashMap<String, isize>) -> Output {
    match expr {
        Expr::Int(n) => Output::Int(n),

        Expr::Variable(name) => Output::Int(
            *variables
                .get(&name)
                .unwrap_or_else(|| logging::throw_error::definition::variable(name)),
        ),

        Expr::Binary { left, op, right } => {
            let lhs = eval(*left, variables);
            let rhs = eval(*right, variables);

            match (lhs, rhs) {
                (Output::Int(l), Output::Int(r)) => match op {
                    Token::Add => Output::Int(l + r),
                    Token::Dif => Output::Int(l - r),
                    Token::Mul => Output::Int(l * r),
                    Token::Div => Output::Int(l / r),
                    Token::EqualToo => Output::Bool(l == r),
                    Token::Greater => Output::Bool(l > r),
                    Token::Less => Output::Bool(l < r),
                    Token::NotEqualTo => Output::Bool(l != r),

                    _ => logging::throw_error::unsupported_operation(
                        logging::throw_error::InputFn1::TokenVal(op),
                    ),
                },

                _ => {
                    unimplemented!()
                }
            }
        }

        Expr::Assignment { name, value } => {
            // Edge cases
            match value.as_ref() {
                Expr::Macro { .. } => {
                    logging::throw_error::malformed_assignment::macroinstruction();
                }
                _ => {}
            }

            let result = eval(*value, variables);

            match result {
                Output::Int(value) => {
                    variables.insert(name, value);
                    Output::Int(value)
                }

                Output::Bool(_) => {
                    logging::throw_error::malformed_assignment::boolean();
                }
                _ => Output::None(),
            }
        }

        // Hard coded interpreter macros
        Expr::Macro { name, argument } => {
            let arg = eval(*argument, variables);

            match name.as_str() {
                "print" => {
                    print!("{} \n", arg);
                    Output::None()
                }

                "println" => {
                    println!("{} \n", arg);
                    Output::None()
                }

                "panic" => {
                    panic!("{} \n", arg);
                }

                _ => {
                    logging::throw_error::extended_errors::legacy_errors::datatypes::type_mismatch(
                        logging::throw_error::InputFn0::<String>::Literal(name),
                    )
                } // TODO: REFACTOR THIS AS THIS IS "LEGACY" CODE
            }
        }
    }
}
