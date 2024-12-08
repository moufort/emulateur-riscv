use crate::Cpu::Cpu;

pub fn get_line_String(bytes: u32) -> String {
    let opcode = bytes & 0b1111111;
    let rd = (bytes >> 7) & 0b11111;

    let imm_12_19 = (bytes >> 12) & 0b11111111;
    let imm_11 = (bytes >> 20) & 0b1;
    let imm_1_10 = (bytes >> 21) & 0b1111111111;
    let imm_20 = (bytes >> 31) & 0b1;

    let imm = imm_1_10 << 1 | imm_11 << 11 | imm_12_19 << 12 | imm_20 << 20;
    let imm_i32 = ((imm as i32) << 12) >> 12;
    match opcode {
        0b1101111 => String::from(&format!("jal          x{}, {}    // 0x{:x}", rd, imm_i32, imm_i32)),
        _ => String::from("error"),
    }
}

pub fn execute(bytes: u32, cpu: &mut Cpu, _memoire: &mut [u8]) -> Result<(), String> {
    let opcode = bytes & 0b1111111;
    let rd = (bytes >> 7) & 0b11111;

    let imm_12_19 = (bytes >> 12) & 0b11111111;
    let imm_11 = (bytes >> 20) & 0b1;
    let imm_1_10 = (bytes >> 21) & 0b1111111111;
    let imm_20 = (bytes >> 31) & 0b1;

    let imm = imm_1_10 << 1 | imm_11 << 11 | imm_12_19 << 12 | imm_20 << 20;
    let imm_i32 = ((imm as i32) << 12) >> 12;
    
    match opcode {
        0b1101111 => {cpu.set_regs_unsigned_value_at(rd, cpu.get_pc() /* ajouter une taille de jsp quoi (length(inst)) */);
        cpu.set_pc(cpu.get_pc().wrapping_add_signed(imm_i32));Ok(())}, // JAL
        _ => Err(String::from("error")),
    }
}