use crate::Cpu::Cpu;

pub fn get_line_String(bytes: u32) -> String {
    let func3 = (bytes >> 12) & 0b111;
    let rs1 = (bytes >> 15) & 0b11111;
    let rs2 = (bytes >> 20) & 0b11111;
    
    let imm_0_4 = (bytes >> 7) & 0b11111;
    let imm_11 = bytes >> 25;
    
    let imm =  imm_0_4 << 0 | imm_11 << 11;
    match func3 {
        0b000 => String::from(&format!("sb           x{}, x{}, {}    // 0x{:x}", rs1, rs2, imm, imm)),
        0b001 => String::from(&format!("sh           x{}, x{}, {}    // 0x{:x}", rs1, rs2, imm, imm)),
        0b010 => String::from(&format!("sw           x{}, x{}, {}    // 0x{:x}", rs1, rs2, imm, imm)),
        _ => String::from("error"),
    }
}

pub fn execute(bytes: u32, cpu: &mut Cpu, memoire: &[u8]) -> Result<(), String> {
    let func3 = (bytes >> 12) & 0b111;
    let rs1 = (bytes >> 15) & 0b11111;
    let rs2 = (bytes >> 20) & 0b11111;
    
    let imm_0_4 = (bytes >> 7) & 0b11111;
    let imm_11 = bytes >> 25;
    
    let imm =  imm_0_4 << 0 | imm_11 << 11;
    match func3 {
        0b000 => {memoire[usize::from_le((rs1 + 0b0100))..usize::from_le((rs1 + 0b1000))].copy_from_slice(&(rs2 & 0xff).to_le_bytes());Ok(())}, // SB
        0b001 => {memoire[usize::from_le((rs1 + 0b0100))..usize::from_le((rs1 + 0b1000))].copy_from_slice(&(rs2 & 0xffff).to_le_bytes());Ok(())}, // SH
        0b010 => {memoire[usize::from_le((rs1 + 0b0100))..usize::from_le((rs1 + 0b1000))].copy_from_slice(&(rs2).to_le_bytes());Ok(())}, // SW
        _ => Err(String::from("error")),
    }
}