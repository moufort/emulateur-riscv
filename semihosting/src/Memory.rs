use std::io::Read;

pub struct Memory{
    // memory: [u8; 512 * 1024],
    memory: Vec<u8>,
}

impl Memory{

    pub fn init(memory_size: u32) -> Memory{
        return Self {
            memory: vec![0; (memory_size * 1024) as usize],
        };
    }

    pub fn write(&mut self, address: u32, value: u8) -> Result<(),String>{
        match address {
            0x4000004 => print!("{}",value as char),
            0x4000008 => eprint!("{}",value as char),
            _ => {
                if address > self.capacity() as u32 {
                    return Err(String::from("try to access addres out of memory"));
                }else {
                    self.memory[address as usize] = value;
                }
            }
        }
        return Ok(());
    }

    pub fn read(&self, address: u32) -> Result<u8,String>{
        let result = match address {
            0x4000004 => 0,
            0x4000008 => 0,
            0x40000000 => {
                let input: Option<u32> = std::io::stdin()
                    .bytes() 
                    .next()
                    .and_then(|result| result.ok())
                    .map(|byte| byte as u32);
                match input {
                    Some(response) => return Ok((response & 0xFF) as u8),
                    None =>  return Err(String::from("Input character not found")),
                };
                return Ok(0)
            },
            _ => {
                if address > self.capacity() as u32 {
                    return Err(String::from("try to access addres out of memory"));
                }else {
                    return Ok(self.memory[address as usize]);
                }
            }
        };
        return Ok(result);
    }

    pub fn len(&self) -> usize{
        return self.memory.len();
    }

    pub fn capacity(&self) -> usize{
        return self.memory.capacity();
    }

    pub fn get_slice_of_memory(&self, start: u32, end: u32) -> Result<Vec<u8>,String>{
        let start_as_usize = start as usize;
        let end_as_usize = end as usize;

        if start_as_usize > self.len() || end_as_usize > self.len() {
            return Err(String::from("out of file"));
        }
        return Ok(self.memory[start_as_usize..end_as_usize].try_into().expect("Slice with incorrect length"));
    }

    pub fn set_slice_of_memory(&mut self, start: u32, end: u32, other: &[u8]) -> Result<(),String> {
        let start_as_usize = start as usize;
        let end_as_usize = end as usize;

        if start_as_usize > self.len() || end_as_usize > self.len() {
            return Err(String::from("out of file"));
        }

        self.memory[start_as_usize..end_as_usize].copy_from_slice(&other[..other.len()]);
        return Ok(());
    }
}