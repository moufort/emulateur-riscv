pub fn get_line_String(bytes: u32) -> String {
    let opcode = bytes & 0b1111111;
    let rd = (bytes >> 7) & 0b11111;
    let imm31 = bytes >> 12;
    match opcode {
        0b0010111 => String::from(&format!("auipc        x{}, {}    // 0x{:x}", rd, imm31, imm31)),
        0b0110111 => String::from(&format!("lui          x{}, {}    // 0x{:x}", rd, imm31, imm31)),
        _ => String::from("error"),
    }
}