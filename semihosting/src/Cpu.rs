pub struct Cpu{
    regs: [u32; 32],
    pc: u32,
    reset: u32,
}

impl Cpu{

    pub fn init(reset_address: u32) -> Cpu{
        return Self {regs: [0b0; 32], pc: reset_address, reset: reset_address};
    }

    pub fn show_cpu(&self){
        for i in 0..8{
            println!("x{:02}  = {:08x}  x{:02}  = {:08x}  x{:02}  = {:08x}  x{:02}  = {:08x}", 4*i, self.regs[4*i], 4*i+1, self.regs[4*i+1], 4*i+2, self.regs[4*i+2], 4*i+3, self.regs[4*i+3]);
        }
    }

    pub fn get_regs_value_at(&self, index: u32) -> Result<u32, String>{
        if index>31 {
            return Err(String::from("index regs out of bound"));
        }
        return Ok(self.regs[index as usize]);
    }

    pub fn set_regs_unsigned_value_at(&mut self, index: u32, value: u32) -> Result<(), String> {
        if index>32 {
            return Err(String::from("index regs out of bound"));
        } else if index != 0 {self.regs[index as usize] = value}
        return Ok(());
    }

    pub fn get_pc(&self) -> u32{
        return self.pc;
    }

    pub fn set_pc(&mut self, value: u32){
        self.pc = value;
    }

    pub fn reset_pc(&mut self){
        self.pc = self.reset;
    }

    pub fn incr_bytes_pc(&mut self){
        self.pc = self.pc + 4;
    }

    pub fn decr_bytes_pc(&mut self) -> Result<(), String>{
        if self.pc < 4 {
            return Err(String::from("PC can't be negativ"));
        }
        self.pc = self.pc - 4;
        return Ok(());
    }
}