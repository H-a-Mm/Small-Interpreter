// The Main.rs script is just to be used as a staging module, any external function or actions must be handeled
// in an external script and then imported here. This prevents a messy codebase.

// crates
use crate::interpreter::Output;
use clap::Parser;
use std::collections::HashMap;
use std::io::{self, Write};

use file_reading::main as retrieve_file_content;
// modules
mod clif;
mod file_reading;
mod interpreter;
mod logging;
mod parser;
mod tokenizer;

pub const COMMAND_FLAG: Option<bool> = None;

// attributes
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]

// Command Line Arguments Struct
struct Args {
    /// Name of the person to greet
    #[arg(short, long)]
    file: String,

    /// Number of times to greet
    #[arg(short, long, default_value_t = 1)]
    count: u8,
}

fn main() {
    // Contruction variables
    let mut variables = HashMap::new();
    println!("`main()` from file: `main.rs` called successfully");

    if COMMAND_FLAG == Some(false) {
        unreachable!();
        loop {
            print!(">> ");
            io::stdout().flush().unwrap();

            let mut input = String::new();

            // Take user input.
            io::stdin().read_line(&mut input).unwrap();

            if input.trim() == "exit()" {
                std::process::exit(0);
            } else if input.trim() == "exit" {
                println!("exit keyword must be a function -> 'exit()'");
                continue;
            }

            // Retrive tokens from the tokizer
            let mut tokens = tokenizer::tokenize(&input);

            // Parse the given expression
            let parsed = parser::parse_expr(&mut tokens, 1.0);

            // Evaluate parsed expression
            let result = interpreter::eval(parsed, &mut variables);

            // Decode output
            match result {
                Output::Int(n) => println!("{}", n),
                Output::Bool(n) => println!("{}", n),

                _ => {}
            }
        }
    } else if COMMAND_FLAG.unwrap_or_default() == true {
        println!("else if reached for command flag in main.rs");
        clif::proc::main();

        // Retrive tokens from the tokizer
        let mut tokens = tokenizer::tokenize(&file_reading::main());

        // Parse the given expression
        let parsed = parser::parse_expr(&mut tokens, 1.0);

        // Evaluate parsed expression
        let result = interpreter::eval(parsed, &mut variables);

        // Decode output
        match result {
            Output::Int(n) => println!("{}", n),
            Output::Bool(n) => println!("{}", n),

            _ => {}
        }
    }
}
