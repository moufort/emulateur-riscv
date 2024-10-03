#[derive(Debug)]
pub enum SbEncodeTypeInstruction {
    BEQ{name: String, func3: u32},
    BNE{name: String, func3: u32},
    BLT{name: String, func3: u32},
    BGE{name: String, func3: u32},
    BLTU{name: String, func3: u32},
    BGEU{name: String, func3: u32},
}

impl SbEncodeTypeInstruction{
    pub fn all() -> Vec<SbEncodeTypeInstruction> {
        vec![
            SbEncodeTypeInstruction::BEQ {name: String::from("beq"), func3: 0b000},
            SbEncodeTypeInstruction::BNE {name: String::from("bne"), func3: 0b001},
            SbEncodeTypeInstruction::BLT {name: String::from("blt"), func3: 0b100},
            SbEncodeTypeInstruction::BGE {name: String::from("bge"), func3: 0b101},
            SbEncodeTypeInstruction::BLTU {name: String::from("bltu"), func3: 0b110},
            SbEncodeTypeInstruction::BGEU {name: String::from("bgeu"), func3: 0b111},
        ]
    }

    pub fn get_line_String(bytes: u32) -> String {
        let func3 = bytes;
        return String::from("test est ce que ça marche")
    }
}