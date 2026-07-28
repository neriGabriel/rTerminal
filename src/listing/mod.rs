use std::fs;

pub fn list_dir(command: &[String]) {
    if command.len() < 2 {
        println!("Missing argument for the list_dir command\nTry something like: list_dir . to read the current directory");
        return;
    }
    let path = &command[1];

    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(e) => {
            println!("Error reading {}: {}", path, e);
            return;
        }
    };

    for entry in entries {
        match entry {
            Ok(dir_entry) => println!("{}", dir_entry.file_name().to_string_lossy()),
            Err(e) => println!("Error while reading entry: {}", e),
        }
    }
}