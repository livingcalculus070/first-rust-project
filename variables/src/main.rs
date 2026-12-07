fn main() {

    // study why the underscore is before the x on line 4
    let x = 5;
    // the x on line 6, a new variable is created, it's not replaced, but a whole new variable is created
    let x = x + 7;
    {
        let x = x + 2;
        // x defined in line 4 was shadowed by the line 9
        println!("the value of x in the inner scope is: {x}")
    }
   
    println!("the value of x in the global scope is: {x}, it was shadowed");

    // let mut spaces = "   ";
    // spaces = spaces.len();

    let _c = 'd';
    let _b: char = 'g';


// this is a tuple, it is combining values of different types together to form a compund type. Tuple is a compound type! Meanwhile an array invovles combining values of the same data type.
    let tup = (561, 7.9, 6);
// this is destructuring of a tuple
    let (x, y, _z) = tup;

    println!("the value of 5 is: {x}");
    println!("the value of y is: {y}")

}
