use std::cmp::max;

fn main() {
    let arr = [-1, -4, -2, -3, -5];
    println!("{}", maxsum_subarray(&arr));
}

fn maxsum_subarray(arr: &[i32]) -> i32 {
    let (mut max_sum, mut curr_sum) = (i32::MIN, 0);
    for &i in arr {
        curr_sum = max(i, curr_sum + i);
        max_sum = max(max_sum, curr_sum);
    }
    max_sum
}
