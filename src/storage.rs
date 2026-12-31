use std::error::Error;
use std::fs::File;
use std::io::{BufReader, BufWriter, ErrorKind, Write};
use std::path::PathBuf;

use crate::TodoList;

pub struct TodoStorage {
    path: PathBuf,
}

impl TodoStorage {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(&self) -> Result<TodoList, Box<dyn Error>> {
        let file = match File::open(&self.path) {
            Ok(file) => file,
            Err(err) if err.kind() == ErrorKind::NotFound => {
                return Ok(TodoList::new());
            }
            Err(err) => return Err(Box::new(err)),
        };

        let reader = BufReader::new(file);

        let list: TodoList = serde_json::from_reader(reader)?;

        Ok(list)
    }

    pub fn save(&self, list: &TodoList) -> Result<(), Box<dyn Error>> {
        let file = File::create(&self.path)?;
        let mut writer = BufWriter::new(file);

        serde_json::to_writer_pretty(&mut writer, list)?;

        writer.flush()?;

        Ok(())
    }
}
