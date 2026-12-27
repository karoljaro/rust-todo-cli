#[derive(PartialEq)]
pub struct Task {
    pub id: usize,
    pub title: String,
    pub completed: bool,
}

pub struct TodoList {
    tasks: Vec<Task>,
    next_id: usize,
}

impl TodoList {
    pub fn new() -> Self {
        Self {
            tasks: Vec::new(),
            next_id: 1,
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

    pub fn toggle_completed(&mut self, task_id: usize) -> bool {
        if let Some(task) = self.tasks.iter_mut().find(|t| t.id == task_id) {
            task.completed.toggle();
            true
        } else {
            false
        }
    }

    pub fn tasks(&self) -> &[Task] {
        &self.tasks
    }
}
