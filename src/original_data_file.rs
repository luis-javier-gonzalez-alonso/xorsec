use std::fs::File;
use std::io::{Read, Write};
use uuid::Uuid;

#[derive(Debug)]
pub(crate) struct OriginalDataFile {
    file_id: Uuid,
    file: File,
}

impl OriginalDataFile {
    pub(crate) fn create(file_name: &str, file_id: Uuid) -> Self {
        let file = File::create(file_name).expect("failed to create file");
        Self { file_id, file }
    }

    pub(crate) fn load(file_name: &str) -> Self {
        let file = File::open(file_name).expect("failed to pen file");
        Self {
            file_id: Uuid::new_v4(),
            file,
        }
    }

    pub(crate) fn read(&mut self, data: &mut [u8]) -> usize {
        self.file.read(data).expect("failed to read file")
    }

    pub(crate) fn write(&mut self, data: &[u8]) -> () {
        self.file.write(data).expect("failed to write file");
    }

    pub(crate) fn file_id(&self) -> Uuid {
        self.file_id
    }
}
