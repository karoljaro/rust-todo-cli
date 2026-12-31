use serde::{Deserialize, Serialize};

pub mod storage;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Task {
    pub id: usize,
    pub title: String,
    pub completed: bool,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_list_is_empty() {
        let todo_list = TodoList::new();
        assert!(todo_list.tasks().is_empty());
    }

    #[test]
    fn adds_task_with_initial_state() {
        let mut todo_list = TodoList::new();
        let id = todo_list.add(String::from("Nauczyć się Rusta"));

        assert_eq!(id, 1);
        assert_eq!(todo_list.tasks().len(), 1);
        assert_eq!(
            todo_list.tasks()[0],
            Task {
                id: 1,
                title: String::from("Nauczyć się Rusta"),
                completed: false,
            }
        );
    }

    #[test]
    fn increments_id_for_multiple_tasks() {
        let mut todo_list = TodoList::new();
        let id1 = todo_list.add(String::from("Zadanie 1"));
        let id2 = todo_list.add(String::from("Zadanie 2"));

        assert_eq!(id1, 1);
        assert_eq!(id2, 2);
        assert_eq!(todo_list.tasks().len(), 2);
    }

    #[test]
    fn removes_existing_task_by_id() {
        let mut todo_list = TodoList::new();
        let id1 = todo_list.add(String::from("Zadanie 1"));
        let id2 = todo_list.add(String::from("Zadanie 2"));

        let removed = todo_list.remove_by_id(id1);

        assert!(removed);
        assert_eq!(todo_list.tasks().len(), 1);
        assert_eq!(todo_list.tasks()[0].id, id2);
    }

    #[test]
    fn returns_false_when_removing_non_existent_task() {
        let mut todo_list = TodoList::new();
        todo_list.add(String::from("Zadanie 1"));

        let removed = todo_list.remove_by_id(999);

        assert!(!removed);
        assert_eq!(todo_list.tasks().len(), 1);
    }

    #[test]
    fn keeps_incrementing_id_after_removal() {
        let mut todo_list = TodoList::new();
        let id1 = todo_list.add(String::from("Zadanie 1"));
        todo_list.remove_by_id(id1);

        let id2 = todo_list.add(String::from("Zadanie 2"));

        assert_eq!(id2, 2);
    }

    #[test]
    fn toggles_task_completion_status() {
        let mut todo_list = TodoList::new();
        let id = todo_list.add(String::from("Zadanie do wykonania"));

        assert!(todo_list.toggle_completed(id));
        assert!(todo_list.tasks()[0].completed);

        assert!(todo_list.toggle_completed(id));
        assert!(!todo_list.tasks()[0].completed);
    }

    #[test]
    fn returns_false_when_toggling_non_existent_task() {
        let mut todo_list = TodoList::new();
        assert!(!todo_list.toggle_completed(1));
    }

    #[test]
    fn preserves_order_when_removing_task() {
        let mut todo_list = TodoList::new();
        let id1 = todo_list.add(String::from("Zadanie 1"));
        let id2 = todo_list.add(String::from("Zadanie 2"));
        let id3 = todo_list.add(String::from("Zadanie 3"));

        assert!(todo_list.remove_by_id(id1));

        let remaining_ids: Vec<usize> = todo_list.tasks().iter().map(|t| t.id).collect();
        assert_eq!(remaining_ids, vec![id2, id3]);
    }
}
