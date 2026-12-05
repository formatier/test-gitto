use std::io;

//TODO: Security patch here
fn password() -> String {
    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer).unwrap();
    if buffer.trim().is_empty() {
        println!("Password is empty");
    }
    
    buffer.trim().to_string()
}

fn main() {
    println!("Hello, world!");
}
