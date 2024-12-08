pub fn get_line_String(bytes: u32) -> String {
    let func3 = (bytes >> 12) & 0b111;
    let rs1 = (bytes >> 15) & 0b11111;
    let rs2 = (bytes >> 20) & 0b11111;

    let imm_1_4 = (bytes >> 8) & 0b1111;
    let imm_5_10 = (bytes >> 25) & 0b11111;
    let imm_11 = (bytes >> 7) & 0b1;
    let imm_12 = (bytes >> 31) & 0b1;

    let imm = imm_1_4 << 1 | imm_5_10 << 5 | imm_11 << 11 | imm_12 << 12;
    let imm_i32 = (((imm >> 20) as i32) << 20) >> 20;

    match func3 {
        0b000 => String::from(&format!("beq          x{}, x{}, {}    // 0x{:x}", rs1, rs2, imm_i32, imm_i32)),
        0b001 => String::from(&format!("bne          x{}, x{}, {}    // 0x{:x}", rs1, rs2, imm_i32, imm_i32)),
        0b100 => String::from(&format!("blt          x{}, x{}, {}    // 0x{:x}", rs1, rs2, imm_i32, imm_i32)),
        0b101 => String::from(&format!("bge          x{}, x{}, {}    // 0x{:x}", rs1, rs2, imm_i32, imm_i32)),
        0b110 => String::from(&format!("bltu         x{}, x{}, {}    // 0x{:x}", rs1, rs2, imm_i32, imm_i32)),
        0b111 => String::from(&format!("bgeu         x{}, x{}, {}    // 0x{:x}", rs1, rs2, imm_i32, imm_i32)),
        _ => String::from("error"),
    }
}