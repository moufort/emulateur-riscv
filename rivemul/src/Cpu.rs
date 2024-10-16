pub struct Cpu{
    regs: [u32; 32],
    pc: u32,
}

impl Cpu{

    pub fn init() -> Cpu{
        return Cpu {regs: [0b0; 32], pc: 0b0};
    }

    pub fn show_cpu(&self){
        for i in 0..7{
            println!("x{:02}  = {:08x}  x{:02}  = {:08x}  x{:02}  = {:08x}  x{:02}  = {:08x}", 4*i, self.regs[4*i], 4*i+1, self.regs[4*i+1], 4*i+2, self.regs[4*i+2], 4*i+3, self.regs[4*i+3]);
        }
    }

    pub fn get_regs_value_at(&self, index: u32) -> u32{
        return self.regs[usize::from_le(index.try_into().unwrap())]
    }

    pub fn set_regs_unsigned_value_at(&self, index: u32, value: u32){
        self.regs[usize::from_le(index.try_into().unwrap())] = value;
    }
    
    pub fn set_regs_unsigned_16_value_at(&self, index: u32, value: u16){
        self.regs[usize::from_le(index.try_into().unwrap())] = value;
    }
    
    pub fn set_regs_unsigned_8_value_at(&self, index: u32, value: u8){
        self.regs[usize::from_le(index.try_into().unwrap())] = value;
    }
    
    pub fn set_regs_signed_value_at(&self, index: u32, value: i32){
        self.regs[usize::from_le(index.try_into().unwrap())] = value;
    }

    pub fn set_regs_signed_16_value_at(&self, index: u32, value: i16){
        self.regs[usize::from_le(index.try_into().unwrap())] = value;
    }

    pub fn set_regs_signed_8_value_at(&self, index: u32, value: i8){
        self.regs[usize::from_le(index.try_into().unwrap())] = value;
    }

    pub fn get_pc(&self) -> u32{
        return self.pc;
    }

    pub fn set_pc(&mut self, value: u32){
        self.pc = value;
    }
}