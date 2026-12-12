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
    buffer::insert_line(
    &mut buffer,
        1,
        String::from("hello from kern"),
    );
    buffer::remove_line(&mut buffer, 2);
    buffer::print_buffer(&buffer);
    let mut cursor_x: usize = 0;
    let mut cursor_y: usize = 0;
}

