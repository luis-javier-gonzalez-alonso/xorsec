use std::fs::{File, metadata};
use std::io::{Read, Write};
use uuid::Uuid;

#[derive(Debug)]
pub struct OriginalDataFile {
    file_name: String,
    file_id: Uuid,
    content_size: u64,
    file: File,
}

impl OriginalDataFile {
    pub fn create(file_name: &str, file_id: &Uuid) -> Self {
        let file = File::create(file_name).expect("failed to create file");
        Self {
            file_name: file_name.to_string(),
            file_id: file_id.clone(),
            content_size: 0,
            file,
        }
    }

    pub fn load(file_name: &str) -> Self {
        let content_size = metadata(file_name).expect("failed to get metadata").len();
        let file = File::open(file_name).expect("failed to open file");
        Self {
            file_name: file_name.to_string(),
            file_id: Uuid::new_v4(),
            content_size,
            file,
        }
    }

    pub fn read(&mut self, data: &mut [u8]) -> usize {
        self.file.read(data).expect("failed to read file")
    }

    pub fn write(&mut self, data: &[u8]) -> () {
        self.file.write(data).expect("failed to write file");
    }

    pub fn file_name(&self) -> &str {
        &self.file_name
    }

    pub fn file_id(&self) -> &Uuid {
        &self.file_id
    }

    pub fn content_size(&self) -> u64 {
        self.content_size
    }
}
