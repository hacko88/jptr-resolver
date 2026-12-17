use std::process::ExitCode;

use jptr::json;
use jptr::pointer;

const USAGE: &str = "usage: jptr <document.json> <pointer> [--help]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("jptr: {}", message);
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    if args.iter().any(|arg| arg == "-h" || arg == "--help") {
        println!("{}", USAGE);
        return Ok(());
    }
    if args.len() != 2 {
        return Err(format!("expected a document and a pointer\n{}", USAGE));
    }
    let path = &args[0];
    let text = std::fs::read_to_string(path)
        .map_err(|err| format!("cannot read {}: {}", path, err))?;
    let document = json::parse(&text).map_err(|err| format!("{}: {}", path, err))?;
    let tokens = pointer::parse_pointer(&args[1]).map_err(|err| err.to_string())?;
    let value = pointer::resolve(&document, &tokens).map_err(|err| err.to_string())?;
    println!("{}", json::render(value));
    Ok(())
}
