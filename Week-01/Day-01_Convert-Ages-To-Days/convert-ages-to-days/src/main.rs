
fn main() {    
    println!("{}", calc_age(65));
    println!("{}", calc_age(0));
    println!("{}", calc_age(20));
}


fn calc_age(age:i32) -> i32 {
    age * 365
}

