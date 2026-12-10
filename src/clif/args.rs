use clap::Parser;
use smol::{Unblock, io, net, prelude::*};
use std::fmt;
use std::fs::File;

// PLANS
//
// --run
//
// initial idea is to parse one char at a time
// but most likely do
// easiest and fastest to work on is

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(next_line_help = true)]

struct Cli {
    #[arg(long)]
    file: String,
    // TODO: Eventually refactor this as instead of a flag,
    //  but rather as a command formatted as '../PROGRAM.bpp run "../path/to/file/"'
    // should be able to deferentiate between forward-slash and backward-slash depending on target build.
}

pub fn retrieve_file_path() -> String {
    let cli = Cli::parse();
    return cli.file;
}

async fn main() {
    // RetrieveFileReference(cli);
}

// need to call RetrieveFileReference from file_reading but unable to until main has parsed the arguments
