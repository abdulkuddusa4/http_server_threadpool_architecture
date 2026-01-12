fn fib(n:i64, a:i64, b:i64)->i64{
    if n==0{
        return a; 
    }
    else {
        return fib(n-1, b, a+b);
        
    }
}


use std::io;
use std::io::{Read};

use std::any::type_name;

use std::sync::Arc;
use std::rc::Rc;
fn is_prime(n: i64) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 || n == 3 {
        return true;
    }
    if n % 2 == 0 {
        return false;
    }

    let limit = n.isqrt();
    let mut i = 3;
    while i <= limit {
        if n % i == 0 {
            return false;
        }
        i += 2;
    }
    true
}
use std::io::BufRead;
fn main(){
    let mut input = String::new();
    
    // println!("WATING FOR INPUT");
    io::stdin()
        .lock()
        .read_to_string(&mut input);

    // io::stdin()
    //     .lock()
    //     .read_line(&mut input);
    // io::stdin()
    //     .lock()
    //     .read_line(&mut input);

    // println!("REVIENVDSDD");
    let mut input_iter = input.split_whitespace().into_iter();
    
    let n = input_iter.next().unwrap().parse::<i64>().unwrap();
    for i in 0..n{
        let x = input_iter.next().unwrap().parse::<i64>().unwrap();
        let r = x.isqrt();
        // println!("{x}", );
        if r*r == x && is_prime(r){
            println!("YES");
        }
        else{
            println!("NO");
        }
    }
}