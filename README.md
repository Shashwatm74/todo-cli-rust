# Todo CLI Application

A simple command-line todo list manager written in Rust.

## Features

- Add new todos
- List active todos
- Mark todos as completed
- Remove todos
- View completed todo history
- Persistent storage using JSON files

## Installation

1. Make sure you have Rust installed
2. Clone this repository
3. Build the project:

```sh
cargo build --release
```

## Usage

### Add a new todo

```sh
cargo run -- add "Buy groceries"
```

### List all active todos

```sh
cargo run -- list
```

### Mark a todo as done

```sh
cargo run -- done <id>
```

### Remove a todo

```sh
cargo run -- remove <id>
```

### View completed todos history

```sh
cargo run -- history
```

### Using custom storage files

By default, active todos are stored in `todos.json` and completed todos in `done.json`. You can specify custom file paths:

```sh
cargo run -- -p custom-todos.json --done-path custom-done.json <command>
```

## Dependencies

- clap - Command line argument parsing
- serde - Serialization/deserialization
- colored - Terminal text coloring
