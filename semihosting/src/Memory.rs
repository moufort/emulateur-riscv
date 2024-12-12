pub struct Memory{
    // memory: Vec<u8>,
    memory: [u8; 512 * 1024],
    
}

impl Memory{

    pub fn init(memory_size: u32) -> Memory{
        return Self {
            // memory: Vec::with_capacity((memory_size * 1024) as usize),
            memory: [0b0; 512 * 1024],
        };
    }

    pub fn write(&mut self, address: u32, value: u8){
        match address {
            0x4000004 => print!("{}",value as char),
            0x4000008 => eprint!("{}",value as char),
            _ => self.memory[address as usize] = value,
        }
    }

    pub fn read(&self, address: u32) -> u8{
        match address {
            0x4000004 => return 0,
            0x4000008 => return 0,
            _ => return self.memory[address as usize],
        }
    }

    pub fn get_memory(&self) -> &[u8]{
        return &self.memory;
    }

    pub fn get_mutable_memory(&mut self) -> &mut [u8]{
        return &mut self.memory;
    }

    pub fn get_slice_of_memory(&self, start: u32, end: u32) -> Result<Vec<u8>,String>{
        let start_as_usize = start as usize;
        let end_as_usize = end as usize;

        if start_as_usize > self.memory.len() || end_as_usize > self.memory.len() {
            return Err(String::from("end_of_file"));
        }
        return Ok(self.memory[start_as_usize..end_as_usize].try_into().expect("Slice with incorrect length"));
    }
}