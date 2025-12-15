use std::fs::File;
use std::io::{Read, Write};
use uuid::Uuid;

const DEFAULT_MAGIC_NUMBER: &[u8] = "XORBin".as_bytes();

#[derive(Debug)]
pub struct XORBinaryFile {
    file_name: String,
    magic_number: String,
    file_id: Uuid,
    part_id: Uuid,
    content_size: u64,
    file: File,
}

impl XORBinaryFile {
    pub fn create(
        file_name: &str,
        magic_number: &str,
        file_id: Uuid,
        part_id: Uuid,
        content_size: u64,
    ) -> XORBinaryFile {
        let mut file = File::create(file_name).expect("failed to create file");

        Self::write_metadata(&mut file, magic_number, file_id, part_id, content_size);

        XORBinaryFile {
            file_name: file_name.to_string(),
            magic_number: magic_number.to_string(),
            file_id,
            part_id,
            content_size,
            file,
        }
    }

    pub fn load(file_name: &str, magic_number: &str) -> XORBinaryFile {
        let mut file = File::open(file_name).expect("failed to open file");
        let (file_id, part_id, content_size) = Self::read_metadata(&mut file, magic_number);

        XORBinaryFile {
            file_name: file_name.to_string(),
            magic_number: magic_number.to_string(),
            file_id,
            part_id,
            content_size,
            file,
        }
    }

    pub fn read(&mut self, buffer: &mut [u8]) -> usize {
        self.file.read(buffer).expect("failed to read file")
    }

    pub fn write(&mut self, buffer: &[u8]) -> () {
        self.file.write(buffer).expect("failed to write file");
    }

    pub fn file_name(&self) -> &str {
        self.file_name.as_str()
    }

    pub fn file_id(&self) -> &Uuid {
        &self.file_id
    }

    pub fn part_id(&self) -> &Uuid {
        &self.part_id
    }

    pub fn content_size(&self) -> u64 {
        self.content_size
    }

    fn write_metadata(
        file: &mut File,
        magic_number: &str,
        file_id: Uuid,
        part_id: Uuid,
        content_size: u64,
    ) {
        file.write(magic_number.as_bytes())
            .expect("failed to write file");

        file.write(file_id.as_bytes().as_ref())
            .expect("failed to write file");

        file.write(part_id.as_bytes().as_ref())
            .expect("failed to write file");

        file.write(content_size.to_be_bytes().as_ref())
            .expect("failed to write file");
    }

    fn read_metadata(file: &mut File, magic_number: &str) -> (Uuid, Uuid, u64) {
        let requested_magic_number = magic_number.to_string();
        let mut read_magic_number: Vec<u8> = vec![0; magic_number.len()];
        file.read(&mut read_magic_number)
            .expect("failed to read file");
        if String::from_utf8(read_magic_number) != Ok(requested_magic_number) {
            panic!("invalid magic number");
        }

        let mut file_id: [u8; 16] = [0; 16];
        file.read(&mut file_id).expect("failed to read file");

        let mut part_id: [u8; 16] = [0; 16];
        file.read(&mut part_id).expect("failed to read file");

        let mut content_size: [u8; 8] = [0; 8];
        file.read(&mut content_size).expect("failed to read file");

        (
            Uuid::from_slice(&file_id).unwrap(),
            Uuid::from_slice(&part_id).unwrap(),
            u64::from_be_bytes(content_size),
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
            "/tmp/create-001.xorbin",
            "XORBin",
            Uuid::new_v4(),
            Uuid::new_v4(),
            0,
        );
        let loaded = XORBinaryFile::load("/tmp/create-001.xorbin", "XORBin");

        println!("{created:?} // {loaded:?}");

        assert_eq!(created.file_id(), loaded.file_id());
        assert_eq!(created.part_id(), loaded.part_id());
    }

    #[test]
    fn test_data() {
        let mut created = XORBinaryFile::create(
            "/tmp/create-002.xorbin",
            "OtherThing",
            Uuid::new_v4(),
            Uuid::new_v4(),
            5,
        );
        created.write("hello".as_bytes());

        let mut loaded = XORBinaryFile::load("/tmp/create-002.xorbin", "OtherThing");

        println!("{created:?} // {loaded:?}");

        let mut buffer = [0u8; 1024];
        let count = loaded.read(&mut buffer);
        let read = String::from_utf8(buffer[0..count].to_vec()).unwrap();
        println!("read value = {}", read);
        assert_eq!(read, "hello");
    }
}
