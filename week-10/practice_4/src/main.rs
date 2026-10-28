fn main() {
    let v = vec![15, 25, 35, 45, 55];
    // Fixed: passing v.clone() prevents the vector from being permanently moved,
    // allowing the final println! line to run successfully without an error.
    print_vector(v.clone());
    println!("{}", v[0]);
}

fn print_vector(x: Vec<i32>) {
    println!("Inside print_vector function {:?}", x);
}