use std::io::{self, Write};


pub fn ask_string(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    return input.trim().into();
}

pub fn ask_int(prompt: &str) -> i32 {
    loop {
        let input = ask_string(prompt);
        match input.parse::<i32>() {
            Ok(value) => return value,
            Err(_) => println!("Por favor, insira um número válido."),
        }
    }
}

pub fn ask_unsigned_int(prompt: &str) -> u32 {
    loop {
        let input = ask_string(prompt);
        match input.parse::<u32>() {
            Ok(value) => return value,
            Err(_) => println!("Por favor, insira um número válido."),
        }
    }
}
