use std::cmp::min;
use std::fs::File;
use std::io::{Read, Write};
use std::ops::BitXor;
use uuid::Uuid;

const MAGIC_NUMBER: &[u8] = "XORBin".as_bytes();

#[derive(Debug)]
pub(crate) struct XORBinaryFile {
    file_id: Uuid,
    part_id: Uuid,
    // content_size: u64,
    file: File,
}

impl XORBinaryFile {
    pub(crate) fn create(
        file_name: &str,
        file_id: Uuid,
        part_id: Uuid,
        // content_size: u64,
    ) -> XORBinaryFile {
        let mut file = File::create(file_name).expect("failed to create file");

        Self::write_metadata(file_id, part_id, /*content_size,*/ &mut file);

        XORBinaryFile {
            file_id,
            part_id,
            // content_size,
            file,
        }
    }

    pub(crate) fn load(file_name: &str) -> XORBinaryFile {
        let mut file = File::open(file_name).expect("failed to open file");
        let (file_id, part_id/*, content_size*/) = Self::read_metadata(&mut file);

        XORBinaryFile {
            file_id,
            part_id,
            // content_size,
            file,
        }
    }

    pub(crate) fn file_id(&self) -> Uuid {
        self.file_id
    }
    pub(crate) fn part_id(&self) -> Uuid {
        self.part_id
    }

    pub(crate) fn reader(&mut self) -> &mut File {
        &mut self.file
    }

    pub(crate) fn append(&mut self, data: &[u8]) -> () {
        self.file.write(data).expect("failed to write file");
    }

    fn write_metadata(file_id: Uuid, part_id: Uuid, /*content_type: u64,*/ file: &mut File) {
        file.write(&MAGIC_NUMBER).expect("failed to write file");

        file.write(file_id.as_bytes().as_ref())
            .expect("failed to write file");

        file.write(part_id.as_bytes().as_ref())
            .expect("failed to write file");

        // file.write(content_type.to_be_bytes().as_ref())
        //     .expect("failed to write file");
    }

    fn read_metadata(file: &mut File) -> (Uuid, Uuid/*, u64*/) {
        let mut magic_number: [u8; 6] = [0; 6];
        file.read(&mut magic_number).expect("failed to read file");
        if &magic_number != &MAGIC_NUMBER {
            panic!("invalid magic number");
        }

        let mut file_id: [u8; 16] = [0; 16];
        file.read(&mut file_id).expect("failed to read file");

        let mut part_id: [u8; 16] = [0; 16];
        file.read(&mut part_id).expect("failed to read file");

        let mut content_size: [u8; 8] = [0; 8];
        // file.read(&mut content_size).expect("failed to read file");

        (
            Uuid::from_slice(&file_id).unwrap(),
            Uuid::from_slice(&part_id).unwrap(),
            // u64::from_be_bytes(content_size),
        )
    }
}

impl BitXor for XORBinaryFile {
    type Output = Self;

    // rhs is the "right-hand side" of the expression `a ^ b`
    fn bitxor(mut self, mut rhs: Self) -> Self {
        if self.file_id != rhs.file_id {
            panic!("attempted to merge parts of different files");
        }
        // if self.content_size != rhs.content_size {
        //     panic!("attempted to merge parts of different size");
        // }

        let temp_part_id = Uuid::from_u128(&self.part_id.as_u128() ^ rhs.part_id.as_u128());
        let temp_file_name = format!("/tmp/temp_{temp_part_id}.xorbin");

        const BUFFER_SIZE: usize = 1024;
        let mut total_bytes_copied: u64 = 0;
        let mut buffer_a: [u8; BUFFER_SIZE] = [0; BUFFER_SIZE];
        let mut buffer_b: [u8; BUFFER_SIZE] = [0; BUFFER_SIZE];

        {
            // Write headers
            let mut current = Self::create(
                temp_file_name.as_str(),
                self.file_id,
                temp_part_id,
                // self.content_size,
            );

            // Write content
            // while total_bytes_copied < self.content_size {
            loop {
                // let count = min(self.content_size - total_bytes_copied, BUFFER_SIZE as u64) as usize;
                let count = self
                    .file
                    // .read(&mut buffer_a[..count])
                    .read(&mut buffer_a)
                    .expect("failed to read file");
                if count == 0 {
                    break;
                }
                rhs.file
                    // .read(&mut buffer_b[..count])
                    .read(&mut buffer_b)
                    .expect("failed to read file");

                for (b1, b2) in buffer_a.iter_mut().zip(buffer_b.iter()).take(count) {
                    *b1 ^= *b2;
                }

                current.append(&buffer_a[0..count]);
                total_bytes_copied += count as u64;
            }

            // Write checksum
            // TODO checksum as XOR of checksums?
        }

        Self::load(temp_file_name.as_str())
    }
}

#[cfg(test)]
mod tests {
    use crate::xor_binary_file::XORBinaryFile;
    use std::io::Read;
    use uuid::Uuid;

    #[test]
    fn test_metadata() {
        let created =
            XORBinaryFile::create("/tmp/create-001.xorbin", Uuid::new_v4(), Uuid::new_v4()/*, 0*/);
        let loaded = XORBinaryFile::load("/tmp/create-001.xorbin");

        println!("{created:?} // {loaded:?}");

        assert_eq!(created.file_id(), loaded.file_id());
        assert_eq!(created.part_id(), loaded.part_id());
    }

    #[test]
    fn test_data() {
        let mut created =
            XORBinaryFile::create("/tmp/create-002.xorbin", Uuid::new_v4(), Uuid::new_v4()/*, 5*/);
        created.append("hello".as_bytes());

        let mut loaded = XORBinaryFile::load("/tmp/create-002.xorbin");

        println!("{created:?} // {loaded:?}");

        let mut buffer = [0u8; 1024];
        let count = loaded
            .reader()
            .read(buffer.as_mut())
            .expect("failed to read file");
        let read = String::from_utf8(buffer[0..count].to_vec()).unwrap();
        println!("read value = {}", read);
        assert_eq!(read, "hello");
    }
}
