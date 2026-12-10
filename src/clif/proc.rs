use clap::{Args, Parser, Subcommand};

use std::io;

use crate::COMMAND_FLAG;
use crate::clif;
use crate::file_reading::Fl;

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
}
/*
#[derive(Args)]
struct AddArgs {
    name: Option<String>,
}
*/

pub fn get_file_path(buf: &mut str) {
    while buf.chars().nth(0).unwrap() != '"' && buf.chars().last().unwrap() != '"' {
        eprintln!(
            "must start the filepath with a double qoute and end with a double qoute.\n example: \"/src/foo.bpp\
            "
        );
        io::stdin().read_line(&mut buf.to_string());
    }
    set_file_path(buf.to_string());
}

fn set_file_path(buf: String) {
    let fl = Fl {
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
            clif::misc::command_flag::set_true(&COMMAND_FLAG);
        }
        Some(Commands::build) => {
            clif::misc::command_flag::set_true(&COMMAND_FLAG);
            println!("hi")
        }
        None => unreachable!(),
    }
}
