fn main() {
    struct Coffee {
        name: String,
        price: f64,
        is_hot: bool,
    }

    let mocha = Coffee {
        name: String::from("Mocha"),
        price: 4.99,
        is_hot: true,
    };

    println!(
        "My {} this morning cost {}. It is {} that it was hot.",
        mocha.name, mocha.price, mocha.is_hot
    );

    // Ownership moved from struct to favorite_coffee
    let favorite_coffee = mocha.name;
    println!("{favorite_coffee}");

    // mocha.name not valid, value is moved
    // println!("{}", mocha.name);

    // other fields are valid
    println!("{}", mocha.price);
}
