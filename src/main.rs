//use clap::Parser;
//use std::fs::File;
//use std::io::{Read, Write};




fn encrypt(array: &mut [u32; 2], key: &[u32; 4])  {
    let mut v0 = array[0];
    let mut v1 = array[1];
    println!("{} {} {}", v0, v1, key[3]);
}


fn main() {
    let mut data = [0x00, 0x01];
    let key = [0x00, 0x01, 0x02, 0x03];
    println!("{:x?} {:x?}", data, key);
    encrypt(&mut data, &key);
    println!("{:x?} {:x?}", data, key);
}
