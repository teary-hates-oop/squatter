use std::{env, fs, io, process::exit};
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Expected two arguments.");
        exit(1);
    }

    let res = print_files(&args[1]);
    if let Err(e) = res {
        eprintln!("An error occurred for {}: {e}", args[1]);
        exit(1);
    }
}

fn print_files(filename: &String) -> Result<(), io::Error> {
    for entry in fs::read_dir(filename)? {
        let entry = entry?;
        let meta = entry.metadata()?;

        if meta.is_file() {
            println!(
                "{} has size {} bytes",
                entry.path().to_string_lossy(),
                meta.len()
            );
        } else if meta.is_dir() {
            // symlink or dir?
            print_files(&entry.path().to_string_lossy().into_owned())?;
        }
    }

    Ok(())
}
