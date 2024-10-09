pub fn get_line_String(bytes: u32) -> String {
    let opcode = bytes & 0b1111111;
    let rd = (bytes >> 7) & 0b11111;
    let imm12 = bytes >> 12;
    let imm = 0b000000000000 << 0 | imm12 << 12;
    match opcode {
        0b0010111 => String::from(&format!("auipc        x{}, {}    // 0x{:08x}", rd, imm, imm)),
        0b0110111 => String::from(&format!("lui          x{}, {}    // 0x{:08x}", rd, imm, imm)),
        _ => String::from("error"),
    }

    // A CORRIGER
    // LES VALEURS IMMÉDIATES SONT A L'ENVERS, IL FAUT RAJOUTER DES 0 A LA FIN DE LA VALEURS IMÉDIATE JUSQU'A AVOIR 32 BITS
}