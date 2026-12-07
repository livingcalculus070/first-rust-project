fn main() {
    println!("Hello, world!");

    // loop{
    //     println!("loop eternally lol!!!");
    // };

    let mut countup = 0;

    let outcome = loop{

        countup += 1;

        if countup == 10{
            break countup * 4;
        };
    };

    println!("the outcome of that loop above is: {outcome}")

}
