/**
 * program to understand loop labels
 * in rust
 */

/**
 * loop labels help to break or continue specific loop
 * associated with the loop label.
 */

// example
fn main() {
    let mut val: i16 = 0;
    'outer_loop_1: for val in 0..3000 {
        println!("loop labels: {}", val);
        'inner_loop: for j in 0..val {
            println!("Inside inner loop j: {}", j);
            if j == 2499 {
                println!("breaking outer_loop_1");

                break 'outer_loop_1;
            }
        }
    }
}
