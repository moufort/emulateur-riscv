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

pub fn execute(bytes: u32, cpu: &mut Cpu, _memoire: &mut [u8]) -> Result<(), String> {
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

    println!("unsigned value 1 is = {}", unsigned_rs1);
    println!("unsigned value 2 is = {}", unsigned_rs2);

    let signed_rs1 = unsigned_rs1 as i32;
    let signed_rs2 = unsigned_rs2 as i32;

    println!("signed value 1 is = {}", signed_rs1);
    println!("signed value 2 is = {}", signed_rs2);

    println!("signed value 1 - 2 is = {}", signed_rs1.wrapping_sub(signed_rs2));

    println!("signed value 1 - 2 to u32  = {}",( signed_rs1.wrapping_sub(signed_rs2)) as u32);

    

    match (func3, func7) {
        (0b000, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, (signed_rs1.wrapping_add(signed_rs2)) as u32), // ADD
        (0b000, 0b0100000) => cpu.set_regs_unsigned_value_at(rd, (signed_rs1.wrapping_sub(signed_rs2)) as u32), // SUB
        (0b001, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1.wrapping_shl(unsigned_rs2)), // SLL
        (0b010, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, (signed_rs1 < signed_rs2) as u32), // SLT
        (0b011, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, (unsigned_rs1 < unsigned_rs2) as u32), // SLTU
        (0b100, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, (signed_rs1 ^ signed_rs2) as u32), // XOR
        (0b101, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 >> unsigned_rs2), // SRL
        (0b101, 0b0100000) => cpu.set_regs_unsigned_value_at(rd, (signed_rs1 >> unsigned_rs2) as u32), // SRA 
        (0b110, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 | unsigned_rs2), // OR
        (0b111, 0b0000000) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 & unsigned_rs2), // AND
        _ => Err(String::from("unknwo func3 ou func7")),
    }
}