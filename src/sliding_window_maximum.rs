use std::collections::VecDeque;

fn main() {
    let arr = vec![4, 1, 3, 5, 1, 2, 3, 2, 1, 1, 5];
    let k = 3;
    find_maximum(&arr, k);
}

fn find_maximum(arr: &Vec<i32>, k: usize) {
    let len = arr.len();
    let mut q: VecDeque<usize> = VecDeque::with_capacity(k);
    for i in 0..k {
        while !q.is_empty() && arr.get(*q.back().unwrap()).unwrap() < arr.get(i).unwrap() {
            q.pop_back();
        }
        q.push_back(i);
    }
    for i in k..len {
        println!("{}", arr.get(*q.front().unwrap()).unwrap());
        while !q.is_empty() && *q.front().unwrap() <= (i - k) as usize {
            q.pop_front();
        }
        while !q.is_empty() && arr.get(*q.back().unwrap()).unwrap() < arr.get(i).unwrap() {
            q.pop_back();
        }
        q.push_back(i);
    }
    println!("{}", arr.get(*q.front().unwrap()).unwrap());
}
