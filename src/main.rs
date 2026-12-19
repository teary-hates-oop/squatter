use std::{
    cmp::Reverse,
    env,
    fs::{self},
    io,
    process::exit,
};

const TOP_COUNT: usize = 20;

struct Entry {
    path: std::path::PathBuf,
    size: u64,
    kind: EntryKind,
}

struct TopLists {
    files: Vec<Entry>,
    dirs: Vec<Entry>,
}

impl TopLists {
    fn add(&mut self, new_entry: Entry) {
        match new_entry.kind {
            EntryKind::File => try_updating(&mut self.files, new_entry),
            EntryKind::Dir => try_updating(&mut self.dirs, new_entry),
        }
    }

    fn new() -> Self {
        let files: Vec<Entry> = vec![];
        let dirs: Vec<Entry> = vec![];

        Self { files, dirs }
    }
}
enum EntryKind {
    File,
    Dir,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Invalid arguments. Expected: {} -- path/to/file", args[0]);
        exit(1);
    }

    let mut lists = TopLists::new();
    let res = scan_dir(&args[1], &mut lists);
    match res {
        Ok(total_size) => {
            if !lists.files.is_empty() {
                print_largest(&mut lists.files, "files", total_size);
            }

            if !lists.dirs.is_empty() {
                print_largest(&mut lists.dirs, "directories", total_size);
            }

            println!("Total size is {}", size_to_unit(total_size).trim_start());
        }
        Err(e) => {
            eprintln!("Error occurred for {}: {e}", args[1]);
            exit(1);
        }
    }
}

fn scan_dir(dir: &str, lists: &mut TopLists) -> Result<u64, io::Error> {
    let mut total: u64 = 0;
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let meta = entry.metadata()?;
        let size: u64;
        let path: std::path::PathBuf = entry.path();
        let kind: EntryKind;
        if meta.is_file() {
            total += meta.len();
            size = meta.len();
            kind = EntryKind::File;
        } else if meta.is_dir() {
            let subdir_size = scan_dir(&path.to_string_lossy(), lists)?;
            total += subdir_size;
            size = subdir_size;
            kind = EntryKind::Dir;
        } else {
            continue;
        }

        let new_entry = Entry { path, size, kind };
        lists.add(new_entry);
    }

    Ok(total)
}

fn try_updating(entries: &mut Vec<Entry>, new_entry: Entry) {
    if entries.len() < TOP_COUNT {
        entries.push(new_entry);
    } else {
        let new_size = new_entry.size;
        let mut smallest: (u64, usize) = (new_size, 0);
        for (idx, existing) in entries.iter().enumerate() {
            if existing.size > new_size {
                continue;
            }

            if existing.size < new_size && existing.size < smallest.0 {
                smallest = (existing.size, idx);
            }
        }
        if smallest.0 != new_size {
            entries[smallest.1] = new_entry;
        }
    }
}

fn print_largest(entries: &mut [Entry], label: &str, total_size: u64) {
    println!("Top {} largest {label}: ", entries.len());
    entries.sort_by_key(|a| Reverse(a.size));
    for (idx, entry) in entries.iter().enumerate() {
        println!(
            "{:>3}. {} {} {}",
            idx + 1,
            size_to_unit(entry.size),
            return_bar(total_size, entry.size),
            entry.path.to_string_lossy()
        );
    }
}

fn return_bar(max_size: u64, curr_size: u64) -> String {
    let umax_size = max_size as u128;
    let ucurr_size = curr_size as u128;
    if max_size == 0 {
        return "░".repeat(TOP_COUNT);
    }

    let mut ufilled = (TOP_COUNT as u128 * ucurr_size) / umax_size;
    if ufilled == 0 && curr_size > 0 {
        ufilled = 1;
    }
    let filled = ufilled as usize;
    let mut new_str = "█".repeat(filled);
    new_str.push_str(&"░".repeat(TOP_COUNT - filled));
    new_str
}

