fn main() {
    this_or_that(None);
}

fn this_or_that(val: Option<i32>) {
    let val: Option<i32> = val;
    match val {
        Some(r) => println!("{:?}", r),
        None => println!("None"),
    }
}


fn if_let_match(val: Option<i32>) {
    if let result = val? {
        
    }
}
