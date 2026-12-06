use std::{env, fs, io, process::exit};
fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Expected two arguments.");
        exit(1);
    }

    let res = print_files(&args[1]);
    match res {
        Ok(e) => println!("Directory {} has size {}", args[1], e),
        Err(e) => {
            eprintln!("Error occurred: {e}");
            exit(1);
        }
    }
}

fn print_files(filename: &str) -> Result<u64, io::Error> {
    let mut total: u64 = 0;
    for entry in fs::read_dir(filename)? {
        let entry = entry?;
        let meta = entry.metadata()?;

        if meta.is_file() {
            println!(
                "{} has size {} bytes",
                entry.path().to_string_lossy(),
                meta.len()
            );
            total += meta.len();
        } else if meta.is_dir() {
            // symlink or dir?
            let subdir_size = print_files(&entry.path().to_string_lossy())?;
            println!(
                "Directory {} has size {} bytes",
                entry.path().to_string_lossy(),
                subdir_size
            );
            total += subdir_size;
        }
    }

    Ok(total)
}
