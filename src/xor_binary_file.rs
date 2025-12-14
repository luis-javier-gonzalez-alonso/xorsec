use std::fs::File;
use std::io::{Read, Write};
use uuid::Uuid;

const DEFAULT_MAGIC_NUMBER: &[u8] = "XORBin".as_bytes();

#[derive(Debug)]
pub(crate) struct XORBinaryFile {
    file_name: String,
    // magic_number: String,
    file_id: Uuid,
    part_id: Uuid,
    // content_size: u64,
    file: File,
}

impl XORBinaryFile {
    pub(crate) fn create(
        file_name: String,
        file_id: Uuid,
        part_id: Uuid,
        // content_size: u64,
    ) -> XORBinaryFile {
        let mut file = File::create(file_name.as_str()).expect("failed to create file");

        Self::write_metadata(file_id, part_id, /*content_size,*/ &mut file);

        XORBinaryFile {
            file_name,
            // magic_number: String::from("XORBin"),
            file_id,
            part_id,
            // content_size,
            file,
        }
    }

    pub(crate) fn load(file_name: String) -> XORBinaryFile {
        let mut file = File::open(file_name.as_str()).expect("failed to open file");
        let (file_id, part_id /*, content_size*/) = Self::read_metadata(&mut file);

        XORBinaryFile {
            file_name,
            // magic_number: String::from("XORBin"),
            file_id,
            part_id,
            // content_size,
            file,
        }
    }

    pub(crate) fn read(&mut self, buffer: &mut [u8]) -> usize {
        self.file.read(buffer).expect("failed to read file")
    }

    pub(crate) fn write(&mut self, buffer: &[u8]) -> () {
        self.file.write(buffer).expect("failed to write file");
    }

    pub(crate) fn file_name(&self) -> &str {
        self.file_name.as_str()
    }

    pub(crate) fn file_id(&self) -> Uuid {
        self.file_id
    }

    pub(crate) fn part_id(&self) -> Uuid {
        self.part_id
    }

    fn write_metadata(file_id: Uuid, part_id: Uuid, /*content_size: u64,*/ file: &mut File) {
        file.write(&DEFAULT_MAGIC_NUMBER)
            .expect("failed to write file");

        file.write(file_id.as_bytes().as_ref())
            .expect("failed to write file");

        file.write(part_id.as_bytes().as_ref())
            .expect("failed to write file");

        // file.write(content_size.to_be_bytes().as_ref())
        //     .expect("failed to write file");
    }

    fn read_metadata(file: &mut File) -> (Uuid, Uuid /*, u64*/) {
        let mut magic_number: [u8; 6] = [0; 6];
        file.read(&mut magic_number).expect("failed to read file");
        if &magic_number != &DEFAULT_MAGIC_NUMBER {
            panic!("invalid magic number");
        }

        let mut file_id: [u8; 16] = [0; 16];
        file.read(&mut file_id).expect("failed to read file");

        let mut part_id: [u8; 16] = [0; 16];
        file.read(&mut part_id).expect("failed to read file");

        // let mut content_size: [u8; 8] = [0; 8];
        // file.read(&mut content_size).expect("failed to read file");

        (
            Uuid::from_slice(&file_id).unwrap(),
            Uuid::from_slice(&part_id).unwrap(),
            // u64::from_be_bytes(content_size),
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::xor_binary_file::XORBinaryFile;
    use uuid::Uuid;

    #[test]
    fn test_metadata() {
        let created = XORBinaryFile::create(
            "/tmp/create-001.xorbin".to_string(),
            Uuid::new_v4(),
            Uuid::new_v4(), /*, 0*/
        );
        let loaded = XORBinaryFile::load("/tmp/create-001.xorbin".to_string());

        println!("{created:?} // {loaded:?}");

        assert_eq!(created.file_id(), loaded.file_id());
        assert_eq!(created.part_id(), loaded.part_id());
    }

    #[test]
    fn test_data() {
        let mut created = XORBinaryFile::create(
            "/tmp/create-002.xorbin".to_string(),
            Uuid::new_v4(),
            Uuid::new_v4(), /*, 5*/
        );
        created.write("hello".as_bytes());

        let mut loaded = XORBinaryFile::load("/tmp/create-002.xorbin".to_string());

        println!("{created:?} // {loaded:?}");

        let mut buffer = [0u8; 1024];
        let count = loaded.read(buffer.as_mut());
        let read = String::from_utf8(buffer[0..count].to_vec()).unwrap();
        println!("read value = {}", read);
        assert_eq!(read, "hello");
    }
}
