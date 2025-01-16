use crate::Cpu::Cpu;
use crate::Memory::Memory;

pub fn get_line_string(bytes: u32) -> String {
    let opcode = bytes & 0b1111111;
    let rd = (bytes >> 7) & 0b11111;
    let func3 = (bytes >> 12) & 0b111;
    let rs1 = (bytes >> 15) & 0b11111;
    let func7 = bytes >> 25;
    let func12 = (((bytes >> 20) as i32) << 20) >> 20;

    match (opcode, func3) {
        (0b0000011, 0b000) => String::from(&format!("lb           x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0000011, 0b001) => String::from(&format!("lh           x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0000011, 0b010) => String::from(&format!("lw           x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0000011, 0b100) => String::from(&format!("lbu          x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0000011, 0b101) => String::from(&format!("lhu          x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0001111, 0b000) => String::from(&format!("fence        x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0010011, 0b000) => String::from(&format!("addi         x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0010011, 0b010) => String::from(&format!("slti         x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0010011, 0b011) => String::from(&format!("sltiu        x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0010011, 0b100) => String::from(&format!("xori         x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0010011, 0b110) => String::from(&format!("ori          x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0010011, 0b111) => String::from(&format!("andi         x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),
        (0b0010011, 0b001) => String::from(&format!("slli         x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),

        (0b0010011, 0b101) => {
            let imm_20_25 = bytes >> 20 & 0b11111;
            match func7{
                0b0000000 => String::from(&format!("srli         x{}, x{}, {}    // 0x{:x}", rd, rs1, imm_20_25, imm_20_25)),
                0b0100000 => String::from(&format!("srai         x{}, x{}, {}    // 0x{:x}", rd, rs1, imm_20_25, imm_20_25)),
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

pub fn execute(bytes: u32, cpu: &mut Cpu, memoire: &mut Memory) -> Result<(),String>{
    let opcode = bytes & 0b1111111;
    let rd = (bytes >> 7) & 0b11111;
    let func3 = (bytes >> 12) & 0b111;
    let unsigned_rs1 = match cpu.get_regs_value_at((bytes >> 15) & 0b11111) {
        Ok(response) => response,
        Err(err) => return Err(err),
    };
    let func7 = bytes >> 25;
    let signed_imm = (((bytes >> 20) as i32) << 20) >> 20;
    let func12 = bytes >> 20;

    let signed_rs1 = unsigned_rs1 as i32;
    let unsigned_imm = signed_imm as u32;

    match (opcode, func3) {

        (0b0000011, 0b000) =>{
            let address = (signed_rs1 + signed_imm) as u32;
            let memory_value = match memoire.read(address){
                Ok(response) => response as i8,
                Err(err) => return Err(err),
            };
            cpu.set_regs_unsigned_value_at(rd, memory_value as u32)
        },// LB TEST PASS

        (0b0000011, 0b001) =>{
            let address = (signed_rs1 + signed_imm) as u32;
            let memory_value = match memoire.get_slice_of_memory(address,address+2){
                Ok(response) => i16::from_le_bytes([response[0], response[1]]),
                Err(err) => return Err(err),
            };
            cpu.set_regs_unsigned_value_at(rd, memory_value as u32)
        },// LH TEST PASS

        (0b0000011, 0b010) =>{
            let address = (signed_rs1 + signed_imm) as u32;
            let memory_value = match memoire.get_slice_of_memory(address,address+4){
                Ok(response) => i32::from_le_bytes([response[0], response[1], response[2], response[3]]),
                Err(err) => return Err(err),
            };
            cpu.set_regs_unsigned_value_at(rd, memory_value as u32)
        },// LW TEST PASS

        (0b0000011, 0b100) =>{
            let address = (signed_rs1 + signed_imm) as u32;
            let memory_value = match memoire.read(address){
                Ok(response) => response as u32,
                Err(err) => return Err(err),
            };
            cpu.set_regs_unsigned_value_at(rd, memory_value)
        },// LBU TEST PASS

        (0b0000011, 0b101) =>{
            let address = (signed_rs1 + signed_imm) as u32;
            let memory_value = match memoire.get_slice_of_memory(address,address+2){
                Ok(response) => u16::from_le_bytes([response[0], response[1]]),
                Err(err) => return Err(err),
            };
            cpu.set_regs_unsigned_value_at(rd, memory_value as u32)
        },// LHU TEST PASS

        (0b0001111, 0b000) => Ok(()), // FENCE
        (0b0010011, 0b000) => cpu.set_regs_unsigned_value_at(rd, signed_rs1.wrapping_add(signed_imm + 1) as u32), // ADDI TEST PASS
        (0b0010011, 0b010) => cpu.set_regs_unsigned_value_at(rd, u32::from(signed_rs1 < signed_imm)), // SLTI TEST PASS
        (0b0010011, 0b011) => cpu.set_regs_unsigned_value_at(rd, u32::from(unsigned_rs1 < unsigned_imm)), // SLTIU TEST PASS
        (0b0010011, 0b100) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 ^ unsigned_imm), // XORI TEST PASS
        (0b0010011, 0b110) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 | unsigned_imm), // ORI TEST PASS
        (0b0010011, 0b111) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 & unsigned_imm), // ANDI TEST PASS
        (0b0010011, 0b001) => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 << unsigned_imm), // SLLI TEST PASS

        (0b0010011, 0b101) => {
            let imm_20_25 = bytes >> 20 & 0b11111;
            match func7{
                0b0000000 => cpu.set_regs_unsigned_value_at(rd, unsigned_rs1 >> imm_20_25), // SRLI TEST PASS
                0b0100000 => cpu.set_regs_unsigned_value_at(rd, (signed_rs1 >> imm_20_25) as u32), // SRAI TEST PASS
                _ => Err(String::from("error")),
            }
        },

        (0b1100111, 0b000) => {
            match cpu.set_regs_unsigned_value_at(rd, cpu.get_pc() +4 ){
                Ok(_value) => {cpu.set_pc((((unsigned_rs1 as i32 )+ signed_imm) as u32 & !1) -4);Ok(())},
                Err(err) => Err(err),
            }
        }, // JALR TEST PASS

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
