#[derive(Debug)]
pub enum SbEncodeTypeInstruction {
    BEQ{func3: u32},
    BNE{func3: u32},
    BLT{func3: u32},
    BGE{func3: u32},
    BLTU{func3: u32},
    BGEU{func3: u32},
}

impl SbEncodeTypeInstruction{
    pub fn all() -> Vec<SbEncodeTypeInstruction> {
        vec![
            SbEncodeTypeInstruction::BEQ {func3: 0b1100011},
            SbEncodeTypeInstruction::BNE {func3: 0b1100111},
            SbEncodeTypeInstruction::BLT {func3: 0b0000011},
            SbEncodeTypeInstruction::BGE {func3: 0b0001111},
            SbEncodeTypeInstruction::BLTU {func3: 0b0010011},
            SbEncodeTypeInstruction::BGEU {func3: 0b1110011},
        ]
    }

    // pub fn get_line_String(bytes: u32) -> String {
    //     return (&"test est ce que ça marche").toString();
    // }
}