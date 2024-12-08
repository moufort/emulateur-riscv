use crate::Cpu::Cpu;

pub fn get_line_String(bytes: u32) -> String {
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

    // println!("rs1 {}, rs2 {}", (bytes >> 15) & 0b11111,(bytes >> 20) & 0b11111);
    // println!("rs1 value {}, rs2 value  {}", unsigned_rs1,unsigned_rs2);

    let signed_rs1 = unsigned_rs1 as i32;
    let signed_rs2 = unsigned_rs2 as i32;

    match (func3, func7) {
        (0b000, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, (signed_rs1.wrapping_add(signed_rs2)) as u32), // ADD TEST PASS
        (0b000, 0b0100000) => cpu.set_regs_unsigned_value_at(rd, (signed_rs1.wrapping_sub(signed_rs2)) as u32), // SUB TEST PASS
        (0b001, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1.wrapping_shl(unsigned_rs2)), // SLL TEST PASS
        (0b010, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, (signed_rs1 < signed_rs2) as u32), // SLT TEST PASS
        (0b011, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, (unsigned_rs1 < unsigned_rs2) as u32), // SLTU TEST PASS
        (0b100, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, (signed_rs1 ^ signed_rs2) as u32), // XOR TEST PASS
        (0b101, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 >> unsigned_rs2), // SRL
        (0b101, 0b0100000) => cpu.set_regs_unsigned_value_at(rd, (signed_rs1 >> unsigned_rs2) as u32), // SRA 
        (0b110, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 | unsigned_rs2), // OR TEST PASS
        (0b111, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 & unsigned_rs2), // AND TEST PASS
        _ => Err(String::from("unknwo func3 ou func7")),
    }
}