mod buffer;
fn main() {
    let mut buffer = vec![
        String::from("hello"),
        String::from("this is kern"),
        String::from("written in rust"),
    ];
    buffer.push("my first editor".to_string());
    buffer[1] = String::from("kern is awesome");
    buffer::print_buffer(&buffer);
}

