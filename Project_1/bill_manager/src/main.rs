use std::io;

struct Bill {
    name: String,
    amount: f64,
}

fn add_bill(bills: &mut Vec<Bill>) {
    println!("Enter Bill name:");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    let name = input.trim().to_string();

    println!("Enter amount:");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    let amount: f64 = input.trim().parse().expect("Please input a valid amount");

    bills.push(Bill { name, amount });
    println!("Bill added successfully!");
}

fn view_bills(bills: &Vec<Bill>) {
    if bills.is_empty() {
        println!("No bills to display.");
    } else {
        println!("Bills:");
        for bill in bills {
            println!("- {}: ${:.2}", bill.name, bill.amount);
        }
    }
}

fn remove_bill(bills: &mut Vec<Bill>) {
    view_bills(&bills);

    println!("Enter bill name to remove:");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    let name = input.trim().to_string();

    bills.retain(|bill| bill.name != name);
    println!("Bill removed successfully!");
}

fn edit_bill(bills: &mut Vec<Bill>) {
    view_bills(&bills);

    println!("Enter the name of the bill to edit (or 'cancel' to go back):");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    let name = input.trim().to_string();

    if name == "cancel" {
        println!("Edit cancelled.");
        return;
    }

    if let Some(bill) = bills.iter_mut().find(|bill| bill.name == name) {
        println!("Enter new amount:");
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read input");
        bill.amount = input.trim().parse().expect("Please input a valid amount");
        println!("Amount updated.");

        println!("Enter new name:");
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read input");
        bill.name = input.trim().to_string();
        println!("Bill name updated.");
    } else {
        println!("Bill not found.");
    }
}

fn main() {
    let mut bills: Vec<Bill> = Vec::new();

    loop {
        println!("\nWelcome to Your Interactive Bill Manager");
        println!("Choose an option below:");
        println!("1. Add bill");
        println!("2. View bills");
        println!("3. Remove bill");
        println!("4. Edit bill");
        println!("5. Exit");

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read input");
        let input = input.trim();

        match input {
            "1" => add_bill(&mut bills),
            "2" => view_bills(&bills),
            "3" => remove_bill(&mut bills),
            "4" => edit_bill(&mut bills),
            "5" => break,
            _   => println!("Invalid option, try again"),
        }
    }
    println!("Goodbye!");
}