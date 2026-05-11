use std::collections::HashMap;
use std::io::{self, Write};

#[derive(Debug, Clone)]
struct Bill {
    name: String,
    amount: f64,
}

struct BillManager {
    bills: HashMap<String, Bill>,
}

impl BillManager {
    fn new() -> Self {
        Self {
            bills: HashMap::new(),
        }
    }

    fn add_bill(&mut self) {
        let name = prompt("Enter bill name: ");
        if name.is_empty() {
            println!("Bill name cannot be empty.");
            return;
        }
        if self.bills.contains_key(&name) {
            println!("A bill with that name already exists.");
            return;
        }
        match prompt("Enter amount owed: ").parse::<f64>() {
            Ok(amount) if amount >= 0.0 => {
                self.bills.insert(name.clone(), Bill { name, amount });
                println!("Bill added.");
            }
            _ => println!("Invalid amount. Please enter a non-negative number."),
        }
    }

    fn edit_bill(&mut self) {
        if self.bills.is_empty() {
            println!("No bills to edit.");
            return;
        }
        self.view_bills();
        let name = prompt("Enter the name of the bill to edit (or leave blank to cancel): ");
        if name.is_empty() {
            println!("Cancelled.");
            return;
        }
        if !self.bills.contains_key(&name) {
            println!("No bill found with the name '{}'.", name);
            return;
        }
        let new_amount_input = prompt("Enter the new amount (or leave blank to cancel): ");
        if new_amount_input.is_empty() {
            println!("Cancelled.");
            return;
        }
        match new_amount_input.parse::<f64>() {
            Ok(amount) if amount >= 0.0 => {
                if let Some(bill) = self.bills.get_mut(&name) {
                    bill.amount = amount;
                    println!("Bill '{}' updated to Ksh{:.2}.", name, amount);
                }
            }
            _ => println!("Invalid amount. No changes made."),
        }
    }

    fn remove_bill(&mut self) {
        if self.bills.is_empty() {
            println!("No bills to remove.");
            return;
        }
        self.view_bills();
        let name = prompt("Enter the name of the bill to remove (or leave blank to cancel): ");
        if name.is_empty() {
            println!("Cancelled.");
            return;
        }
        match self.bills.remove(&name) {
            Some(_) => println!("Bill '{}' removed.", name),
            None => println!("No bill found with the name '{}'.", name),
        }
    }

    fn view_bills(&self) {
        if self.bills.is_empty() {
            println!("No bills found.");
            return;
        }
        println!("\n{:<30} {}", "Bill Name", "Amount Owed");
        println!("{}", "-".repeat(42));
        let mut entries: Vec<&Bill> = self.bills.values().collect();
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        for bill in entries {
            println!("{:<30} Ksh{:.2}", bill.name, bill.amount);
        }
        println!();
    }
}

fn prompt(message: &str) -> String {
    print!("{}", message);
    io::stdout().flush().expect("Failed to flush stdout");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    input.trim().to_string()
}

fn print_menu() {
    println!("=============================");
    println!("       Bill Manager Menu     ");
    println!("=============================");
    println!("1. Add bill");
    println!("2. View bills");
    println!("3. Remove bill");
    println!("4. Edit bill");
    println!("5. Quit");
    println!("-----------------------------");
}

fn main() {
    let mut manager = BillManager::new();
    loop {
        print_menu();
        let choice = prompt("Enter your choice: ");
        match choice.as_str() {
            "1" => manager.add_bill(),
            "2" => manager.view_bills(),
            "3" => manager.remove_bill(),
            "4" => manager.edit_bill(),
            "5" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid option. Please enter 1–5."),
        }
    }
}
