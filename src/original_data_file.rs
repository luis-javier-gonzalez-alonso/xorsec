use crate::composition_functions::BUFFER_SIZE;
use crate::xor_binary_file::XORBinaryFile;
use std::fs::File;
use std::io::{Read, Write};
use uuid::Uuid;

#[derive(Debug)]
pub(crate) struct OriginalDataFile {
    file_id: Uuid,
    file: File,
}

impl OriginalDataFile {
    pub(crate) fn new(file_id: Uuid, file: File) -> Self {
        Self { file_id, file }
    }

    pub(crate) fn create(file_name: &str) -> Self {
        let file = File::create(file_name).expect("failed to create file");
        Self {
            file_id: Uuid::new_v4(),
            file,
        }
    }

    pub(crate) fn load(file_name: &str) -> Self {
        let file = File::create(file_name).expect("failed to create file");
        Self {
            file_id: Uuid::new_v4(),
            file,
        }
    }

    pub(crate) fn write_from(&mut self, data: &mut XORBinaryFile) -> () {
        let reader = data.reader();
        let mut output_buffer: [u8; BUFFER_SIZE] = [0; BUFFER_SIZE];

        loop {
            let count = reader
                .read(&mut output_buffer)
                .expect("failed to read file");
            if count == 0 {
                // End of file
                break;
            }

            self.file
                .write(&output_buffer[..count])
                .expect("failed to write file");
        }
    }

    pub(crate) fn file_id(&self) -> Uuid {
        self.file_id
    }
}
