pub struct Cpu{
    regs: [u32; 32],
    pc: u32,
}

impl Cpu{

    pub fn init() -> Cpu{
        return Self {regs: [0b0; 32], pc: 0};
    }

    pub fn show_cpu(&self){
        for i in 0..7{
            println!("x{:02}  = {:08x}  x{:02}  = {:08x}  x{:02}  = {:08x}  x{:02}  = {:08x}", 4*i, self.regs[4*i], 4*i+1, self.regs[4*i+1], 4*i+2, self.regs[4*i+2], 4*i+3, self.regs[4*i+3]);
        }
    }

    pub fn get_regs_value_at(&self, index: u32) -> u32{
        if index<0 || index>32 {
            return self.regs[usize::from_le(0)];
            //  A MODIFIER CAR C'EST PAS BON, J'ÉVITE JUSTE LE PROBLÈME
        }
        return self.regs[usize::from_le(index.try_into().unwrap())]
    }

    pub fn set_regs_unsigned_value_at(&mut self, index: u32, value: u32) -> Result<(), String> {
        if index == 0 {Ok(())}
        else{
            match usize::try_from(index){
                Ok(usize_format_index) => {self.regs[usize_format_index] = value; Ok(())},// Si erreur dans arrangement des bytes, essayer avec to_be_bytes
                Err(_e) => Err(String::from("error")),
            }
        }
    }
    
    pub fn set_regs_unsigned_16_value_at(&mut self, index: u32, value: u16) -> Result<(), String> {
        match u32::try_from(value){
            Ok(u32_format_value) => self.set_regs_unsigned_value_at(index,u32_format_value),
            Err(_e) => Err(String::from("error")),
        }
    }
    
    pub fn set_regs_unsigned_8_value_at(&mut self, index: u32, value: u8) -> Result<(), String> {
        match u32::try_from(value){
            Ok(u32_format_value) => self.set_regs_unsigned_value_at(index,u32_format_value),
            Err(_e) => Err(String::from("error")),
        }
    }
    
    pub fn set_regs_signed_value_at(&mut self, index: u32, value: i32) -> Result<(), String> {
        match u32::try_from(value){
            Ok(u32_format_value) => self.set_regs_unsigned_value_at(index,u32_format_value),
            Err(_e) => Err(String::from("error")),
        }
    }

    pub fn set_regs_signed_16_value_at(&mut self, index: u32, value: i16) -> Result<(), String> {
        match u32::try_from(value){
            Ok(u32_format_value) => self.set_regs_unsigned_value_at(index,u32_format_value),
            Err(_e) => Err(String::from("error")),
        }
    }

    pub fn set_regs_signed_8_value_at(&mut self, index: u32, value: i8) -> Result<(), String> {
        match u32::try_from(value){
            Ok(u32_format_value) => self.set_regs_unsigned_value_at(index,u32_format_value),
            Err(_e) => Err(String::from("error")),
        }
    }

    pub fn get_pc(&self) -> u32{
        return self.pc;
    }

    pub fn set_pc(&mut self, value: u32){
        self.pc = value;
    }

    pub fn incr_bytes_pc(&mut self){
        return self.pc = self.pc + 4;
    }

    pub fn decr_bytes_pc(&mut self){
        return self.pc = self.pc - 4;
    }
}