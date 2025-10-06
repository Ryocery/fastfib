use std::env;
use num_bigint::BigUint;
use num_traits::{One, Zero};

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <number>", args[0]);
        std::process::exit(1);
    }

    let n: usize = args[1].parse().expect("Please provide a valid number");
    let result = fib(n);
    println!("{}", result);
}

fn fib(n: usize) -> BigUint {
    fib_helper(n).0
}

fn fib_helper(n: usize) -> (BigUint, BigUint) {
    if n == 0 {
        return (BigUint::zero(), BigUint::one());
    }

    let (fk, fk1) = fib_helper(n / 2);
    let c = &fk * (&fk1 * 2u32 - &fk);
    let d = &fk * &fk + &fk1 * &fk1;

    if n % 2 == 0 {
        (c, d)
    } else {
        let e = c + &d;
        (d, e)
    }
}