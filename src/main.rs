use clap::Parser;
use std::io;
use std::process::ExitCode;

use rs_convert2ascii::Placeholder;

/// Convert Unicode to ASCII with a fallback placeholder.
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Args {
    /// String to use for unknown Unicode characters.
    #[arg(short, long, default_value = rs_convert2ascii::PLACE_HOLDER_DEFAULT)]
    str_for_unknown: String,
}

fn sub() -> Result<(), io::Error> {
    let args = Args::parse();
    let ph = Placeholder(args.str_for_unknown);
    ph.stdin2converted2writer()
}

fn main() -> ExitCode {
    sub().map(|_| ExitCode::SUCCESS).unwrap_or_else(|e| {
        eprintln!("{e}");
        ExitCode::FAILURE
    })
}
