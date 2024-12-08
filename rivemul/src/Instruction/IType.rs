use crate::Cpu::Cpu;

pub fn get_line_String(bytes: u32) -> String {
    let opcode = bytes & 0b1111111;
    let rd = (bytes >> 7) & 0b11111;
    let func3 = (bytes >> 12) & 0b111;
    let rs1 = (bytes >> 15) & 0b11111;
    let func7 = bytes >> 25;
    let func12 = (bytes >> 20) & 0b11111;

    match (opcode, func3) {
        (0b0000011, 0b000) => String::from(&format!("lb           x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0000011, 0b001) => String::from(&format!("lh           x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0000011, 0b010) => String::from(&format!("lw           x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0000011, 0b100) => String::from(&format!("lbu          x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0000011, 0b101) => String::from(&format!("lhu          x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0001111, 0b000) => String::from(&format!("fence        x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        // (0b0001111, 0b000) => String::from(&format!("fencetso  x{}, x{}, {}    // 0x{:x}", rd, rs1, func12)),
        // (0b0001111, 0b000) => String::from(&format!("pause x{},x{}, {}    // 0x{:x}", rd, rs1, func12)),
        (0b0010011, 0b000) => String::from(&format!("addi         x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0010011, 0b010) => String::from(&format!("slti         x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0010011, 0b011) => String::from(&format!("sltiu        x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0010011, 0b100) => String::from(&format!("xori         x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0010011, 0b110) => String::from(&format!("ori          x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0010011, 0b111) => String::from(&format!("andi         x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0010011, 0b001) => String::from(&format!("slli         x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),

        (0b0010011, 0b101) => {
            match func7{
                0b0000000 => String::from(&format!("srli         x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
                0b0100000 => String::from(&format!("srai         x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
                _ => String::from("error"),
            }
        },

        (0b1100111, 0b000) => String::from(&format!("jalr         x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),

        (0b1110011, 0b000) =>  {
            match func12{
                0b000000000000 => String::from(&format!("ecall")),
                0b000000000001 => String::from(&format!("ebreak")),
                _ => String::from("error"),
            }
        },
        _ => String::from("error"),
    }
}

pub fn execute(bytes: u32, cpu: &mut Cpu, _memoire: &mut [u8]) -> Result<(),String>{
    let opcode = bytes & 0b1111111;
    let rd = (bytes >> 7) & 0b11111;
    let func3 = (bytes >> 12) & 0b111;
    let unsigned_rs1 = match cpu.get_regs_value_at((bytes >> 15) & 0b11111) {
        Ok(response) => response,
        Err(err) => return Err(err),
    };
    let func7 = bytes >> 25;
    let unsigned_imm = (bytes >> 20) & 0b11111;
    let func12 = bytes >> 20;

    let signed_rs1 = i32::from_be_bytes((unsigned_rs1 & 0b11111).to_be_bytes());
    let signed_imm = i32::from_be_bytes(unsigned_imm.to_be_bytes());

    // RECUPERE VALEUR IMMEDIATE

    match (opcode, func3) {
        // (0b0000011, 0b000) => match i8::try_from(unsigned_rs1 + 0b0100){
        //     Ok(i8_value_format) => cpu.set_regs_signed_8_value_at(rd, i8_value_format),
        //     Err(_e) => Err(String::from("error")),
        // }, // LB
        // (0b0000011, 0b001) => match i16::try_from(unsigned_rs1 + 0b0100){
        //     Ok(i16_value_format) => cpu.set_regs_signed_16_value_at(rd, i16_value_format),
        //     Err(_e) => Err(String::from("error")),
        // }, // LH
        // (0b0000011, 0b010) => match i32::try_from(unsigned_rs1 + 0b0100){
        //     Ok(i32_value_format) => cpu.set_regs_signed_value_at(rd, i32_value_format),
        //     Err(_e) => Err(String::from("error")),
        // }, // LW
        // (0b0000011, 0b100) => match u8::try_from(unsigned_rs1 + 0b0100){
        //     Ok(u8_value_format) => cpu.set_regs_unsigned_8_value_at(rd, u8_value_format),
        //     Err(_e) => Err(String::from("error")),
        // }, // LBU
        // (0b0000011, 0b101) => match u16::try_from(unsigned_rs1 + 0b0100){
        //     Ok(u16_value_format) => cpu.set_regs_unsigned_16_value_at(rd, u16_value_format),
        //     Err(_e) => Err(String::from("error")),
        // }, // LHU

        (0b0000011, 0b000) => cpu.set_regs_signed_8_value_at(rd, (unsigned_rs1 + 0b0100) as i8), // LB
        (0b0000011, 0b001) => cpu.set_regs_signed_16_value_at(rd, (unsigned_rs1 + 0b0100) as i16), // LH
        (0b0000011, 0b010) => cpu.set_regs_signed_value_at(rd, (unsigned_rs1 + 0b0100) as i32), // LW
        (0b0000011, 0b100) => cpu.set_regs_unsigned_8_value_at(rd, (unsigned_rs1 + 0b0100) as u8), // LBU
        (0b0000011, 0b101) => cpu.set_regs_unsigned_16_value_at(rd, (unsigned_rs1 + 0b0100) as u16), // LHU


        (0b0001111, 0b000) => Ok(()), // FENCE
        //(0b0010011, 0b000) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1.wrapping_add_signed(signed_imm)), // ADDI
        (0b0010011, 0b010) => cpu.set_regs_unsigned_value_at(rd, u32::from(signed_rs1 < signed_imm)), // SLTI
        (0b0010011, 0b011) => cpu.set_regs_unsigned_value_at(rd, u32::from(unsigned_rs1 < unsigned_imm)), // SLTIU
        (0b0010011, 0b100) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 ^ unsigned_imm), // XORI
        (0b0010011, 0b110) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 | unsigned_imm), // ORI
        (0b0010011, 0b111) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 & unsigned_imm), // ANDI
        (0b0010011, 0b001) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 << unsigned_imm), // SLLI

        (0b0010011, 0b101) => {
            match func7{
                0b0000000 => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 >> unsigned_imm), // SLRI
                0b0100000 => cpu.set_regs_signed_value_at(rd, signed_rs1 >> unsigned_imm), // SRAI
                _ => Err(String::from("error")),
            }
        },

        (0b1100111, 0b000) => {
            match cpu.set_regs_unsigned_value_at(rd, cpu.get_pc() /* ajouter une taille de jsp quoi (length(inst)) */){
                Ok(_response) => match cpu.get_regs_value_at(unsigned_rs1){
                    Ok(value) => {(value as i32 + signed_imm) as u32 & !1;Ok(())},
                    Err(_e) => Err(String::from("error convert negativ to unsigned")),
                },
                Err(_e) => Err(String::from("error opcode or func3")),
            }
        }, // JALR

        (0b1110011, 0b000) =>  {
            match func12{
                0b000000000000 => Ok(()),
                0b000000000001 => Err(String::from("ebreak")),
                _ =>  Err(String::from("error")),
            }
        },
        _ => Err(String::from("error")),
    }
}
