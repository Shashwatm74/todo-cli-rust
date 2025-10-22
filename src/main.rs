use clap::{Parser, Subcommand};
use colored::*;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Serialize, Deserialize, Debug, Clone)]
struct TodoItem {
    id: u32,
    description: String,
    completed: bool,
}

#[derive(Parser, Debug)]
#[command(
    name = "to-do-app",
)]
struct Cli {
    #[arg(short, long, default_value = "todos.json")]
    path: PathBuf,

    #[arg(long, default_value = "done.json")]
    done_path: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Add { description: String },
    List,
    Remove { id: u32 },
    Done { id: u32 },
    History,
}

fn load_todos(path: &PathBuf) -> Vec<TodoItem> {
    if path.exists() {
        let data = fs::read_to_string(path).expect("Failed to read file");
        serde_json::from_str(&data).unwrap_or_default()
    } else {
        Vec::new()
    }
}

fn save_todos(path: &PathBuf, todos: &Vec<TodoItem>) {
    let data = serde_json::to_string_pretty(todos).expect("Failed to serialize");
    fs::write(path, data).expect("Failed to write file");
}

fn main() {
    let args = Cli::parse();
    let mut todos = load_todos(&args.path);
    let mut done_todos = load_todos(&args.done_path);

    match args.command {
        Commands::Add { description } => {
            let id = todos.len() as u32 + 1;
            todos.push(TodoItem {
                id,
                description,
                completed: false,
            });
            save_todos(&args.path, &todos);
            println!("{}", format!("Added todo #{id}").green());
        }

        Commands::List => {
            if todos.is_empty() {
                println!("{}", "No active todos".yellow());
            } else {
                for todo in &todos {
                    let status = if todo.completed { "done" } else { "pending" };
                    println!(
                        "[{}] {}: {}",
                        status,
                        todo.id.to_string().cyan(),
                        todo.description
                    );
                }
            }
        }

        Commands::Remove { id } => {
            let len_before = todos.len();
            todos.retain(|t| t.id != id);
            if todos.len() < len_before {
                save_todos(&args.path, &todos);
                println!("{}", format!("Removed todo #{id}").red());
            } else {
                println!("{}", format!("Todo #{id} not found").yellow());
            }
        }

        Commands::Done { id } => {
            if let Some(todo) = todos.iter_mut().find(|t| t.id == id) {
                todo.completed = true;
                done_todos.push(todo.clone());
                save_todos(&args.done_path, &done_todos);
                save_todos(&args.path, &todos);
                println!("{}", format!("Todo #{id} marked as done").green());
            } else {
                println!("{}", format!("Todo #{id} not found").yellow());
            }
        }

        Commands::History => {
            if done_todos.is_empty() {
                println!("{}", "No completed todos".yellow());
            } else {
                println!("{}", "Completed Todos".green().bold());
                for todo in &done_todos {
                    println!(
                        "[done] {}: {}",
                        todo.id.to_string().cyan(),
                        todo.description
                    );
                }
            }
        }
    }
}
