fn main() {
    let i32: i32 = 1_337;

    let i16 = i32 as i16;

    let float = 0.123456789;

    println!("{:.3}", float);

    let with_milk = true;
    let with_sugar = true;

    let is_my_type_of_coffee = with_milk && with_sugar;
    let is_acceptable_coffee =
        ((with_milk || with_sugar) && !(with_milk == with_sugar)) || is_my_type_of_coffee;

    println!(
        "is_my_type_of_coffee: {}, is_acceptable_coffee: {}",
        is_my_type_of_coffee, is_acceptable_coffee
    );

    let i8arr: [i8; 4] = [1, 2, 3, 4];

    println!("{:#?}", i8arr);

    let tuple = (i16, float, is_acceptable_coffee, i8arr);

    dbg!(tuple);

    println!("from_arr: {}, from_tuple: {}", i8arr[2], tuple.2);
}
