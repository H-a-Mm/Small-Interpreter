//  START OF PROGRAM SPECIFICATION

/*  DEFINITIONS
 *
 * TOKENIZE:
 * — to divide a series of characters (= letters, numbers, or other marks or signs used in writing or printing)
 * into separate tokens (= units) that have a meaning:
 * The stream of characters in a natural language text must be tokenized (broken up into distinct meaningful units)
 * before any language processing can happen.
 *
 * ——————
 *
 */

//

/* when program is called: "./BPP",
 * take in a file as a method of input
 *  1. Parse command argument(s) as the file it must read
 *  2. Currently, the way we tokenize is by taking User Input via the CLI and ....
 *
 * quick pad:
 * take CLA,
 * IF CLA < 1
 * -> INVOKE "BPP" REPL (READ-EVAL-PRINT LOOP)
 * ELSE IF CLA >= 1 && CLA[1] IS TYPE OF PROGRAMMING FILE
 * -> TOKENIZE, PARSE, AND INTERPRET.
 *  pass it through the tokenizer

*/

/* REFERENCES:
 * [index] Author(s) of reference entry, "Title of reference entry,"
 * in Title of Book, Edition ed., Editor(s), Ed(s).,
 * City of publication, U.S. State Code only, Country: Abbrev. Publisher, Year of publication, ch. chapter number, sec. section number, pp. page range.
 * Accessed: Abbrev. Month. Date, Year. [Online]. Available: URL
 */

// END OF PROGRAM SPECIFICATION

use crate::clif;

use smol::{Unblock, io, net, prelude::*};
use std::fs::File;
use std::io::{BufReader, Read};

pub struct Fl {
    pub file_path: String,
    pub file_contents: String,
}

fn print_contents(fl: Fl) {
    println!("file path: {:?}", fl.file_path);
    let mut data = String::new();
    let f = File::open(fl.file_path).expect("Should be able to open `{FilePath}`");
    let mut br = BufReader::new(f);
    br.read_to_string(&mut data)
        .expect("Should be able to read to string");
    println!("data: {}", data);
}

pub fn process_data(mut fl: Fl) -> String {
    let mut data = String::new();
    let f = File::open(fl.file_path).expect("Should be able to open `{FilePath}`");
    let mut br = BufReader::new(f);
    br.read_to_string(&mut data)
        .expect("Should be able to read to string");
    return data;
}

pub fn main() -> String {
    // figure out how to access variable cli that has been instantiated in arg::main(), need value of field from arg::cli.f
    let mut fl = Fl {
        file_path: String::from(""),
        file_contents: String::from(""),
    };
    return process_data(fl);

    // check later if making a variable to store the result of fl.file_path is less expensive
    // than continously calling fl.file_path each time needed to access the data in the field.
}
