/** programt of find whether a number is
    a palindrome or not written in rust
*/

fn main() {
    let val: u32 = 523;
    let mut temp_val: u32 = val;
    let mut reversed_val: u32 = 0;
    //	let  mut i: u32 = 1;
    println!("Input number to check: {}", val);
    while temp_val > 0 {
        // get the last digit here
        let mut digit: u32 = temp_val % 10;
        //println!("digit: {}", digit);

        reversed_val = 10 * reversed_val + digit;

        temp_val = temp_val / 10; // iterator
                                  //println!("temp_val: {}", temp_val);
    }
    let is_palindrome: bool = reversed_val == val;
    println!(
        "reversed_val : {} is_palindrome: {}",
        reversed_val, is_palindrome
    );
}
