use std::io::prelude::*;
use std::io::BufReader;
use std::fs::File;
use std::env;

fn main(){
    let mut byte: u8 = 0b0101_0101;

    byte |= 0b0000_1000; // Set a bit
    println!("0b{:08b}", byte);

    byte &= 0b1111_0111; // Unset a bit
    println!("0b{:08b}", byte);

    byte ^= 0b0000_1000; // Toggle a bit
    println!("0b{:08b}", byte);

    byte &= 0b0000_1111; // Unset a bit
    println!("0b{:08b}", byte);
}
