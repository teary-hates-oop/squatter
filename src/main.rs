use std::{env, fs, io};
fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    let entries = fs::read_dir(&args[1])?
        .map(|res| res.map(|e| e.path()))
        .collect::<Result<Vec<_>, io::Error>>()?;
    for entry in entries {
        let entry = entry; 
        let path = entry.display();
        let length = fs::metadata(&entry)?.len(); 
        println!("{path} has size {length} bytes"); 
    }   
    Ok(())
}