fn size_to_unit(size: u64) -> String {
    if size == 1 {
        return format!("{size:>4}  byte");
    } else if size < 1000 {
        return format!("{size:>4} bytes");
    }

    let mut total = size;
    let mut count = 0;
    while total >= 1000 {
        total /= 1000;
        count += 1;
    }

    let shifted = size / 1000_u64.pow(count - 1);

    let whole = shifted / 1000;
    let dec = shifted % 1000;

    let unit_type = match count {
        1 => "kB",
        2 => "MB",
        3 => "GB",
        4 => "TB",
        5 => "PB",
        6 => "EB",
        _ => unreachable!(),
    };
    let new_string = if dec != 0 {
        format!("{whole:>3}.{dec:03}")
    } else {
        format!("{whole:>7}")
    };

    format!("{new_string} {unit_type}")
}

#[cfg(test)]
mod tests {
    use std::fs::create_dir;

    use super::*;

    fn entry(size: u64) -> Entry {
        Entry {
            path: "x".into(),
            size,
            kind: EntryKind::File,
        }
    }

    #[test]
    fn short_list_grows() {
        let mut list = vec![entry(5), entry(9)];
        try_updating(&mut list, entry(7));
        assert_eq!(list.len(), 3);
    }

    #[test]
    fn test_full_replace() {
        let mut list: Vec<Entry> = (1..=TOP_COUNT as u64).map(entry).collect();
        try_updating(&mut list, entry((TOP_COUNT + 1) as u64));
        assert_eq!(list[0].size, (TOP_COUNT + 1) as u64);
    }

    #[test]
    fn test_full_ignore() {
        let mut list: Vec<Entry> = (1..=TOP_COUNT as u64).map(entry).collect();
        try_updating(&mut list, entry(0));
        for entry in &list {
            assert_ne!(entry.size, 0);
        }
    }

    #[test]
    fn test_tie() {
        let mut list: Vec<Entry> = (1..=TOP_COUNT as u64).map(|_| entry(1)).collect();
        try_updating(
            &mut list,
            Entry {
                path: "y".into(),
                size: 1,
                kind: EntryKind::File,
            },
        );
        for entry in list {
            if entry.size == 1 {
                assert_ne!(entry.path, std::path::PathBuf::from("y"));
            }
        }
    }

    #[test]
    fn test_temp() {
        let temp_pathname = std::env::temp_dir();
        let temp2 = format!("squatter_test_{}", std::process::id());
        let path = &temp_pathname.join(temp2);

        create_dir(path).unwrap();

        let a = path.join("a.txt");
        let b = path.join("b.txt");

        fs::write(a, "Hello!").unwrap();

        fs::write(b, "12345").unwrap();

        let c = path.join("c");

        fs::create_dir_all(&c).unwrap();

        let d = c.join("d.txt");

        fs::write(&d, "some text").unwrap();

        let e = path.join("e");

        fs::create_dir_all(e).unwrap();

        let mut lists = TopLists::new();
        let total = scan_dir(path.to_str().unwrap(), &mut lists).unwrap();
        lists.dirs.sort_by_key(|a| Reverse(a.size));
        lists.files.sort_by_key(|a| Reverse(a.size));
        assert_eq!(total, 20);
        assert_eq!(&lists.dirs[0].path, &c);
        assert_eq!(&lists.files[0].path, &d);

        fs::remove_dir_all(path).unwrap();
    }

    #[test]
    fn test_unit_size() {
        assert_eq!(size_to_unit(0).trim_start(), "0 bytes");
        assert_eq!(size_to_unit(1).trim_start(), "1  byte");
        assert_eq!(size_to_unit(999).trim_start(), "999 bytes");
        assert_eq!(size_to_unit(1000).trim_start(), "1 kB");
        assert_eq!(size_to_unit(123456).trim_start(), "123.456 kB");
        assert_eq!(size_to_unit(u64::MAX).trim_start(), "18.446 EB");
        assert_eq!(size_to_unit(1050).trim_start(), "1.050 kB");
        assert_eq!(size_to_unit(10000000).trim_start(), "10 MB");
        assert_eq!(size_to_unit(5_000_000_000).trim_start(), "5 GB");
        assert_eq!(size_to_unit(5_250_000_000_000).trim_start(), "5.250 TB");
        assert_eq!(size_to_unit(3_000_000_000_000_000).trim_start(), "3 PB");
    }
}
