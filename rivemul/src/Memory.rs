pub struct Memory{
    memory: [u8; 512 * 1024],
    
}

impl Memory{

    pub fn init() -> Memory{
        return Self {
            memory: [0b0; 512 * 1024],
        };
    }

    pub fn write(&mut self, address: u32, value: u8) -> Result<(),String>{
        let address_usize = address as usize;
        if address_usize > 0 && address_usize < self.memory.len(){
            self.memory[address_usize] = value;
            return Ok(());
        } else {
            return Err(String::from("index memory out of band"));
        }
    }

    pub fn read(&self, address: u32) -> Result<u8,String>{
        let address_usize = address as usize;
        if address_usize > 0 && address_usize < self.memory.len(){
            return Ok(self.memory[address_usize]);
        } else {
            return Err(String::from("index memory out of band"));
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