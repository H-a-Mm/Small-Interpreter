use crate::tokenizer::Token;

macro_rules! log_error {
    // allows for a pre-formatted panic.
    ($($arg:tt)*) => {
        panic!("\n\n{}\n\n", format_args!($($arg)*))
    };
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
pub mod unsupported_operation {
    pub fn as_value(literal: crate::tokenizer::Token) -> ! {
        log_error!(
            "\n\nYou inputted a unsupported operation: {:?}. \nPlease check you have inputted a supported operation.\n\nIf you believe this was an error, please submit an issue on GitHub.",
            literal
        );
    }

    use crate::tokenizer::Token;

    pub fn as_ref(literal: &Token) -> ! {
        log_error!(
            "\n\nYou inputted a unsupported operation: {:?}. \nPlease check you have inputted a supported operation.\n\nIf you believe this was an error, please submit an issue on GitHub.",
            literal
        );
    }
}

// extended errors

pub mod extended_errors {

    pub mod legacy_errors {
        // TODO: REFACTOR THIS AS THIS IS "LEGACY" CODE
        pub fn unknown_macro(literal: String) -> ! {
            log_error!("Unknown macro: {}", literal)
        }
        pub mod datatypes {
            pub mod type_mismatch {
                use crate::tokenizer::Token;

                pub fn as_str(item: String) -> ! {
                    log_error!(
                        "\n\n. Type mismatch. ILLEGAL OPERATION: {:?}. No further information.\n\n Please submit an issue",
                        item
                    );
                }
                pub fn as_token(item: crate::tokenizer::Token) {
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

            pub fn bad_token(item: &mut Vec<crate::tokenizer::Token, std::alloc::Global>) -> ! {
                log_error!("Bad token at location -> {:?}", item);
            }
        }
    }
}
