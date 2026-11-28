/* program to declare variables in rust */
fn main() {
    let x: i32 = 10 * 100;
    let y: f32 = 10.0 * 20.25;
    let z: i32 = 100 / 10;
    println!("{:b} {} {:p}", x, y, &z);
    println!("{}", &y);
}
