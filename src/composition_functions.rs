use crate::original_data_file::OriginalDataFile;
use crate::xor_binary_file::XORBinaryFile;
use itertools::Itertools;
use rand::{RngCore, rng};
// use std::fs;
use std::fs::File;
use std::io::{BufReader, Read};
use uuid::Uuid;

pub(crate) const BUFFER_SIZE: usize = 512 * 1024; // 512KB buffers

pub(crate) fn split_file(original: &str, parts_count: u8) -> Vec<XORBinaryFile> {
    let file = File::open(original).expect("failed to open file");
    let original_data = OriginalDataFile::new(
        Uuid::new_v4(),
        file.try_clone().expect("failed to clone file"),
    );
    // let content_size = fs::metadata(original)
    //     .expect("failed to get metadata")
    //     .len();

    let mut parts: Vec<XORBinaryFile> = Vec::new();
    for part_id in generate_part_ids(&original_data.file_id(), parts_count) {
        parts.push(XORBinaryFile::create(
            format!("{original}_{part_id}.xorbin").as_ref(),
            original_data.file_id(),
            part_id,
            // content_size,
        ))
    }

    let mut reader = BufReader::new(&file);
    let mut input_buffer: [u8; BUFFER_SIZE] = [0; BUFFER_SIZE];
    let mut part_buffers: Vec<[u8; BUFFER_SIZE]> = Vec::new();
    for _ in 0..parts_count {
        part_buffers.push([0; BUFFER_SIZE]);
    }

    // logic to split by chunks original_data.file into parts[*].file
    loop {
        let count = reader.read(&mut input_buffer).expect("failed to read file");
        if count == 0 {
            // End of file
            break;
        }

        let mut xor_buffer: [u8; BUFFER_SIZE] = [0; BUFFER_SIZE];
        for i in 1..parts_count as usize {
            rng().fill_bytes(&mut part_buffers[i][0..count]);
            for j in 0..count {
                xor_buffer[j] ^= part_buffers[i][j];
            }
        }

        for (b1, b2) in input_buffer.iter_mut().zip(xor_buffer.iter()).take(count) {
            *b1 ^= *b2;
        }

        parts[0].append(&input_buffer[..count]);
        for i in 1..parts_count as usize {
            parts[i].append(&part_buffers[i][..count]);
        }
    }

    parts
}

pub(crate) fn merge_files(original: &str, part_names: Vec<String>) -> OriginalDataFile {
    if part_names.is_empty() {
        panic!("part_names cannot be empty");
    }

    let mut parts: Vec<XORBinaryFile> = Vec::new();

    for part_name in part_names {
        parts.push(XORBinaryFile::load(part_name.as_ref()))
    }

    // This is the aggregation validation:
    // - same original_file
    // - we have all parts
    let file_id = parts.get(0).unwrap().file_id();
    check_part_ids(&file_id, &parts.iter().map(|part| part.part_id()).collect())
        .expect("failed verification of parts");

    let mut original_data = OriginalDataFile::new(
        file_id,
        File::create(original).expect("failed to create file"),
    );

    // logic to merge back by chunks all of parts[*].file into original_data.file
    let option = parts.into_iter().reduce(|a, b| a ^ b);
    original_data.write_from(&mut option.expect("failed to merge parts"));

    original_data
}

fn generate_part_ids(file_id: &Uuid, parts: u8) -> Vec<Uuid> {
    let mut result = Vec::new();
    let mut current = file_id.as_u128();

    for _ in 1..parts {
        let part = rand::random::<u128>();
        current ^= part;
        result.push(Uuid::from_u128(part));
    }
    result.push(Uuid::from_u128(current));

    result
}

fn check_part_ids(file_id: &Uuid, part_ids: &Vec<Uuid>) -> Result<(), String> {
    if xor_part_ids(part_ids).eq(file_id) {
        Ok(())
    } else {
        Err("checksum failed".to_string())
    }
}

fn xor_part_ids(part_ids: &Vec<Uuid>) -> Uuid {
    part_ids
        .iter()
        .map(|id| id.as_u128())
        .reduce(|a, b| a ^ b)
        .map(Uuid::from_u128)
        .expect("part_ids is empty")
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;
    use std::fs::remove_file;

    const FOLDER: &str = "/Users/javi/workspace/sources/learn_rust/XORSec/data";

    #[test]
    fn test_check_part_ids() {
        let uuid0 = Uuid::from_u128(0);
        let uuid1 = Uuid::from_u128(1);
        let uuid2 = Uuid::from_u128(2);
        let uuid3 = Uuid::from_u128(3);

        assert_eq!(check_part_ids(&uuid3, &vec!(uuid1, uuid2)), Ok(()));
        assert_eq!(check_part_ids(&uuid0, &vec!(uuid2, uuid2)), Ok(()));
        // assert_eq!(check_part_ids(&uuid1, &vec!(uuid2, uuid2)), true);
    }

    #[test]
    fn test_xor_part_ids() {
        let uuid0 = Uuid::from_u128(0);
        let uuid1 = Uuid::from_u128(1);
        let uuid2 = Uuid::from_u128(2);
        let uuid3 = Uuid::from_u128(3);

        assert_eq!(xor_part_ids(&vec!(uuid1, uuid2)), uuid3);
        assert_eq!(xor_part_ids(&vec!(uuid2, uuid2)), uuid0);
        // assert_eq!(xor_part_ids(&vec!(uuid2, uuid2)), uuid1);
    }

    #[test]
    fn test_composition_identity() {
        let uuid = Uuid::new_v4();
        println!("{:?}", uuid);

        let parts = generate_part_ids(&uuid, 5);
        println!("{:?}", parts);

        let compound = xor_part_ids(&parts);
        println!("{:?}", compound);

        assert_eq!(parts.len(), 5);
        assert_eq!(compound, uuid);
    }

    #[test]
    fn test_composition_single() {
        let uuid = Uuid::new_v4();
        let parts = generate_part_ids(&uuid, 1);
        let compound = xor_part_ids(&parts);

        assert_eq!(compound, uuid);
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0], uuid);
    }

    #[test]
    fn test_composition_performance() {
        let uuid = Uuid::new_v4();

        for _ in 0..10000 {
            let parts = generate_part_ids(&uuid, 3);
            let compound = xor_part_ids(&parts);
            assert_eq!(compound, uuid);
        }
    }

    #[test]
    fn test_split_and_merge() {
        let parts = split_file(format!("{FOLDER}/example1.txt").as_str(), 3);

        let vec: Vec<String> = parts
            .iter()
            .map(|p| p.part_id())
            .map(|id| format!("{FOLDER}/example1.txt_{id}.xorbin"))
            .collect();
        merge_files(format!("{FOLDER}/example2.txt").as_str(), vec);

        for part in parts {
            let part_id = part.part_id();
            let part_name = format!("{FOLDER}/example1.txt_{part_id}.xorbin");

            // sleep(Duration::from_millis(1000));

            remove_file(part_name).unwrap();
        }
    }

    #[test]
    #[should_panic(expected = "invalid magic number")]
    fn test_invalid_magic_number() {
        merge_files(
            format!("{FOLDER}/will-not-exist.txt").as_str(),
            vec![
                format!("{FOLDER}/failure1_part1.xorbin").to_string(),
                format!("{FOLDER}/failure1_part2.xorbin").to_string(),
            ],
        );
    }

    #[test]
    #[should_panic(expected = "checksum failed")]
    fn test_failed_checksum() {
        merge_files(
            format!("{FOLDER}/will-not-exist.txt").as_str(),
            vec![format!("{FOLDER}/failure2.xorbin").to_string()],
        );
    }
}
