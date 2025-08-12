use std::collections::BinaryHeap;

fn main() {
    let arr = [4, 1, 6, 2, 7, 8, 5];
    println!("{}", connect_ropes(&arr));
}

fn connect_ropes(arr: &[i32]) -> i32 {
    let mut heap: BinaryHeap<i32> = BinaryHeap::from(arr.iter().map(|&x| -x).collect::<Vec<_>>());
    let mut ans = 0;
    while heap.len() > 1 {
        let first = heap.pop().unwrap();
        let second = heap.pop().unwrap();
        let total = first + second;
        ans += -total;
        heap.push(total);
    }
    ans
}
