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

    pub fn get_regs_value_at(&self, index: u32) -> Result<u32, String>{
        if index<0 || index>31 {
            return Err(String::from("index regs out of bound"));
            //  A MODIFIER CAR C'EST PAS BON, J'ÉVITE JUSTE LE PROBLÈME
        }
        return Ok(self.regs[index as usize]);
    }

    pub fn set_regs_unsigned_value_at(&mut self, index: u32, value: u32) -> Result<(), String> {
        if index<0 || index>32 {
            return Err(String::from("index regs out of bound"));
        } else if index != 0 {self.regs[index as usize] = value} // Si erreur dans arrangement des bytes, essayer avec to_be_bytes
        return Ok(());
    }
    
    // pub fn set_regs_unsigned_16_value_at(&mut self, index: u32, value: u16) -> Result<(), String> {
    //     match u32::try_from(value){
    //         Ok(u32_format_value) => self.set_regs_unsigned_value_at(index,u32_format_value),
    //         Err(_e) => Err(String::from("error to transform u32 to u16")),
    //     }
    // }
    
    // pub fn set_regs_unsigned_8_value_at(&mut self, index: u32, value: u8) -> Result<(), String> {
    //     match u32::try_from(value){
    //         Ok(u32_format_value) => self.set_regs_unsigned_value_at(index,u32_format_value),
    //         Err(_e) => Err(String::from("error to transform u32 to u8")),
    //     }
    // }
    
    pub fn set_regs_signed_value_at(&mut self, index: u32, value: i32) -> Result<(), String> {
        match u32::try_from(value){
            Ok(u32_format_value) => self.set_regs_unsigned_value_at(index,u32_format_value),
            Err(e) => Err(String::from(&format!("{e}"))),
        }
        // self.set_regs_unsigned_value_at(index,value as u32)
    }

    // pub fn set_regs_signed_16_value_at(&mut self, index: u32, value: i16) -> Result<(), String> {
    //     match u32::try_from(value){
    //         Ok(u32_format_value) => self.set_regs_unsigned_value_at(index,u32_format_value),
    //         Err(_e) => Err(String::from("error to transform u32 to i16")),
    //     }
    // }

    // pub fn set_regs_signed_8_value_at(&mut self, index: u32, value: i8) -> Result<(), String> {
    //     match u32::try_from(value){
    //         Ok(u32_format_value) => self.set_regs_unsigned_value_at(index,u32_format_value),
    //         Err(_e) => Err(String::from("error to transform u32 to i8")),
    //     }
    // }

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