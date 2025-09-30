use std::str::FromStr;
use std::env;

// computes greatest common divisor of two integers, using euclid's algorithm
fn gcd(mut n: u64, mut m: u64) -> u64 {
    assert!(n != 0 && m != 0);
    while m != 0 {
        if m < n {
            let t = m;
            m = n;
            n = t;
        }
        m = m % n;
    }
    n
}

fn main() {
    let mut numbers = Vec::new();

    // loop through args, skipping the name of the executable
    for arg in env::args().skip(1) {
        // convert the arg into a u64 and add to the vector, or fail
        numbers.push(u64::from_str(&arg)
                    .expect("error parsing argument"));
    }

    // ensure we have 1+ valid numbers to compare
    if numbers.len() == 0 {
        eprintln!("Usage: gcd NUMBER ...");
        std::process::exit(1);
    }

    // grab the first number
    let mut d = numbers[0];
    // loop through the rest
    for m in &numbers[1..] {
        d = gcd(d, *m);
    }

    println!("The greatest common divisor of {:?} is {1}", 
        numbers, d);
}
