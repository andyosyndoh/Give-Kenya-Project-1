# Project 1: Interactive Bill Manager

This repository contains a Rust command-line bill and expenses manager.

The application runs interactively and lets you add, view, remove, and edit bills from a terminal menu.

## Features

- Add a bill with a name and amount owed
- View all saved bills
- Remove an existing bill
- Edit an existing bill
- Cancel remove and edit actions by submitting a blank input

## Project Structure

```text
Project 1/
├── README.md
└── bill_manager/
    ├── Cargo.toml
    └── src/
        └── main.rs
```

## Requirements

- Rust
- Cargo

## Run the Project

From the repository root:

```bash
cd bill_manager
cargo run
```

Or from anywhere:

```bash
cd "/home/andy/GiveKenya/Project 1/bill_manager"
cargo run
```

## Build and Check

```bash
cd bill_manager
cargo check
cargo build
```

## Menu Options

When the program starts, it shows a menu with these actions:

1. Add bill
2. View bills
3. Remove bill
4. Edit bill
5. Quit

## Notes

- Bills are stored in memory while the program is running.
- Data is not persisted to a file or database yet.
- Bills are displayed in alphabetical order by name.