#[allow(unused_imports)]
use std::io::{self, Write};

fn repl() {
    loop{
    print!("$ ");
    io::stdout().flush().unwrap();
    let mut command = String::new();
    io::stdin().read_line( &mut command).unwrap();
    command = command.trim().to_string();

    if command.starts_with("type"){
        
        let str = &command[5..];

        match str{
            "echo" => println!("{} is a shell builtin", str),
            "exit" => println!("{} is a shell builtin", str),
            "type" => println!("{} is a shell builtin", str),
            _ => println!("{}: not found",str)
        }
    }

    else if command.starts_with("echo"){
        println!("{}",&command[5..]);
    }
    else if command == "exit"{
        break;
    }
    else  {
        println!("{}: command not found", command.trim())
    }
    
    
    }
}

fn main() {
    //TODO: Uncomment the code below to pass the first stage
    
    repl();
}//test commit
