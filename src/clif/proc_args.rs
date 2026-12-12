use crate::state_machine::state::StateMachine;
use crate::{clif, state_machine};
use clap::{Args, Parser, Subcommand};
use std::io;

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Adds files to myapp
    init,
    build,
    repl,
}

pub fn get_file_path(buf: &mut str) {
    while buf.chars().nth(0).unwrap() != '"' && buf.chars().last().unwrap() != '"' {
        crate::logging::throw_error::state_machine::need_filepath();
        io::stdin().read_line(&mut buf.to_string());
    }
    set_file_path(buf.to_string());
}

fn set_file_path(buf: String) {
    state_machine::file::process::FileMetadata {
        file_path: buf,
        file_contents: String::new(),
    };
}

pub fn main() {
    let cli = Cli::parse();
    let mut buffer = String::new();

    // You can check for the existence of subcommands, and if found use their
    // matches just as you would the top level cmd
    match &cli.command {
        Some(Commands::init) => {
            get_file_path(buffer.as_mut_str());
        }
        Some(Commands::build) => {
            println!("hi")
        }
        Some(Commands::repl) => {}
        None => {
            eprint!("must ")
        }
    }
}
