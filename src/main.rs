// The Main.rs script is just to be used as a staging module, any external function or actions must be handeled
// in an external script and then imported here. This prevents a messy codebase.

use crate::clif::proc_args;

// crates
mod clif;
mod interpreter;
mod logging;
mod parser;
mod state_machine;
mod tokenizer;

fn main() {
    proc_args::main();
}
