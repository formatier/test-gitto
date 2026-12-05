use std::io;

fn greeter(msg: &str) {
    println!("Hello: {}", msg);
use std::io;

//TODO: Security patch here
fn password() -> String {
    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer).unwrap();
    let buffer = buffer.trim();
    if buffer.is_empty() {
        println!("Password is empty");
    }
    
    buffer 
}

fn main() {
    let message = "Gornny".to_string();
    greeter(&message);
    greeter(&message);
}
