use std::io;

type Title = String;

struct Task {
    id: usize,
    title: Title,
    completed: bool
}

pub struct TodoList {
    task: Vec<Task>
}

impl TodoList {
    pub fn new() -> Self {
        Self { task: Vec::new() }
    }

    fn add(&mut self, title: Title) {
        let todo_list_length = self.task.len();

        self.task.push(Task {
            id: todo_list_length + 1,
            title,
            completed: false,
        });
    }

    fn removeById(&mut self, task_id: usize) {
        if let Some(task_id) = self.task.iter().position(|value| value.id == task_id ) {
            self.task.swap_remove(task_id);
        }
    }

    fn toogleCompleted(&mut self, task_id: usize) {
        if let Some(task_id) = self.task.iter().position(|value| value.id == task_id ) {
            self.task[task_id].completed.toggle();
        } 
    }

    pub fn available_options(&mut self) {
        println!("--------- Rust todo app cli!!!! ---------");
        println!("Available options: \n1. Add new task \n2. List all tasks \n3. Remove task by ID \n4. Toogle complete by ID");
        println!("Select operation (1..4)");

        let mut option = String::new();

        io::stdin()
            .read_line(&mut option)
            .expect("Nie udało się odczytać wejścia");

        match option.trim() {
            "1" => {
                let mut task_title = String::new();

                println!("Add new task: ");
                io::stdin()
                    .read_line(&mut task_title)
                    .expect("Tast shouldn't be empty");

                self.add(task_title.trim().to_string());
            }
            "2" => {
                for single_task in &self.task {
                    let Task { id, title, completed } = single_task;
                    println!("{}. {} is {}", id, title, completed);
                }
            }
            "3" => {
                let mut task_id = String::new();

                println!("Type id of task to remove: ");
                io::stdin()
                    .read_line(&mut task_id)
                    .expect("Task id to remove cannot be empty");

                match task_id.trim().parse::<usize>() {
                    Ok(parsed_id) => {
                        self.removeById(parsed_id);
                    },
                    Err(_) => println!("Id should be a positive number.")
                }
            }
            "4" => {
                let mut task_id = String::new();

                println!("Type id of task to toogle completition: ");
                io::stdin()
                    .read_line(&mut task_id)
                    .expect("Task id to remove cannot be empty");

                match task_id.trim().parse::<usize>() {
                    Ok(parsed_id) => {
                        self.toogleCompleted(parsed_id);
                    },
                    Err(_) => println!("Id should be a positive number.")
                }
            }
            _ => println!("Provided option doesn't exist.")
        }
    }
}

