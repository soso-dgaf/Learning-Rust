fn main() {
    println! ("Hello World");
    
    let result = addition (10, -15);
    println!("{:?}", result);
    
    let result = division (25, 5);
    println! ("{:?}", result);
   
    let result = multiplication (5, 2);
    println!("{:?}", result);
    
    let result = subtraction(6, 4);
    println!("{:?}", result);

    let result = modulo (10, 5);
    println! ("{:?}", result)
}
fn addition (a: i32, b: i32) -> i32 {
a + b
}
fn division (a: i32, b: i32) -> i32 {
    a / b
}
fn multiplication (a: i8, b: i8) -> i8 {
    a * b
}
fn subtraction (a: u8, b: u8) -> u8 {
    a - b
}
fn modulo (a: i32, b: i32) -> i32 {
    a % b
}