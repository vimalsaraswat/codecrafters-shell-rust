#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    // TODO: Uncomment the code below to pass the first stage
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();

        match command.trim() {
            "exit" => break,
            cmd => {
                if cmd.starts_with("echo ") {
                    println!("{}", &cmd[5..]);
                } else {
                    println!("{}: command not found", command.trim())
                }
            }
        }

        // println!("{}: command not found", command.trim())
    }
}
