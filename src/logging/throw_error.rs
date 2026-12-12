macro_rules! log_error {
    // allows for a pre-formatted panic.
    ($($arg:tt)*) => {
        panic!("\n{}\n", format_args!($($arg)*))
    };
}
#[derive(Debug)]
pub enum InputFn0<T> {
    List(Vec<T>),
    U8(char),
    Literal(String),
}
#[derive(Debug)]
pub enum InputFn1<'t> {
    TokenVal(crate::tokenizer::Token),
    TokenRef(&'t crate::tokenizer::Token),
}

pub mod state_machine {
    pub fn error() -> ! {
        log_error!(
            "\n\nState Machine threw an error at the match arm. \nPlease create an issue.\n"
        );
    }
    pub fn need_arg() -> ! {
        log_error!(
            "must have a command and/or argument.\n Format: \"/src/main.bpp {{[command] | [flag] }}, {{flag}}...\" "
        );
    }
    pub fn need_filepath() -> ! {
        log_error!(
            "must start the filepath with a double qoute and end with a double qoute.\n example: \"/src/foo.bpp\" "
        );
    }
}

pub mod definition {
    pub fn variable(literal: String) -> ! {
        log_error!("\n\nUndefined variable: {literal}.\nPlease define {literal} as a variable.\n");
    }

    pub fn boolean(literal: String) -> ! {
        log_error!("\n\nUndefined boolean: {literal}.\nPlease define {literal} as a boolean.\n");
    }
}

pub mod malformed_assignment {
    pub fn macroinstruction() -> ! {
        log_error!("\n\nCannot assign a macro to a result");
    }
    pub fn boolean() -> ! {
        log_error!("\n\nCannot assign a boolean to a result");
    }
}
pub fn unsupported_operation<'t>(item: crate::logging::throw_error::InputFn1<'t>) -> ! {
    log_error!(
        "\n\nYou inputted a unsupported operation: {:?}. \n
        Please check you have inputted a supported operation.\n\nIf you believe this was an error,
        please submit an issue on GitHub.",
        item
    );
}

// extended errors

pub mod extended_errors {

    pub mod legacy_errors {
        // TODO: REFACTOR THIS AS THIS IS "LEGACY" CODE
        pub fn unknown_macro(literal: String) -> ! {
            log_error!("Unknown macro: {}", literal)
        }
        pub mod datatypes {
            pub fn type_mismatch<T: std::fmt::Debug>(
                item: crate::logging::throw_error::InputFn0<T>,
            ) -> ! {
                log_error!(
                    "\n\n. Type mismatch. ILLEGAL OPERATION: {:?}. No further information.\n\n Please submit an issue",
                    item
                );
            }
        }
    }

    pub mod syntax {

        pub mod expected {
            pub fn left_brace(item: crate::tokenizer::Token) -> ! {
                log_error!("expected a left brace, found {:?}", item);
            }
            pub fn right_brace(item: crate::tokenizer::Token) -> ! {
                log_error!("expected a right brace, found {:?}", item);
            }
            pub fn left_parenthesis(item: crate::tokenizer::Token) -> ! {
                log_error!("expected a left parenthesis, found {:?}", item);
            }
            pub fn right_parenthesis(item: crate::tokenizer::Token) -> ! {
                log_error!("expected a right parenthesis, found {:?}", item);
            }
            pub fn semicolon(item: crate::tokenizer::Token) -> ! {
                log_error!("expected a semicolon to delimit line, found {:?}", item);
            }
        }

        pub fn bad_token(item: impl std::fmt::Debug) -> ! {
            log_error!("Bad token at location -> {:?}", item);
        }
    }
}
