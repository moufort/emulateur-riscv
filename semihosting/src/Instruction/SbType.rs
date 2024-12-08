use crate::Cpu::Cpu;

pub fn get_line_String(bytes: u32) -> String {
    let func3 = (bytes >> 12) & 0b111;
    let rs1 = (bytes >> 15) & 0b11111;
    let rs2 = (bytes >> 20) & 0b11111;

    let imm_1_4 = (bytes >> 8) & 0b1111;
    let imm_5_10 = (bytes >> 25) & 0b11111;
    let imm_11 = (bytes >> 7) & 0b1;
    let imm_12 = (bytes >> 31) & 0b1;

    let imm = imm_1_4 << 1 | imm_5_10 << 5 | imm_11 << 11 | imm_12 << 12;

    match func3 {
        0b000 => String::from(&format!("beq          x{}, x{}, {}    // 0x{:x}", rs1, rs2, imm, imm)),
        0b001 => String::from(&format!("bne          x{}, x{}, {}    // 0x{:x}", rs1, rs2, imm, imm)),
        0b100 => String::from(&format!("blt          x{}, x{}, {}    // 0x{:x}", rs1, rs2, imm, imm)),
        0b101 => String::from(&format!("bge          x{}, x{}, {}    // 0x{:x}", rs1, rs2, imm, imm)),
        0b110 => String::from(&format!("bltu         x{}, x{}, {}    // 0x{:x}", rs1, rs2, imm, imm)),
        0b111 => String::from(&format!("bgeu         x{}, x{}, {}    // 0x{:x}", rs1, rs2, imm, imm)),
        _ => String::from("error"),
    }
}

    pub fn execute(bytes: u32, cpu: &mut Cpu, _memoire: &mut [u8]) -> Result<(), String> {
        let func3 = (bytes >> 12) & 0b111;
        
        let rs1 = match cpu.get_regs_value_at((bytes >> 15) & 0b11111){
            Ok(response) => response as i32,
            Err(err) => return Err(err),
        };

        let rs2 = match cpu.get_regs_value_at((bytes >> 20) & 0b11111){
            Ok(response) => response as i32,
            Err(err) => return Err(err),
        };

        let imm_1_4 = (bytes >> 8) & 0b1111;
        let imm_5_10 = (bytes >> 25) & 0b11111;
        let imm_11 = (bytes >> 7) & 0b1;
        let imm_12 = (bytes >> 31) & 0b1;

        let imm = imm_1_4 << 1 | imm_5_10 << 5 | imm_11 << 11 | imm_12 << 12;

        println!("For test at offset 0x{:x}, we get value {} for regs {} and search value {} for regs {}", cpu.get_pc(), rs1, (bytes >> 15) & 0b11111 ,rs2, (bytes >> 20) & 0b11111);
        println!("So the test is {}", rs1 != rs2);
        // println!("IMM value = {}",imm);
        // println!("IMM TEST value = {}",imm_1_4 << 0 | imm_5_10 << 4 | imm_11 << 10 | imm_12 << 11);
        // println!("IMM value = 0x{:x}",imm);
        // println!("IMM value = 0b{:b}",imm);

        match func3 {
            0b000 => {if rs1 == rs2 {cpu.set_pc(cpu.get_pc() + imm - 4)}Ok(())}, // BEQ
            0b001 => {if rs1 != rs2 {cpu.set_pc(cpu.get_pc() + imm - 4)}Ok(())}, // BNE
            0b100 => {if rs1 < rs2 {cpu.set_pc(cpu.get_pc() + imm - 4)}Ok(())}, // BLT
            0b101 => {if rs1 >= rs2 {cpu.set_pc(cpu.get_pc() + imm - 4)}Ok(())}, // BGE
            0b110 => {if rs1 < rs2 {cpu.set_pc(cpu.get_pc() + imm - 4)}Ok(())}, // BLTU
            0b111 => {if rs1 >= rs2 {cpu.set_pc(cpu.get_pc() + imm - 4)}Ok(())}, // BGEU
            _ => Err(String::from("error")),
        }
    }