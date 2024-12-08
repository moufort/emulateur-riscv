use crate::Cpu::Cpu;

pub fn get_line_String(bytes: u32) -> String {
    let func3 = (bytes >> 12) & 0b111;
    let rs1 = (bytes >> 15) & 0b11111;
    let rs2 = (bytes >> 20) & 0b11111;

    let imm_1_4 = (bytes >> 8) & 0b1111;
    let imm_5_10 = (bytes >> 25) & 0b11111;
    let imm_11 = (bytes >> 7) & 0b1;
    let imm_12 = (bytes >> 31) & 0b1;

    let unsigned_imm = imm_1_4 << 1 | imm_5_10 << 5 | imm_11 << 11 | imm_12 << 12;
    let imm = (((unsigned_imm >> 20) as i32) << 20) >> 20;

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

    pub fn execute(bytes: u32, cpu: &mut Cpu) -> Result<(), String> {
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

        let unsigned_imm = imm_1_4 << 1 | imm_5_10 << 5 | imm_11 << 10 | imm_12 << 11;
        let imm = (((unsigned_imm) as i32) << 20) >> 20;

        println!("rs1 {}, rs2 {} at offset {:x}", rs1,rs2, cpu.get_pc());
        // println!("IMM TEST  == {:x} at offset {:x}",imm,cpu.get_pc());
        // println!("BYTES  0x{:x}",bytes);
        // println!("BYTES  0b{:0b}",bytes);
        // println!("imm  0x{:x}",unsigned_imm);
        // println!("imm  0b{:0b}",unsigned_imm);
        // println!("cpu  0b{:0b}",cpu.get_pc().wrapping_add_signed(imm));
        // println!("cpux  0x{:0x}",cpu.get_pc() + unsigned_imm);

        match func3 {
            0b000 => {if rs1 == rs2 {cpu.set_pc(cpu.get_pc().wrapping_add_signed(imm) -4 )}Ok(())}, // BEQ TEST PASS
            0b001 => {if rs1 != rs2 {cpu.set_pc(cpu.get_pc().wrapping_add_signed(imm) -4 )}Ok(())}, // BNE TEST PASS
            0b100 => {if rs1 < rs2 {cpu.set_pc(cpu.get_pc().wrapping_add_signed(imm) -4)}Ok(())}, // BLT TEST PASS 
            0b101 => {if rs1 >= rs2 {cpu.set_pc(cpu.get_pc().wrapping_add_signed(imm) -4)}Ok(())}, // BGE TEST PASS
            0b110 => {if (rs1 as u32) < (rs2 as u32) {cpu.set_pc(cpu.get_pc().wrapping_add_signed(imm) -4)}Ok(())}, // BLTU TEST PASS
            0b111 => {if (rs1 as u32) >= (rs2 as u32) {cpu.set_pc(cpu.get_pc().wrapping_add_signed(imm) -4)}Ok(())}, // BGEU TEST PASS
            _ => Err(String::from("error")),
        }
    }