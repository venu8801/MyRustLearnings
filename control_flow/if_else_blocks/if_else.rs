// basic program to if_else block in rust

fn main() {
    let a: bool = 5 > 10;
    let b: bool = 10 >= 10;

    if a && b {
        println!("both a & b are true");
    } else {
        println!("one or both could be false");
    }
    println!("value of a:{}  and b: {}", a, b);
}
