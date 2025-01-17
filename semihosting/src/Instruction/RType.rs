use crate::Cpu::Cpu;

pub fn get_line_string(bytes: u32) -> String {
    let rd = (bytes >> 7) & 0b11111;
    let func3 = (bytes >> 12) & 0b111;
    let rs1 = (bytes >> 15) & 0b11111;
    let rs2 = (bytes >> 20) & 0b11111;
    let func7 = bytes >> 25;

    match (func3, func7) {
        (0b000, 0b0000000) => String::from(&format!("add          x{}, x{}, x{}", rd, rs1, rs2)),
        (0b000, 0b0100000) => String::from(&format!("sub          x{}, x{}, x{}", rd, rs1, rs2)),
        (0b001, 0b0000000) => String::from(&format!("sll          x{}, x{}, x{}", rd, rs1, rs2)),
        (0b010, 0b0000000) => String::from(&format!("slt          x{}, x{}, x{}", rd, rs1, rs2)),
        (0b011, 0b0000000) => String::from(&format!("sltu         x{}, x{}, x{}", rd, rs1, rs2)),
        (0b100, 0b0000000) => String::from(&format!("xor          x{}, x{}, x{}", rd, rs1, rs2)),
        (0b101, 0b0000000) => String::from(&format!("srl          x{}, x{}, x{}", rd, rs1, rs2)),
        (0b101, 0b0100000) => String::from(&format!("sra          x{}, x{}, x{}", rd, rs1, rs2)),
        (0b110, 0b0000000) => String::from(&format!("or           x{}, x{}, x{}", rd, rs1, rs2)),
        (0b111, 0b0000000) => String::from(&format!("and          x{}, x{}, x{}", rd, rs1, rs2)),

        // TYPE M

        (0b000, 0b0000001) => String::from(&format!("mul          x{}, x{}, x{}", rd, rs1, rs2)),
        (0b001, 0b0000001) => String::from(&format!("mulh          x{}, x{}, x{}", rd, rs1, rs2)),
        (0b010, 0b0000001) => String::from(&format!("mulhsu          x{}, x{}, x{}", rd, rs1, rs2)),
        (0b011, 0b0000001) => String::from(&format!("mulhu          x{}, x{}, x{}", rd, rs1, rs2)),
        (0b100, 0b0000001) => String::from(&format!("div         x{}, x{}, x{}", rd, rs1, rs2)),
        (0b101, 0b0000001) => String::from(&format!("divu          x{}, x{}, x{}", rd, rs1, rs2)),
        (0b110, 0b0000001) => String::from(&format!("rem          x{}, x{}, x{}", rd, rs1, rs2)),
        (0b111, 0b0000001) => String::from(&format!("remu          x{}, x{}, x{}", rd, rs1, rs2)),

        _ => String::from("error"),
    }
}

pub fn execute(bytes: u32, cpu: &mut Cpu) -> Result<(), String> {
    let rd = (bytes >> 7) & 0b11111;
    let func3 = (bytes >> 12) & 0b111;

    let unsigned_rs1 = match cpu.get_regs_value_at((bytes >> 15) & 0b11111){
        Ok(response) => response,
        Err(err) => return Err(err),
    };

    let unsigned_rs2 = match cpu.get_regs_value_at((bytes >> 20) & 0b11111){
        Ok(response) => response,
        Err(err) => return Err(err),
    };
    let func7 = bytes >> 25;

    let signed_rs1 = unsigned_rs1 as i32;
    let signed_rs2 = unsigned_rs2 as i32;

    match (func3, func7) {
        (0b000, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, (signed_rs1.wrapping_add(signed_rs2)) as u32), // ADD TEST PASS
        (0b000, 0b0100000) => cpu.set_regs_unsigned_value_at(rd, (signed_rs1.wrapping_sub(signed_rs2)) as u32), // SUB TEST PASS
        (0b001, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1.wrapping_shl(unsigned_rs2)), // SLL TEST PASS
        (0b010, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, (signed_rs1 < signed_rs2) as u32), // SLT TEST PASS
        (0b011, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, (unsigned_rs1 < unsigned_rs2) as u32), // SLTU TEST PASS
        (0b100, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, (signed_rs1 ^ signed_rs2) as u32), // XOR TEST PASS
        (0b101, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 >> (unsigned_rs2 & 0b11111)), // SRL TEST PASS
        (0b101, 0b0100000) => cpu.set_regs_unsigned_value_at(rd, (signed_rs1 >> (unsigned_rs2 & 0b11111)) as u32), // SRA TEST PASS
        (0b110, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 | unsigned_rs2), // OR TEST PASS
        (0b111, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 & unsigned_rs2), // AND TEST PASS

        // TYPE M

        (0b000, 0b0000001) => cpu.set_regs_unsigned_value_at(rd, (unsigned_rs1.wrapping_mul(unsigned_rs2))), // mul TEST PASS
        (0b001, 0b0000001) => cpu.set_regs_unsigned_value_at(rd, (((signed_rs1 as i64).wrapping_mul(signed_rs2 as i64)) >> 32) as u32), // mulh TEST PASS
        (0b010, 0b0000001) => cpu.set_regs_unsigned_value_at(rd, (((signed_rs1 as i64).wrapping_mul(unsigned_rs2 as i64)) >> 32) as u32), // mulhsu TEST PASS
        (0b011, 0b0000001) => cpu.set_regs_unsigned_value_at(rd, (((unsigned_rs1 as u64).wrapping_mul(unsigned_rs2 as u64)) >> 32) as u32), // mulhu TEST PASS
        
        (0b100, 0b0000001) => {if unsigned_rs2 == 0 {return cpu.set_regs_unsigned_value_at(rd, 0xffffffff)}
        cpu.set_regs_unsigned_value_at(rd, (signed_rs1.wrapping_div(signed_rs2)) as u32)}, // div TEST PASS

        (0b101, 0b0000001) => {if unsigned_rs2 == 0 {return cpu.set_regs_unsigned_value_at(rd, 0xffffffff)}
        cpu.set_regs_unsigned_value_at(rd, (unsigned_rs1.wrapping_div(unsigned_rs2)))}, // divu TEST PASS
        
        (0b110, 0b0000001) => {if unsigned_rs2 == 0 {return cpu.set_regs_unsigned_value_at(rd, signed_rs1 as u32)}
        else if signed_rs1 == i32::MIN && signed_rs2 == -1 {return cpu.set_regs_unsigned_value_at(rd, 0)}
        cpu.set_regs_unsigned_value_at(rd, (signed_rs1 % signed_rs2) as u32)}, // rem TEST PASS
        
        (0b111, 0b0000001) => {if unsigned_rs2 == 0 {return cpu.set_regs_unsigned_value_at(rd, unsigned_rs1)}
        cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 % unsigned_rs2)}, // remu TEST PASS
        _ => Err(String::from("unknwo func3 ou func7")),
    }
}