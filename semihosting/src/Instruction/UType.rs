use crate::Cpu::Cpu;

pub fn get_line_String(bytes: u32) -> String {
    let opcode = bytes & 0b1111111;
    let rd = (bytes >> 7) & 0b11111;
    let imm12 = bytes >> 12;
    let imm = (0b000000000000 << 0 | imm12 << 12) as i32;  
    match opcode {
        0b0010111 => String::from(&format!("auipc        x{}, {}    // 0x{:08x}", rd, imm, imm)),
        0b0110111 => String::from(&format!("lui          x{}, {}    // 0x{:08x}", rd, imm, imm)),
        _ => String::from("error"),
    }
}

pub fn execute(bytes: u32, cpu: &mut Cpu, _memoire: &mut [u8]) -> Result<(), String>{
    let opcode = bytes & 0b1111111;
    let rd = (bytes >> 7) & 0b11111;
    let imm12 = bytes >> 12;
    let imm12 = bytes >> 12;
    let imm = (0b000000000000 << 0 | imm12 << 12) as i32;   
    match opcode {
        0b0010111 => cpu.set_regs_unsigned_value_at(rd, cpu.get_pc() + 0b0100), // auipc
        0b0110111 => cpu.set_regs_unsigned_value_at(rd, imm as u32), // lui
        _ => Err(String::from("error")),
    }
}