use crate::Cpu::Cpu;

pub fn get_line_String(bytes: u32) -> String {
    let opcode = bytes & 0b1111111;
    let rd = (bytes >> 7) & 0b11111;
    let func3 = (bytes >> 12) & 0b111;
    let rs1 = (bytes >> 15) & 0b11111;
    let func7 = bytes >> 25;
    let func12 = bytes >> 20;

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

        (0b1100111, 0b000) => String::from(&format!("jajr         x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),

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

pub fn execute(bytes: u32, cpu: &Cpu, memoire: &[u8]){
    let opcode = bytes & 0b1111111;
    let rd = (bytes >> 7) & 0b11111;
    let func3 = (bytes >> 12) & 0b111;
    let rs1 = (bytes >> 15) & 0b11111;
    let func7 = bytes >> 25;
    let func12 = bytes >> 20;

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

        (0b1100111, 0b000) => String::from(&format!("jajr         x{}, x{}, {}    // 0x{:x}", rd, rs1, func12, func12)),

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