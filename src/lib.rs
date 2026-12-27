use std::io;

#[derive(PartialEq)]
struct Task {
    id: usize,
    title: String,
    completed: bool
}

pub struct TodoList {
    tasks: Vec<Task>,
    next_id: usize
}

impl TodoList {
    pub fn new() -> Self {
        Self { 
            tasks: Vec::new(),
            next_id: 1
        }
    }

    pub fn add(&mut self, title: String) -> usize {
        let id = self.next_id;
        self.next_id += 1;

        self.tasks.push(Task {
            id,
            title,
            completed: false,
        });

        id
    }

    pub fn remove_by_id(&mut self, task_id: usize) -> bool {
        if let Some(index) = self.tasks.iter().position(|t| t.id == task_id) {
            self.tasks.remove(index);
            true
        } else {
            false
        }
    }

    pub fn toogle_completed(&mut self, task_id: usize) -> bool {
        if let Some(task) = self.tasks.iter_mut().find(|t| t.id == task_id) {
            task.completed.toggle();
            true
        } else{
            false
        }
    }

    pub fn tasks(&self) -> &[Task] {
        &self.tasks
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
                for single_task in &self.tasks {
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
                        self.remove_by_id(parsed_id);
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
                        self.toogle_completed(parsed_id);
                    },
                    Err(_) => println!("Id should be a positive number.")
                }
            }
            _ => println!("Provided option doesn't exist.")
        }
    }
}

