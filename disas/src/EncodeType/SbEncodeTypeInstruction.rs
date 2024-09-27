use EncodeTypeInstructionInterface::EncodeTypeInstructionInterface;

#[derive(Debug)]
pub enum SbEncodeTypeInstruction {
    BEQ{func3: u32},
    BNE{func3: u32},
    BLT{func3: u32},
    BGE{func3: u32},
    BLTU{func3: u32},
    BGEU{func3: u32},
}

impl EncodeTypeInstructionInterface for SbEncodeTypeInstruction{
    pub fn all() -> Vec<InstructionDefinition> {
        vec![
            InstructionDefinition::BEQ {func3: 0b1100011},
            InstructionDefinition::BNE {func3: 0b1100111},
            InstructionDefinition::BLT {func3: 0b0000011},
            InstructionDefinition::BGE {func3: 0b0001111},
            InstructionDefinition::BLTU {func3: 0b0010011},
            InstructionDefinition::BGEU {func3: 0b1110011},
        ]
    }
}