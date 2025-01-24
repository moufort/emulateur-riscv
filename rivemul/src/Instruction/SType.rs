use crate::Cpu::Cpu;
use crate::Memory::Memory;

pub fn get_line_string(bytes: u32) -> String {
    let func3 = (bytes >> 12) & 0b111;
    let mut rs1 = (bytes >> 15) & 0b11111;
    let rs2 = (bytes >> 20) & 0b11111;
    
    let imm_0_4 = (bytes >> 7) & 0b11111;
    let imm_5_11 = bytes >> 25;
    
    let imm =  (((imm_0_4 << 0 | imm_5_11 << 5) as i32 ) << 20) >> 20;

    match func3 {
        0b000 => String::from(&format!("sb           x{}, x{}, {}    // 0x{:x}", rs1, rs2, imm, imm)),
        0b001 => String::from(&format!("sh           x{}, x{}, {}    // 0x{:x}", rs1, rs2, imm, imm)),
        0b010 => String::from(&format!("sw           x{}, x{}, {}    // 0x{:x}", rs1, rs2, imm, imm)),
        _ => String::from("error"),
    }
}

pub fn execute(bytes: u32, cpu: &mut Cpu, memoire: &mut Memory) -> Result<(), String> {
    let func3 = (bytes >> 12) & 0b111;
    let mut rs1 = match cpu.get_regs_value_at((bytes >> 15) & 0b11111) {
        Ok(response) => response,
        Err(err) => return Err(err),
    };

    let rs2 = match cpu.get_regs_value_at((bytes >> 20) & 0b11111){
        Ok(response) => response,
        Err(err) => return Err(err),
    };

    let imm_0_4 = (bytes >> 7) & 0b11111;
    let imm_5_11 = bytes >> 25;
    
    let imm =  (((imm_0_4 << 0 | imm_5_11 << 5) as i32 ) << 20) >> 20;
    rs1 = ((rs1 as i32)  + imm) as u32;

    match func3 {
        0b000 => {
            memoire.write(rs1,(rs2 & 0xff) as u8);
            Ok(())
        }, // SB TEST PASS
        0b001 => {
            memoire.write(rs1,(rs2 & 0xff)as u8);
            memoire.write(rs1 + 1,((rs2 >> 8) & 0xff)as u8);
            Ok(())
        }, // SH TEST PASS
        0b010 => {
            memoire.write(rs1,(rs2 & 0xff)as u8);
            memoire.write(rs1 + 1,((rs2 >> 8) & 0xff)as u8);
            memoire.write(rs1 + 2,((rs2 >> 16) & 0xff)as u8);
            memoire.write(rs1 + 3,((rs2 >> 24) & 0xff)as u8);
            Ok(())
        }, // SW TEST PASS
        _ => Err(String::from("error")),
    }
}
// 0b000 => {memoire[usize::from_le(start)..usize::from_le(end)].copy_from_slice(&(rs2 & 0xff).to_le_bytes());Ok(())}, // SB
// 0b001 => {memoire[usize::from_le(start)..usize::from_le(end)].copy_from_slice(&(rs2 & 0xffff).to_le_bytes());Ok(())}, // SH
// 0b010 => {memoire[usize::from_le(start)..usize::from_le(end)].copy_from_slice(&(rs2).to_le_bytes());Ok(())}, // SW