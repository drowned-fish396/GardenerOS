#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

const N: usize = 100;

#[unsafe(no_mangle)]
fn main() -> i32 {
    let mut is_composite = [false; N + 1];
    let mut count = 0;
    println!("Primes up to {}:", N);
    for i in 2..=N {
        if !is_composite[i] {
            count += 1;
            println!("{}", i);
            let mut j = i * i;
            while j <= N {
                is_composite[j] = true;
                j += i;
            }
        }
    }
    println!("Total {} primes. Test primes OK!", count);
    0
}

