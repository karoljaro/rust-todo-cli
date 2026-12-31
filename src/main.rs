use rust_todo_cli::{
    Task,
    storage::{self},
};
use std::{
    fmt::Display,
    io::{self, BufRead, Write},
    path::PathBuf,
};

fn read_input(prompt: &str) -> String {
    println!("{prompt}");
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Cannot read input.");

    input.trim().to_string()
}

fn read_id(prompt: &str) -> Option<usize> {
    let raw = read_input(prompt);
    match raw.parse::<usize>() {
        Ok(id) => Some(id),
        Err(_) => {
            println!("ID should be integer number >= 0.");
            None
        }
    }
}

fn clear_terminal() {
    print!("\x1B[2J\x1B[1;1H");
    io::stdout().flush().unwrap();
}

fn select_option() -> String {
    println!("--------- Rust todo app cli!!!! ---------");
    println!(
        "Available options: \n1. Add new task \n2. List all tasks \n3. Remove task by ID \n4. Toogle complete by ID"
    );

    read_input("Select operation (1..4)")
}

fn press_to_continue() {
    print!("Press enter to continue.");
    io::stdout().flush().unwrap();

    io::stdin()
        .lock()
        .read_until(b'\n', &mut Vec::new())
        .unwrap();
}

fn save_and_log<F, T, E, S>(action: F, success_msg: S)
where
    F: FnOnce() -> Result<T, E>,
    E: Display,
    S: AsRef<str>,
{
    match action() {
        Ok(_) => println!("{}", success_msg.as_ref()),
        Err(err) => eprintln!("Something goes wrong with save. Err: {err}"),
    }
}

fn main() {
    let todo_storage = storage::TodoStorage::new(PathBuf::from("/tmp/todolist.json"));

    let mut todo_list = todo_storage.load().unwrap_or_else(|err| {
        eprintln!("Failed to load todo list: {err}");
        std::process::exit(1);
    });

    loop {
        clear_terminal();
        let option = select_option();

        match option.trim() {
            // Add task
            "1" => {
                let task_title = read_input("Add new task: ");
                if task_title.is_empty() {
                    println!("Task title cannot be empty.");
                } else {
                    let id = todo_list.add(task_title);
                    save_and_log(
                        || todo_storage.save(&todo_list),
                        format!("The task has been added (id: {id})."),
                    );
                }
                press_to_continue();
            }
            // List tasks
            "2" => {
                let tasks = todo_list.tasks();

                if tasks.is_empty() {
                    println!("Todo list is empty");
                } else {
                    for task in tasks {
                        let Task {
                            id,
                            title,
                            completed,
                        } = task;
                        println!("{}. {}. Is compted: {}", id, title, completed);
                    }
                }
                press_to_continue();
            }
            // Remove task by id
            "3" => {
                if let Some(task_id) = read_id("Type id of task to remove") {
                    if todo_list.remove_by_id(task_id) {
                        save_and_log(
                            || todo_storage.save(&todo_list),
                            format!("Task {task_id} has been removed."),
                        );
                    } else {
                        println!("Task with ID {task_id} not found.");
                    }
                }
                press_to_continue();
            }
            // Change complete state
            "4" => {
                if let Some(task_id) = read_id("Type id of task to toogle completition: ") {
                    if todo_list.toggle_completed(task_id) {
                        save_and_log(
                            || todo_storage.save(&todo_list),
                            format!("Task {task_id} status has been updated."),
                        );
                    } else {
                        println!("Task with ID {task_id} not found.");
                    }
                }
                press_to_continue();
            }
            _ => {
                println!("Provided option doesn't exist.");
                press_to_continue();
            }
        }
    }
}
