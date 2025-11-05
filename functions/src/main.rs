fn main() {
    apply_to_jobs(35, "Rust Developer");
    println!("8 is even: {}", is_even(8));
    println!("9 is even: {}", is_even(9));

    println!("{:?}", alphabets("aardvark"));
    println!("{:?}", alphabets("zoology"));
    println!("{:?}", alphabets("zebra"));
}

fn apply_to_jobs(number: i32, title: &str) {
    println!("I'm applying to {} {} jobs", number, title)
}

fn is_even(number: i32) -> bool {
    return number % 2 == 0;
}

fn alphabets(text: &str) -> (bool, bool) {
    return (text.contains('a'), text.contains('z'));
}
