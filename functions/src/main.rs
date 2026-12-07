fn main() {
    println!("Hello, world!");

    // another_function(58);

    let figure = number();
    println!("{}", figure);

    let plus_it = plus_num(20);
    println!("{}", plus_it)

}
fn _another_function(g: i32){
    println!("This is another function");
    println!("The value of g is: {g}");
}
fn number () -> i32{
    80
}
fn plus_num(x: i32) -> i32{
    x + 45
}