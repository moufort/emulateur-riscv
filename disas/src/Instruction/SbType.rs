pub fn get_line_String(bytes: u32) -> String {
    let imm4 = (bytes >> 7) & 0b11111;
    let func3 = (bytes >> 12) & 0b111;
    let rs1 = (bytes >> 15) & 0b11111;
    let rs2 = (bytes >> 20) & 0b11111;
    let imm11 = bytes >> 25;
    match func3 {
        0b000 => String::from(&format!("beq          x{}, x{}, x{}    // 0x{:x}", imm4, rs1, rs2, imm11)),
        0b001 => String::from(&format!("bne          x{}, x{}, x{}    // 0x{:x}", imm4, rs1, rs2, imm11)),
        0b100 => String::from(&format!("blt          x{}, x{}, x{}    // 0x{:x}", imm4, rs1, rs2, imm11)),
        0b101 => String::from(&format!("bge          x{}, x{}, x{}    // 0x{:x}", imm4, rs1, rs2, imm11)),
        0b110 => String::from(&format!("bltu         x{}, x{}, x{}    // 0x{:x}", imm4, rs1, rs2, imm11)),
        0b111 => String::from(&format!("bgeu         x{}, x{}, x{}    // 0x{:x}", imm4, rs1, rs2, imm11)),
        _ => String::from("error"),
    }
}