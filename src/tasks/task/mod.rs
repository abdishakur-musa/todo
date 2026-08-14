use status::Status;
use std::fmt::{Display, Formatter};
use std::io::Write;
use tabled::Tabled;

mod status;

type Result<T, E = &'static str> = std::result::Result<T, E>;

#[derive(Tabled, Clone)]
pub struct Task {
    pub id: u32,
    title: String,
    description: String,
    status: Status,
}

impl Task {
    fn read_title() -> Result<String> {
        print!("Enter Task Title: ");
        std::io::stdout()
            .flush()
            .map_err(|_| "could not write to output")?;
        let mut input = String::default();
        std::io::stdin()
            .read_line(&mut input)
            .map_err(|_| "could not read input")?;
        Ok(input.trim().to_string())
    }

    fn read_description() -> Result<String> {
        print!("Enter Task description: ");
        std::io::stdout()
            .flush()
            .map_err(|_| "could not write to output")?;
        let mut input = String::default();
        std::io::stdin()
            .read_line(&mut input)
            .map_err(|_| "could not read input")?;
        Ok(input.trim().to_string())
    }

    pub fn read(id: u32) -> Result<Self> {
        let title = Self::read_title()?;
        let description = Self::read_description()?;
        let status = Status::Pending;
        Ok(Self {
            id,
            title,
            description,
            status,
        })
    }

    pub fn update(&mut self) -> Result<()> {
        let title = Self::read_title()?;
        if !title.is_empty() {
            self.title = title;
        }
        let description = Self::read_description()?;
        if !description.is_empty() {
            self.description = description
        }
        self.status = Status::read()?;
        Ok(())
    }
}

impl Display for Task {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}   ", self.title)?;
        write!(f, "{}   ", self.description)?;
        writeln!(f, "{}", self.status)
    }
}
