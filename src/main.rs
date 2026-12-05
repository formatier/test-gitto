fn greeter(msg: &str) {
    println!("Hello: {}", msg);
}

fn main() {
    let message = "Gornny".to_string();
    greeter(&message);
    greeter(&message);
}
