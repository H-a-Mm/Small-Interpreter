use crate::toknizer::Token;

pub fn undefined_variable(literal: String) -> ! {
    panic!("\n\nUndefined variable: {literal}.\nPlease define {literal} as a variable.\n");
}

pub fn unsupported_operation(literal: Token) -> ! {
    panic!("\n\nYou inputted a unsupported operation: {:?}. \nPlease check you have inputted a supported operation.\n\nIf you believe this was an error, please submit an issue on GitHub.", literal);
}

pub fn unexprected_token(litteral: char) -> ! {
    panic!("\n\nThere is an unexpected charecter or phrase: {:?}. \nMake sure that is official syntax.\n\nIf you believe this was an error, please submit an issue on GitHub.", litteral)
}