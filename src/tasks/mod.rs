use std::io::{Write, stdin, stdout};

use action::Action;
use task::Task;

mod action;
mod task;

// type Result<T, E = &'static str> = std::result::Result<T, E>;

#[derive(Default)]
pub struct Tasks {
    id: u32,
    tasks: Vec<task::Task>,
}

impl Tasks {
    pub fn start(mut self) {
        'state: loop {
            if let Some(action) = Action::read() {
                match action {
                    Action::Create => self.create(),
                    Action::List => self.list(),
                    Action::Update => self.update(),
                    Action::Delete => self.delete(),
                    Action::Exit => break 'state,
                }
            }
        }
    }

    fn create(&mut self) {
        if let Ok(task) = Task::read(self.id + 1) {
            let mut tasks = vec![task];
            let table = tabled::Table::new(&tasks);
            println!("{}", table);
            let task = tasks.remove(0);
            self.tasks.push(task);
            self.id += 1;
        }
    }

    fn list(&self) {
        let table = tabled::Table::new(&self.tasks);
        println!("{}", table);
    }

    fn update(&mut self) {
        let table = tabled::Table::new(&self.tasks);
        println!("{}", table);
        print!("Enter id of the task you want to update: ");
        if let Err(_) = stdout().flush() {
            println!("could not write to output");
            return;
        }
        let mut input = String::default();
        if let Err(_) = stdin().read_line(&mut input) {
            println!("could not read input");
            return;
        }
        let id = match input.trim().parse::<u32>() {
            Ok(id) => id,
            Err(_) => {
                println!("invalid id");
                return;
            }
        };
        for task in &mut self.tasks {
            if task.id == id {
                if let Err(err) = task.update() {
                    println!("{}", err);
                    return;
                }
                let tasks = vec![task.clone()];
                let table = tabled::Table::new(tasks);
                println!("{}", table);
            }
        }
    }

    fn delete(&mut self) {
        let table = tabled::Table::new(&self.tasks);
        println!("{}", table);
        print!("Enter id of the task you want to delete: ");
        if let Err(_) = stdout().flush() {
            println!("could not write to output");
            return;
        }
        let mut input = String::default();
        if let Err(_) = stdin().read_line(&mut input) {
            println!("could not read input");
            return;
        }
        let id = match input.trim().parse::<u32>() {
            Ok(id) => id,
            Err(_) => {
                println!("invalid id");
                return;
            }
        };
        for index in 0..self.tasks.len() {
            if self.tasks[index].id == id {
                self.tasks.remove(index);
                break;
            }
        }
        println!("task deleted successfully")
    }
}
