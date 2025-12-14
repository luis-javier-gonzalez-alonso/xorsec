mod arguments;
mod composition_functions;
mod original_data_file;
mod xor_binary_file;

use arguments::{Cli, Commands::Merge, Commands::Split};
use clap::Parser;
use composition_functions::{merge_files, split_file};

fn main() {
    let cli = Cli::parse();

    if cli.common.verbose() > 2 {
        println!(
            "magic:{} no-verify:{} verbose:{} progress:{}",
            cli.common.magic_number(),
            cli.common.no_verify(),
            cli.common.verbose(),
            cli.common.progress_bar()
        );
    }

    match &cli.command {
        Merge(args) => {
            if cli.common.verbose() > 1 {
                println!(
                    "merge of files [{:?}] into '{}'",
                    args.files(),
                    args.output()
                );
            }
            merge_files(&cli.common, args);
        }
        Split(args) => {
            if cli.common.verbose() > 1 {
                println!(
                    "split of file '{:?}' into '{}' parts",
                    args.file(),
                    args.parts_count()
                );
            }
            split_file(&cli.common, args);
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
