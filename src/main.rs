use std::{env, fs, io::{self, Read, Write}};
use structural_english::tree::{analyze, write_tree};
use structural_english::inspection::write_inspection;

const USAGE: &str = "Usage:\n  structural-english \"I can help.\"\n  structural-english --inspect \"I can help.\"\n  structural-english --inspect --file document.txt\n  structural-english --file document.txt\n  structural-english            # read UTF-8 from stdin until EOF";

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args: Vec<String> = env::args().skip(1).collect();
    let inspect = args.first().is_some_and(|arg| arg == "--inspect");
    if inspect { args.remove(0); }
    let source = match args.as_slice() {
        [flag] if flag == "--help" || flag == "-h" => {
            println!("{USAGE}");
            return Ok(());
        }
        [flag, path] if flag == "--file" => fs::read_to_string(path)?,
        [text] if text != "--file" => text.clone(),
        [] => {
            let mut source = String::new();
            io::stdin().read_to_string(&mut source)?;
            source
        }
        _ => return Err(USAGE.into()),
    };
    let root = analyze(&source);
    let mut output = io::BufWriter::new(io::stdout().lock());
    if inspect {
        write_inspection(&root, &source, &mut output)?;
    } else {
        write_tree(&root, &source, &mut output)?;
    }
    output.flush()?;
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
