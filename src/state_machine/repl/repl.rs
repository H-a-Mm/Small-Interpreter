use std::collections::HashMap;
use std::io::{self, Write};

fn main() {
    let mut variables = HashMap::new();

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
        let mut tokens = crate::tokenizer::tokenize(&input);

        // Parse the given expression
        let parsed = crate::parser::parse_expr(&mut tokens, 1.0);

        // Evaluate parsed expression
        let result = crate::interpreter::eval(parsed, &mut variables);

        // Decode output
        match result {
            crate::interpreter::Output::Int(n) => println!("{}", n),
            crate::interpreter::Output::Bool(n) => println!("{}", n),

            _ => {}
        }
    }
}
