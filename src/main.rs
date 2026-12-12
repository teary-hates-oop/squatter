use std::{
    cmp::Reverse,
    env,
    fs::{self},
    io,
    process::exit,
};

struct OpenFile {
    path: std::path::PathBuf,
    size: u64,
    ft: EntryType,
}

struct TopLists {
    files: Vec<OpenFile>,
    dirs: Vec<OpenFile>,
}

impl TopLists {
    fn update(&mut self, new_file: OpenFile) {
        match new_file.ft {
            EntryType::File => update_files(&mut self.files, new_file),
            EntryType::Dir => update_files(&mut self.dirs, new_file),
        }
    }
}
enum EntryType {
    File,
    Dir,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Invalid arguments. Expected: {} -- path/to/file", args[0]);
        exit(1);
    }

    let files: Vec<OpenFile> = vec![];
    let dirs: Vec<OpenFile> = vec![];
    let mut lists = TopLists { files, dirs };
    let res = print_files(&args[1], &mut lists);
    match res {
        Ok(e) => {
            println!("Directory {} has size {}", args[1], e);
            if !lists.files.is_empty() {
                print_largest_files(&mut lists.files);
            }

            if lists.dirs.is_empty() {
                exit(0);
            }

            print_largest_files(&mut lists.dirs);
        }
        Err(e) => {
            eprintln!("Error occurred for {}: {e}", args[1]);
            exit(1);
        }
    }
}

fn print_files(filename: &str, lists: &mut TopLists) -> Result<u64, io::Error> {
    let mut total: u64 = 0;
    for entry in fs::read_dir(filename)? {
        let entry = entry?;
        let meta = entry.metadata()?;
        let curr_size: u64;
        let path: std::path::PathBuf = entry.path();
        let ft: EntryType;
        if meta.is_file() {
            println!("{} has size {} bytes", path.to_string_lossy(), meta.len());
            total += meta.len();
            curr_size = meta.len();
            ft = EntryType::File;
        } else if meta.is_dir() {
            let subdir_size = print_files(&path.to_string_lossy(), lists)?;
            println!(
                "Directory {} has size {} bytes",
                path.to_string_lossy(),
                subdir_size
            );
            total += subdir_size;
            curr_size = subdir_size;
            ft = EntryType::Dir;
        } else {
            continue;
        }

        let new_file = OpenFile {
            path,
            size: curr_size,
            ft,
        };
        lists.update(new_file);
    }

    Ok(total)
}

fn update_files(files: &mut Vec<OpenFile>, new_file: OpenFile) {
    if files.len() < 20 {
        files.push(new_file);
    } else {
        // has 20
        let curr_size = new_file.size;
        let mut one_below: (u64, usize) = (curr_size, 0);
        for (idx, curr_file) in files.iter().enumerate() {
            if curr_file.size > curr_size {
                continue;
            }

            if curr_file.size < curr_size && curr_file.size < one_below.0 {
                one_below = (curr_file.size, idx);
            }
        }
        if one_below.0 != curr_size {
            files[one_below.1] = new_file;
        }
    }
}

fn print_largest_files(files: &mut [OpenFile]) {
    println!("Top {} largest files: ", files.len());
    files.sort_by_key(|a| Reverse(a.size));
    let largest_len = files
        .iter()
        .map(|s| s.path.as_os_str().len())
        .max()
        .unwrap_or(0);
    for (idx, curr_file) in files.iter().enumerate() {
        println!(
            "{:>3}. {:<largest_len$} with {} bytes",
            idx + 1,
            curr_file.path.to_string_lossy(),
            curr_file.size
        );
    }
}
