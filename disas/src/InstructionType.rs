mod EncodeTypeInstructionInterface;
mod IEncodeTypeInstruction;
mod REncodeTypeInstruction;
mod SEncodeTypeInstruction;
mod SbEncodeTypeInstruction;
mod UEncodeTypeInstruction;
mod UjEncodeTypeInstruction;

#[derive(Debug)]
pub enum InstructionType {
    I { opcodeList: Vec<u32>, encodeTypeInstruction: EncodeTypeInstructionInterface},
    R { opcodeList: Vec<u32>, encodeTypeInstruction: EncodeTypeInstructionInterface},
    S { opcodeList: Vec<u32>, encodeTypeInstruction: EncodeTypeInstructionInterface},
    SB { opcodeList: Vec<u32>, encodeTypeInstruction: EncodeTypeInstructionInterface},
    U { opcodeList: Vec<u32>, encodeTypeInstruction: EncodeTypeInstructionInterface},
    UJ { opcodeList: Vec<u32>, encodeTypeInstruction: EncodeTypeInstructionInterface},
}

impl InstructionType {
    pub fn all() -> Vec<InstructionType> {
        vec![
            InstructionType::I { opcodeList: vec![0b0000011, 0b0001111, 0b0010011, 0b1100111, 0b1110011], encodeTypeInstruction: IEncodeTypeInstruction },
            InstructionType::R { opcodeList: vec![0b0110011], encodeTypeInstruction: REncodeTypeInstruction },
            InstructionType::S { opcodeList: vec![0b0100011, 0b0100011], encodeTypeInstruction: SEncodeTypeInstruction},
            InstructionType::SB { opcodeList: vec![0b1100011], encodeTypeInstruction: SbEncodeTypeInstruction},
            InstructionType::U { opcodeList: vec![0b0010111, 0b0110111], encodeTypeInstruction: UEncodeTypeInstruction},
            InstructionType::UJ { opcodeList: vec![0b1101111], encodeTypeInstruction: UjEncodeTypeInstruction},
        ]
    }

    pub fn get_encodeTypeInstruction(&self) -> EncodeTypeInstructionInterface {
        match self {
            InstructionType::I { encodeTypeInstruction, .. } => *encodeTypeInstruction,
            InstructionType::R { encodeTypeInstruction, .. } => *encodeTypeInstruction,
            InstructionType::S { encodeTypeInstruction, .. } => *encodeTypeInstruction,
            InstructionType::SB { encodeTypeInstruction, .. } => *encodeTypeInstruction,
            InstructionType::U { encodeTypeInstruction, .. } => *encodeTypeInstruction,
            InstructionType::UJ { encodeTypeInstruction, .. } => *encodeTypeInstruction,
        }
    }
    
    pub fn get_opcodeList(&self) -> Vec<u32> {
        match self {
            InstructionType::I { opcodeList, .. } => *opcodeList,
            InstructionType::R { opcodeList, .. } => *opcodeList,
            InstructionType::S { opcodeList, .. } => *opcodeList,
            InstructionType::SB { opcodeList, .. } => *opcodeList,
            InstructionType::U { opcodeList, .. } => *opcodeList,
            InstructionType::UJ { opcodeList, .. } => *opcodeList,
        }
    }

    pub fn instruction_line_String(opcode: u32) -> Option<InstructionDefinition> {
        Self::all().into_iter().find(|instruction| instruction.get_opcodeList().contains(&opcode))
    }
}


// RAPPEL POUR MOI
// FAIRE UN TRUC AVEC LE TYPE D'ENCODAGE, CAR C'EST LUI QUI DÉCIDE COMMENT SONT DÉCOUPÉ LES 4 OCTETS
// SI IL FAUT UTILISER LES FUNC3, FUNC12....
// VOIR SUR LE SUJET