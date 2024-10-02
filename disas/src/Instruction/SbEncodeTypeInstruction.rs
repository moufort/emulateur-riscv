#[derive(Debug)]
pub enum SbEncodeTypeInstruction {
    BEQ{func3: u8},
    BNE{func3: u8},
    BLT{func3: u8},
    BGE{func3: u8},
    BLTU{func3: u8},
    BGEU{func3: u8},
}

impl SbEncodeTypeInstruction{
    pub fn all() -> Vec<SbEncodeTypeInstruction> {
        vec![
            SbEncodeTypeInstruction::BEQ {func3: 0b000},
            SbEncodeTypeInstruction::BNE {func3: 0b001},
            SbEncodeTypeInstruction::BLT {func3: 0b100},
            SbEncodeTypeInstruction::BGE {func3: 0b101},
            SbEncodeTypeInstruction::BLTU {func3: 0b110},
            SbEncodeTypeInstruction::BGEU {func3: 0b111},
        ]
    }

    pub fn get_line_String(bytes: u32) -> String {
        return (&"test est ce que ça marche").toString();
    }
}