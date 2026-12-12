pub fn print_buffer(buffer: &[String]) {
    println!("{:#?}", buffer);
}
pub fn insert_line(buffer: &mut Vec<String>, index: usize, line: String) {
    buffer.insert(index, line);
}
pub fn remove_line(buffer: &mut Vec<String>, index: usize) {
    buffer.remove(index);
}
