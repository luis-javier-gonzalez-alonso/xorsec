mod composition_functions;
mod original_data_file;
mod xor_binary_file;

use crate::composition_functions::{merge_files, split_file};
use clap::Parser;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::fs::write;
use std::fs::{File, read};
use std::io::{Read, Write};
use std::iter::{Map, Zip};
use std::slice::Iter;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Original file name
    #[arg(short, long)]
    file_name: String,

    /// Number of files to split original into
    #[arg(short, long, default_value_t = 2)]
    parts: u8,

    /// Files to join
    #[arg(short, long, num_args = 0..)]
    merge: Vec<String>,

    //// TODO Binary files magic number (must match for split and merge)
    // #[arg(long, default_value = "XORBin")]
    // magic_number: String,

    //// TODO Verify operation with checksum
    // #[arg(short, long, default_value_t = true)]
    // verify: bool,
}

fn main() {
    let args = Args::parse();

    if !args.merge.is_empty() {
        merge_files(args.file_name.as_str(), args.merge);
        return;
    }

    split_file(args.file_name.as_str(), args.parts);
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    const FOLDER: &str = "/Users/javi/workspace/sources/learn_rust/XORSec/data";

    #[test]
    fn example() {
        let rng = StdRng::from_os_rng();
        let rng2 = StdRng::from_os_rng();

        let original = format!("{FOLDER}/example1.txt");

        // In memory
        let mut buffer: [u8; 100] = [0; 100];

        let mut file = File::open(&original).expect("failed to open file");

        let random_bytes = rng.random_iter::<u8>();

        let read_bytes = file.read(&mut buffer).expect("failed to read file");

        let (a, b): (Vec<u8>, Vec<u8>) = buffer
            .iter()
            .zip(random_bytes.take(read_bytes))
            .map(|(a, b)| (a ^ b, b))
            .unzip();
        println!("a = {:?}", &a);
        println!("b = {:?}", &b);

        let c: Vec<u8> = combine_again(&a, &b).collect();
        println!("c = {:?}", String::from_utf8_lossy(&c));

        // In disk

        let part1 = format!("{FOLDER}/example.out0");
        let part2 = format!("{FOLDER}/example.out1");
        let result = format!("{FOLDER}/result.txt");

        let (x, y): (Vec<u8>, Vec<u8>) = read(original)
            .unwrap()
            .iter()
            .zip(rng2.random_iter::<u8>())
            .map(|(a, b)| (a ^ b, b))
            .unzip();

        write(&part1, x).expect("failed to write to file1");
        write(&part2, y).expect("failed to write to file2");

        let d: Vec<u8> = combine_again(&read(part1).unwrap(), &&read(part2).unwrap()).collect();
        write(&result, &d).expect("failed to write to file2");
        println!("d = {:?}", String::from_utf8_lossy(&d));

        fn combine_again<'a, 'b>(
            a: &'a Vec<u8>,
            b: &'b Vec<u8>,
        ) -> Map<Zip<Iter<'a, u8>, Iter<'b, u8>>, fn((&u8, &u8)) -> u8> {
            a.iter().zip(b.iter()).map(|(a, b)| a ^ b)
        }
    }
}
