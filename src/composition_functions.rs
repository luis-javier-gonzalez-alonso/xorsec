use crate::arguments::{CommonArgs, MergeArgs, SplitArgs};
use crate::original_data_file::OriginalDataFile;
use crate::xor_binary_file::XORBinaryFile;
use rand::{RngCore, rng};
use std::collections::HashSet;
use uuid::Uuid;

pub(crate) const BUFFER_SIZE: usize = 512 * 1024; // 512KB buffers

pub(crate) fn split_file(common_args: &CommonArgs, split_args: &SplitArgs) -> Vec<XORBinaryFile> {
    let mut original_data = OriginalDataFile::load(split_args.file());
    // let content_size = fs::metadata(original)
    //     .expect("failed to get metadata")
    //     .len();

    let mut parts: Vec<XORBinaryFile> = Vec::new();
    for part_id in generate_part_ids(original_data.file_id(), split_args.parts_count()) {
        parts.push(XORBinaryFile::create(
            format!("{}_{}.xorbin", split_args.file(), part_id).as_str(),
            original_data.file_id().clone(),
            part_id,
            // content_size,
        ))
    }

    let mut input_buffer: [u8; BUFFER_SIZE] = [0; BUFFER_SIZE];
    let mut part_buffers: Vec<[u8; BUFFER_SIZE]> = Vec::new();
    for _ in 0..split_args.parts_count() {
        part_buffers.push([0; BUFFER_SIZE]);
    }

    // logic to split by chunks original_data.file into parts[*].file
    loop {
        let count = original_data.read(&mut input_buffer);
        if count == 0 {
            // End of file
            break;
        }

        let mut xor_buffer: [u8; BUFFER_SIZE] = [0; BUFFER_SIZE];
        for i in 1..split_args.parts_count() as usize {
            rng().fill_bytes(&mut part_buffers[i][0..count]);
            for j in 0..count {
                xor_buffer[j] ^= part_buffers[i][j];
            }
        }

        for j in 0..count {
            input_buffer[j] ^= xor_buffer[j];
        }
        // for (b1, b2) in input_buffer.iter_mut().zip(xor_buffer.iter()).take(count) {
        //     *b1 ^= *b2;
        // }

        parts[0].write(&input_buffer[..count]);
        for i in 1..split_args.parts_count() as usize {
            parts[i].write(&part_buffers[i][..count]);
        }
    }

    parts
}

pub(crate) fn merge_files(common_args: &CommonArgs, merge_args: &MergeArgs) -> OriginalDataFile {
    // TODO adapt this condition to new args
    // if merge_args.files.is_empty() {
    //     panic!("part_names cannot be empty");
    // }

    let mut parts: Vec<XORBinaryFile> = Vec::new();
    for part_name in merge_args.files() {
        parts.push(XORBinaryFile::load(part_name))
    }

    validate_parts(&parts).expect("failed verification of parts");

    let mut original_data = OriginalDataFile::create(merge_args.output(), parts[0].file_id());

    // logic to merge back by chunks all of parts[*].file into original_data.file
    // let mut total_bytes_copied: u64 = 0;
    // while total_bytes_copied < content_size {
    let mut count: usize = usize::MAX;
    loop {
        if count == 0 {
            // End of file
            break;
        }

        let mut xor_buffer: [u8; BUFFER_SIZE] = [0; BUFFER_SIZE];
        let mut input_buffer: [u8; BUFFER_SIZE] = [0; BUFFER_SIZE];
        for part in parts.iter_mut() {
            count = part.read(&mut input_buffer);
            for j in 0..count {
                xor_buffer[j] ^= input_buffer[j];
            }
        }

        original_data.write(&xor_buffer[..count]);
        // total_bytes_copied += count as u64;
    }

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

fn validate_parts(parts: &Vec<XORBinaryFile>) -> Result<(), &str> {
    let file_ids = parts
        .iter()
        .map(|part| part.file_id())
        .fold(HashSet::new(), |mut s, v| {
            s.insert(v);
            s
        });
    if file_ids.len() > 1 {
        return Err("original file is not the same");
    }

    let part_ids: Vec<&Uuid> = parts.iter().map(|part| part.part_id()).collect();
    match xor_part_ids2(part_ids) {
        Some(merged_id) => {
            if file_ids.contains(&merged_id) {
                Ok(())
            } else {
                Err("parts do not add to the original")
            }
        }
        None => Err("invalid parts"),
    }
}

fn xor_part_ids2(part_ids: Vec<&Uuid>) -> Option<Uuid> {
    part_ids
        .iter()
        .map(|id| id.as_u128())
        .reduce(|a, b| a ^ b)
        .map(Uuid::from_u128)
}

fn xor_part_ids(part_ids: &Vec<Uuid>) -> Uuid {
    part_ids
        .iter()
        .map(|id| id.as_u128())
        .reduce(|a, b| a ^ b)
        .map(Uuid::from_u128)
        .expect("xor part ID does not exist")
}

#[cfg(test)]
mod tests {
    use crate::arguments::{CommonArgs, MergeArgs, SplitArgs};
    use crate::composition_functions::{
        check_part_ids, generate_part_ids, merge_files, split_file, xor_part_ids,
    };
    use std::fs::remove_file;
    use uuid::Uuid;

    const FOLDER: &str = "/Users/javi/workspace/sources/learn_rust/XORSec/data";

    const EMPTY_COMMON_ARGS: CommonArgs = CommonArgs::new(String::new(), false, 0, false, 0);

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
        let split = SplitArgs::new(3, format!("{FOLDER}/example1.txt"));
        let parts = split_file(&EMPTY_COMMON_ARGS, &split);

        let part_names: Vec<String> = parts
            .iter()
            .map(|p| p.part_id())
            .map(|id| format!("{FOLDER}/example1.txt_{id}.xorbin"))
            .collect();
        let merge = MergeArgs::new(format!("{FOLDER}/example2.txt"), part_names.clone());
        merge_files(&EMPTY_COMMON_ARGS, &merge);

        for part_name in part_names {
            remove_file(part_name).unwrap();
        }
    }

    #[test]
    #[should_panic(expected = "invalid magic number")]
    fn test_invalid_magic_number() {
        let merge = MergeArgs::new(
            format!("{FOLDER}/will-not-exist.txt"),
            vec![
                format!("{FOLDER}/failure1_part1.xorbin").to_string(),
                format!("{FOLDER}/failure1_part2.xorbin").to_string(),
            ],
        );

        merge_files(&EMPTY_COMMON_ARGS, &merge);
    }

    #[test]
    #[should_panic(expected = "parts do not add to the original")]
    fn test_failed_checksum() {
        let merge = MergeArgs::new(
            format!("{FOLDER}/will-not-exist.txt"),
            vec![format!("{FOLDER}/failure2.xorbin")],
        );

        merge_files(&EMPTY_COMMON_ARGS, &merge);
    }
}
