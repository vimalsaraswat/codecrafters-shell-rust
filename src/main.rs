#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    let valid_commands = ["exit", "type", "echo"];
    // TODO: Uncomment the code below to pass the first stage
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();

        let parts: Vec<&str> = command.trim().split(" ").collect();

        match parts[0] {
            "exit" => break,
            "echo" => println!("{}", parts[1..].join(" ")),
            "type" => {
                if valid_commands.contains(&parts[1]) {
                    println!("{} is a shell builtin", parts[1]);
                } else {
                    println!("{}: not found", parts[1]);
                }
            }
            _ => println!("{}: command not found", command.trim()),
        }

        // println!("{}: command not found", command.trim())
    }
}
