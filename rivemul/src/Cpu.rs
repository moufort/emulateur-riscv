struct Cpu{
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
}