use std::collections::BinaryHeap;

fn main() {
    let vec = vec![100, 4, 1, 6, 3, 7, 2, 8, 9, 0];
    println!("{}", kth_largest_element(&vec, 3));
}

fn kth_largest_element(arr: &Vec<i32>, k: u8) -> i32 {
    let mut heap = BinaryHeap::with_capacity(k as usize);
    for i in 0..k {
        heap.push(-arr[i as usize]);
    }
    for i in (k as usize)..arr.len() {
        if -heap.peek().unwrap() < arr[i] {
            heap.pop();
            heap.push(-arr[i]);
        }
    }
    -heap.peek().unwrap()
}
