fn main() {
    let v = vec![20, 40, 60, 80];
    // Fixed: cloning v so the original v remains valid to print in main 
    // after display returns ownership via v2_return
    let v2 = v.clone(); 
    let _v2_return = display(v2);
    println!("In main {:?}", v);
}

fn display(v: Vec<i32>) -> Vec<i32> {
    println!("inside display {:?}", v);
    return v;
}