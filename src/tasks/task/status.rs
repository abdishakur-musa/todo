use std::{
    fmt::{Display, Formatter},
    io::Write,
};

type Result<T, E = &'static str> = std::result::Result<T, E>;

#[derive(Copy, Clone)]
pub enum Status {
    Pending = 0,
    Progress = 1,
    Done = 3,
}

impl Display for Status {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pending => write!(f, "⏳ Pending"),
            Self::Progress => write!(f, "🔄 Progress"),
            Self::Done => write!(f, "✅ Done"),
        }
    }
}

impl Status {
    fn print() {
        use Status::*;
        println!("0. {}Pending  => Set the task status to Pending", Pending);
        println!("1. {}Progress => Set the task status to Progress", Progress);
        println!("2. {}Done     => Set the task status to Done", Done);
    }

    pub fn read() -> Result<Self> {
        Self::print();
        print!("Enter Task Status: ");
        std::io::stdout()
            .flush()
            .map_err(|_| "could not write to output")?;
        let mut input = String::default();
        std::io::stdin()
            .read_line(&mut input)
            .map_err(|_| "Error: Could not read input")?;
        let input = input.trim();
        input.try_into()
    }
}

impl TryFrom<&str> for Status {
    type Error = &'static str;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        value
            .parse::<u8>()
            .map_err(|_| "invalid argument")?
            .try_into()
    }
}

impl TryFrom<u8> for Status {
    type Error = &'static str;
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Pending),
            1 => Ok(Self::Progress),
            2 => Ok(Self::Done),
            _ => Err("invalid status"),
        }
    }
}
