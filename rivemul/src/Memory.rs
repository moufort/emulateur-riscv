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

    pub fn write(&mut self, address: u32, value: u8){
        self.memory[address as usize] = value;
    }

    pub fn read(&self, address: u32) -> u8{
        self.memory[address as usize]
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