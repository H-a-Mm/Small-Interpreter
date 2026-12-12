use crate::state_machine::{self, file};

pub enum Method {
    File(state_machine::file::process::FileMetadata),
    Repl,
}

pub enum StateMachine<Method> {
    ProcessMethod(Method),
    None,
}

impl<T> StateMachine<T> {
    pub fn unwrap(self) -> T {
        match self {
            StateMachine::ProcessMethod(val) => val,
            StateMachine::None => crate::logging::throw_error::state_machine::error(),
        }
    }
}

pub fn main() {
    match state_machine::state::StateMachine {
        state_machine::state::StateMachine::None == None => panic!(
            "\nunexpected error with State Machine parsing. \n\nPlease create an issue on GitHub."
        ),
    }
}
