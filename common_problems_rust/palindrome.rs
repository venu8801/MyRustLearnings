/** programt of find whether a number is
    a palindrome or not written in rust
*/

fn is_number_palindrome(num: u32) -> bool {
    let mut temp_val: u32 = num;
    let mut reversed_val: u32 = 0;
    //	let  mut i: u32 = 1;
    println!("Input number to check: {}", num);
    while temp_val > 0 {
        // get the last digit here
        let mut digit: u32 = temp_val % 10;
        //println!("digit: {}", digit);
        reversed_val = 10 * reversed_val + digit;
        temp_val = temp_val / 10; // iterator
                                  //println!("temp_val: {}", temp_val);
    }
    let is_palindrome: bool = reversed_val == num;
    println!("reversed_val : {}", reversed_val);
    return is_palindrome;
}

fn main() {
    let val: u32 = 523;
    println!("is palindrome: {}", is_number_palindrome(val));
}
