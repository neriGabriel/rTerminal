use std::env; //Public crate embedded into the rust language

mod listing; //Project mod for listing directories
mod create; //Project mod for creating folders

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() <= 1 {
        println!("Missing valid arguments!");
        std::process::exit(1);
    }

    let command_args = &args[1..];
    check_command_arguments(command_args);
}

fn check_command_arguments(command: &[String]) {
    match command[0].as_str() {
        "-list_dir" => listing::list_dir(&command),
        "-make_dir" => create::create_dir(&command),
        _ => {
            println!("Not a valid command or not implemented yet!");
            std::process::exit(1)
        },
    }
}