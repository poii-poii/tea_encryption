//use clap::Parser;
//use std::fs::File;
//use std::io::{Read, Write};




fn encrypt(array: &mut [u32; 2], key: &[u32; 4])  {
    let mut v0 = array[0];
    let mut v1 = array[1];
    let k0 = key[0];
    let k1 = key[1];
    let k2 = key[2];
    let k3 = key[3];
    let delta: u32 = 0x9E3779B9;
    let mut sum: u32 = 0;
    
    for x in 0..=32 {
    sum = sum.wrapping_add(delta); 
    
    
    }
    println!("sum = {}", sum);
}


fn main() {
    let mut data = [0x00, 0x01];
    let key = [0x00, 0x01, 0x02, 0x03];
    println!("{:x?} {:x?}", data, key);
    encrypt(&mut data, &key);
    println!("{:x?} {:x?}", &data, &key);
    println!("{:x?} {:x?}", &data, &key);
}
