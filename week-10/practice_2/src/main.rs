fn main() {
    let v = vec![10, 20, 30];
    let v2 = v;
    // Fixed: passing a clone ensures v2 is not invalidated and remains usable in main
    display(v2.clone()); 
    println!("In main {:?}", v2);
}

fn display(v: Vec<i32>) {
    println!("inside display {:?}", v);
}