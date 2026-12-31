#[allow(unused_imports)]
use std::io::{self, Write};

fn repl() {
    loop{
    print!("$ ");
    let mut command = String::new();
    io::stdin().read_line( &mut command).unwrap();

    println!("{}: command not found", command.trim())
    }
}

fn main() {
    //TODO: Uncomment the code below to pass the first stage
    io::stdout().flush().unwrap();
    repl();
}//test commit
