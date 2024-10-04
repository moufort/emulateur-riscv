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

    pub fn get_func3(&self) -> u32 {
        match self {
            SbEncodeTypeInstruction::BEQ { func3, .. } => *func3,
            SbEncodeTypeInstruction::BNE { func3, .. } => *func3,
            SbEncodeTypeInstruction::BLT { func3, .. } => *func3,
            SbEncodeTypeInstruction::BGE { func3, .. } => *func3,
            SbEncodeTypeInstruction::BLTU { func3, .. } => *func3,
            SbEncodeTypeInstruction::BGEU { func3, .. } => *func3,
        }
    }

    pub fn get_name(&self) -> &String {
        match self {
            SbEncodeTypeInstruction::BEQ { name, .. } => name,
            SbEncodeTypeInstruction::BNE { name, .. } => name,
            SbEncodeTypeInstruction::BLT { name, .. } => name,
            SbEncodeTypeInstruction::BGE { name, .. } => name,
            SbEncodeTypeInstruction::BLTU { name, .. } => name,
            SbEncodeTypeInstruction::BGEU { name, .. } => name,
        }
    }


    pub fn get_line_String(bytes: u32) -> String {
        let func3 = (bytes >> 11) & 0b111;
        let instruc = Self::all().into_iter().find(|instruction| instruction.get_func3() == func3);
        match instruc {
            None => {return (&"Error type S").to_string()},
            Some(response) => {
                return response.get_name().to_string();
            }
        }
    }
}