use std::{env, fs, io::{self, Read, Write}};
use structural_english::{
    inspection::write_inspection,
    model::{Model, DEFAULT_PATH},
    tree::{analyze_with, write_tree},
};

const USAGE: &str = "Usage:
  structural-english [--config FILE] [--inspect] \"I can help.\"
  structural-english [--config FILE] [--inspect] --file document.txt
  structural-english [--config FILE] [--inspect]   # read UTF-8 from stdin until EOF
  cargo run --features gui --bin structural-english-gui";

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut args = args.as_slice();
    let mut inspect = false;
    let mut config = DEFAULT_PATH;
    loop {
        match args {
            [flag, rest @ ..] if flag == "--inspect" => { inspect = true; args = rest; }
            [flag, path, rest @ ..] if flag == "--config" => { config = path; args = rest; }
            [flag, rest @ ..] if flag == "--" => { args = rest; break; }
            [flag, ..] if flag == "--help" || flag == "-h" => { println!("{USAGE}"); return Ok(()); }
            _ => break,
        }
    }
    let source = match args {
        [flag, path] if flag == "--file" => fs::read_to_string(path)?,
        [text] if text != "--file" && text != "--config" => text.clone(),
        [] => {
            let mut source = String::new();
            io::stdin().read_to_string(&mut source)?;
            source
        }
        _ => return Err(USAGE.into()),
    };
    let model = Model::load(config)?;
    let root = analyze_with(&source, &model);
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
