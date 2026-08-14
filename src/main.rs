mod tasks;

fn main() {
    let tasks = tasks::Tasks::default();
    tasks.start();
}
