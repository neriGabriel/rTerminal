use std::fs;

pub fn create_dir(command: &[String]) {
    if command.len() < 2 {
        println!("Missing argument for the make_dir command\nTry something like: make_dir my_dir to create my_dir at the current directory");
        return;
    }

    let path = &command[1];

    match fs::create_dir(path) {
        Ok(()) => {
            println!("Dir created successfully!");
        },
        Err(e) => {
            println!("Error while creating dir at {}: {}", path, e);
        }
    }
}