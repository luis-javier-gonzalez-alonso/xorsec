use crate::xor_binary_file::XORBinaryFile;
use std::fs::File;
use std::io::copy;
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
        // TODO change with custom read looping to allow for content_size limit
        copy(data.reader(), &mut self.file).expect("failed to write data file");
    }

    pub(crate) fn file_id(&self) -> Uuid {
        self.file_id
    }
}
