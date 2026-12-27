use rust_todo_cli::TodoList;
use std::io::{self, Write};

fn main() {
    print!("\x1B[2J\x1B[1;1H");
    io::stdout().flush().unwrap();

    let mut todo_list = TodoList::new();

    loop {
        todo_list.available_options();
        println!("\n\n-----------------------\n\n");
    }
}
