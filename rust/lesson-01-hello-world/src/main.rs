//Rust version
fn main() {
    let name = "John";
    let mut age = 45;
    let city = "Portland";
    println!("{} is {} and lives in {}.", name, age, city);
    println!("{} has now turned {}", name, age + 1);
    age = 46;
    println!("{} is {} and lives in {}.", name, age, city);
    println!("{} has now turned {}", name, age + 1);
}
