use crate::arguments::{CommonArgs, MergeArgs, SplitArgs};
use crate::original_data_file::OriginalDataFile;
use crate::xor_binary_file::XORBinaryFile;
use indicatif::ProgressBar;
use rand::{RngCore, rng};
use std::collections::HashSet;
use uuid::Uuid;

pub(crate) fn split_file(common_args: &CommonArgs, split_args: &SplitArgs) -> Vec<XORBinaryFile> {
    let mut original_data = OriginalDataFile::load(split_args.file());

    let mut parts: Vec<XORBinaryFile> = Vec::new();
    for part_id in generate_part_ids(original_data.file_id(), split_args.parts_count()) {
        parts.push(XORBinaryFile::create(
            format!("{}_{}.xorbin", split_args.file(), part_id).as_str(),
            common_args.magic_number(),
            original_data.file_id().clone(),
            part_id,
            original_data.content_size(),
        ))
    }

    let mut part_buffer: Vec<u8> = vec![0; common_args.buffer_size()];
    let mut xor_buffer: Vec<u8> = vec![0; common_args.buffer_size()];

    // logic to split by chunks original_data.file into parts[*].file
    let progress_bar = match common_args.progress_bar() {
        true => Some(ProgressBar::new(original_data.content_size())),
        false => None,
    };
    loop {
        let bytes_read = original_data.read(&mut xor_buffer);
        if bytes_read == 0 {
            // End of file
            break;
        }

        match &progress_bar {
            Some(bar) => bar.inc(bytes_read as u64),
            None => {}
        }

        for i in 1..split_args.parts_count() as usize {
            rng().fill_bytes(&mut part_buffer[..bytes_read]);
            parts[i].write(&part_buffer[..bytes_read]);
            for j in 0..bytes_read {
                xor_buffer[j] ^= part_buffer[j];
            }
        }
        parts[0].write(&xor_buffer[..bytes_read]);
    }
    match &progress_bar {
        Some(bar) => bar.finish(),
        None => {}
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
        parts.push(XORBinaryFile::load(part_name, common_args.magic_number()));
    }

    validate_part_ids(&parts).expect("failed verification of parts");

    let mut original_data = OriginalDataFile::create(merge_args.output(), parts[0].file_id());

    let mut xor_buffer: Vec<u8> = vec![0; common_args.buffer_size()];
    let mut input_buffer: Vec<u8> = vec![0; common_args.buffer_size()];

    // logic to merge back by chunks all of parts[*].file into original_data.file
    let mut bytes_pending: u64 = parts[0].content_size();
    let mut bytes_read: usize;
    let progress_bar = match common_args.progress_bar() {
        true => Some(ProgressBar::new(bytes_pending)),
        false => None,
    };
    while bytes_pending > 0 {
        if bytes_pending >= common_args.buffer_size() as u64 {
            bytes_read = common_args.buffer_size();
        } else {
            bytes_read = bytes_pending as usize;
        }
        for part in parts.iter_mut() {
            let read = part.read(&mut input_buffer[..bytes_read]);
            if read == 0 {
                panic!("Size smaller than expected");
            }
            for j in 0..bytes_read {
                xor_buffer[j] ^= input_buffer[j];
            }
        }

        original_data.write(&xor_buffer[..bytes_read]);
        xor_buffer.fill(0);
        bytes_pending -= bytes_read as u64;

        match &progress_bar {
            Some(bar) => bar.inc(bytes_read as u64),
            None => {}
        }
    }
    match &progress_bar {
        Some(bar) => bar.finish(),
        None => {}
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

fn validate_part_ids(parts: &Vec<XORBinaryFile>) -> Result<(), &str> {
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
    match merge_ids(part_ids) {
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

fn merge_ids(part_ids: Vec<&Uuid>) -> Option<Uuid> {
    part_ids
        .iter()
        .map(|id| id.as_u128())
        .reduce(|a, b| a ^ b)
        .map(Uuid::from_u128)
}

#[cfg(test)]
mod tests {
    use crate::arguments::{CommonArgs, MergeArgs, SplitArgs};
    use crate::composition_functions::{merge_files, split_file};
    use std::fs::remove_file;

    const FOLDER: &str = "/Users/javi/workspace/sources/learn_rust/XORSec/data";

    const EMPTY_COMMON_ARGS: CommonArgs = CommonArgs::new(String::new(), false, 0, false, 1024);

    // #[test]
    // fn test_check_part_ids() {
    //     let uuid0 = Uuid::from_u128(0);
    //     let uuid1 = Uuid::from_u128(1);
    //     let uuid2 = Uuid::from_u128(2);
    //     let uuid3 = Uuid::from_u128(3);
    //
    //     assert_eq!(check_part_ids(&uuid3, &vec!(uuid1, uuid2)), Ok(()));
    //     assert_eq!(check_part_ids(&uuid0, &vec!(uuid2, uuid2)), Ok(()));
    //     // assert_eq!(check_part_ids(&uuid1, &vec!(uuid2, uuid2)), true);
    // }

    // #[test]
    // fn test_xor_part_ids() {
    //     let uuid0 = Uuid::from_u128(0);
    //     let uuid1 = Uuid::from_u128(1);
    //     let uuid2 = Uuid::from_u128(2);
    //     let uuid3 = Uuid::from_u128(3);
    //
    //     assert_eq!(xor_part_ids(&vec!(uuid1, uuid2)), uuid3);
    //     assert_eq!(xor_part_ids(&vec!(uuid2, uuid2)), uuid0);
    // }

    // #[test]
    // fn test_composition_identity() {
    //     let uuid = Uuid::new_v4();
    //     println!("{:?}", uuid);
    //
    //     let parts = generate_part_ids(&uuid, 5);
    //     println!("{:?}", parts);
    //
    //     let compound = xor_part_ids(&parts);
    //     println!("{:?}", compound);
    //
    //     assert_eq!(parts.len(), 5);
    //     assert_eq!(compound, uuid);
    // }

    // #[test]
    // fn test_composition_single() {
    //     let uuid = Uuid::new_v4();
    //     let parts = generate_part_ids(&uuid, 1);
    //     let compound = xor_part_ids(&parts);
    //
    //     assert_eq!(compound, uuid);
    //     assert_eq!(parts.len(), 1);
    //     assert_eq!(parts[0], uuid);
    // }

    // #[test]
    // fn test_composition_performance() {
    //     let uuid = Uuid::new_v4();
    //
    //     for _ in 0..10000 {
    //         let parts = generate_part_ids(&uuid, 3);
    //         let compound = xor_part_ids(&parts);
    //         assert_eq!(compound, uuid);
    //     }
    // }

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
        let common = CommonArgs::new("XORBin".to_string(), false, 0, false, 1024);
        let merge = MergeArgs::new(
            format!("{FOLDER}/will-not-exist.txt"),
            vec![
                format!("{FOLDER}/failure1_part1.xorbin").to_string(),
                format!("{FOLDER}/failure1_part2.xorbin").to_string(),
            ],
        );

        merge_files(&common, &merge);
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
