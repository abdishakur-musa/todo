use std::io::{Write, stdin, stdout};
use std::str::FromStr;

#[derive(Debug)]
pub enum Action {
    List = 1,
    Create = 2,
    Update = 3,
    Delete = 4,
    Exit = 5,
}

impl TryFrom<&str> for Action {
    type Error = &'static str;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let result = u8::from_str(value);
        let int = match result {
            Ok(int) => int,
            Err(_) => return Err("invalid argument"),
        };
        Action::try_from(int)
    }
}

impl TryFrom<u8> for Action {
    type Error = &'static str;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Action::List),
            2 => Ok(Action::Create),
            3 => Ok(Action::Update),
            4 => Ok(Action::Delete),
            5 => Ok(Action::Exit),
            _ => Err("invalid command"),
        }
    }
}

impl Action {
    fn print() {
        println!("1. List    => This command is used to list all your tasks");
        println!("2. Create  => This command is used to create a task");
        println!("3. Update  => This command is used to update a task");
        println!("4. Delete  => This command is used to delete a task");
        println!("5. Exit    => This command is used to exit the program")
    }

    pub fn read() -> Option<Self> {
        Self::print();
        print!("Enter command: ");
        if let Err(_) = stdout().flush() {
            println!("could not write to output");
            return None;
        }
        let mut input = String::new();
        if let Err(_) = stdin().read_line(&mut input) {
            println!("could not read user input");
            return None;
        }
        let input = input.trim();
        let action = match Action::try_from(input) {
            Ok(action) => action,
            Err(_) => {
                println!("invalid command");
                return None;
            }
        };
        Some(action)
    }
}
