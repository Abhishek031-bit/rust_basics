use std::{cmp::min, u32};

fn main() {
    let mut coins = vec![5, 1, 7];
    let amount = 18;
    println!("{}", change(amount, &mut coins));
}

fn change(amount: u64, coins: &mut Vec<u32>) -> u32 {
    coins.sort();
    let mut dp = vec![u32::MAX; (amount + 1) as usize];
    dp[0] = 0;
    for i in 1..=amount {
        for coin in coins.iter() {
            let diff = i as i32 - (*coin) as i32;
            if diff < 0 {
                break;
            }
            dp[i as usize] = min(dp[i as usize], 1 + dp[diff as usize]);
        }
    }
    dp[amount as usize]
}
