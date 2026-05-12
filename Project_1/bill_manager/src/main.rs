use std::io;

struct Bill {        // struct goes at top level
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
    // show existing bills
    view_bills(&bills);
    // ask user for bill name to remove
    println!("Enter the name of the bill to remove:");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    let name = input.trim().to_string();
    // use retain to remove it
    bills.retain(|bill| bill.name != name);
    println!("Bill removed if it existed.");
}

fn main() {
    let mut bills: Vec<Bill> = Vec::new();

    loop {
        println!("Welcome to Your Interactive Bill Manager");
        println!("Choose an option below:");
        println!("1. Add bill");
        println!("2. View bills");
        println!("3. Remove bill");
        println!("4. Exit");

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read input");
        let input = input.trim();

        match input {
            "1" => add_bill(&mut bills),
            "2" => view_bills(&bills),
            "3" => remove_bill(&mut bills),
            "4" => break,
            _   => println!("Invalid option, try again"),
        }
    }
}