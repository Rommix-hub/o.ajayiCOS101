struct Laptop {
    brand: String,
    price: u32,
    quantity: u32,
}

impl Laptop {
    fn total_cost(&self) -> u32 {
        self.price * self.quantity
    }
}

fn main() {
    let hp = Laptop { brand: String::from("HP"), price: 650000, quantity: 3 };
    let ibm = Laptop { brand: String::from("IBM"), price: 755000, quantity: 3 };
    let toshiba = Laptop { brand: String::from("Toshiba"), price: 550000, quantity: 3 };
    let dell = Laptop { brand: String::from("Dell"), price: 850000, quantity: 3 };

    let total = hp.total_cost() + ibm.total_cost() + toshiba.total_cost() + dell.total_cost();

    println!("Total cost for 3 laptops from each brand: N{}", total);
}