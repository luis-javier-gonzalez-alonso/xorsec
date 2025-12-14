mod composition_functions;
mod original_data_file;
mod xor_binary_file;

use crate::composition_functions::{merge_files, split_file};
use clap::ArgAction;
use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(version, about, long_about = None)]
// #[command(propagate_version = true)]
struct Cli {
    //// TODO Binary files magic number (must match for split and merge)
    #[arg(long, default_value = "XORBin")]
    magic_number: String,

    //// TODO Verify operation completion with data checksum
    #[arg(long, action = ArgAction::SetFalse)]
    verify: bool,

    //// TODO Print additional information during processing
    #[arg(short, long, action=ArgAction::Count)]
    verbose: u8,

    //// TODO Show progress bar during processing
    #[arg(long, action)]
    progress_bar: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Adds files to myapp
    Split(SplitArgs),
    Merge(MergeArgs),
}

// Command short description
#[derive(Args, Debug)]
struct SplitArgs {
    /// Number of files to split original into
    #[arg(short, long, default_value_t = 2)]
    parts: u8,

    /// Original file name
    file: String,
}

/// Other command short description
#[derive(Args, Debug)]
struct MergeArgs {
    /// Name of the merged file
    #[arg(short, long, default_value = "merge_output")]
    output: String,
    /// Parts to merge
    files: Vec<String>,
}

fn main() {
    let cli = Cli::parse();

    if cli.verbose > 2 {
        println!(
            "magic:{} verify:{} verbose:{} progress:{}",
            cli.magic_number, cli.verify, cli.verbose, cli.progress_bar
        );
    }

    match &cli.command {
        Commands::Merge(args) => {
            if cli.verbose > 1 {
                println!("merge of files [{:?}] into '{}'", args.files, args.output);
            }
            merge_files(args.output.as_str(), args.files.to_vec());
        }
        Commands::Split(args) => {
            if cli.verbose > 1 {
                println!(
                    "split of file '{:?}' into '{}' parts",
                    args.file, args.parts
                );
            }
            split_file(args.file.as_str(), args.parts);
        }
    }
}

#[cfg(test)]
mod tests {
    const FOLDER: &str = "/Users/javi/workspace/sources/learn_rust/XORSec/data";

    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};
    use std::fs::write;
    use std::fs::{File, read};
    use std::io::Read;
    use std::iter::{Map, Zip};
    use std::slice::Iter;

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
