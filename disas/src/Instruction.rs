mod IType;
use IType::IEncodeTypeInstruction;
mod RType;
use RType::REncodeTypeInstruction;
mod SbType;
use SbType::SbEncodeTypeInstruction;
mod SType;
use SType::SEncodeTypeInstruction;
mod UjType;
use UjType::UjEncodeTypeInstruction;
mod UType;
use UType::UEncodeTypeInstruction;

#[derive(Debug)]
pub enum InstructionType {
    I { opcodeList: Vec<u32>},
    R { opcodeList: Vec<u32>},
    S { opcodeList: Vec<u32>},
    Sb { opcodeList: Vec<u32>},
    U { opcodeList: Vec<u32>},
    Uj { opcodeList: Vec<u32>},
}

impl InstructionType {
    pub fn all() -> Vec<InstructionType> {
        vec![
            InstructionType::I { opcodeList: vec![0b0000011, 0b0001111, 0b0010011, 0b1100111, 0b1110011]},
            InstructionType::R { opcodeList: vec![0b0110011]},
            InstructionType::S { opcodeList: vec![0b0100011, 0b0100011]},
            InstructionType::Sb { opcodeList: vec![0b1100011]},
            InstructionType::U { opcodeList: vec![0b0010111, 0b0110111]},
            InstructionType::Uj { opcodeList: vec![0b1101111]},
        ]
    }
    
    pub fn get_opcodeList(&self) -> Vec<u32> {
        match self {
            InstructionType::I { opcodeList, .. } => opcodeList.clone(),
            InstructionType::R { opcodeList, .. } => opcodeList.clone(),
            InstructionType::S { opcodeList, .. } => opcodeList.clone(),
            InstructionType::Sb { opcodeList, .. } => opcodeList.clone(),
            InstructionType::U { opcodeList, .. } => opcodeList.clone(),
            InstructionType::Uj { opcodeList, .. } => opcodeList.clone(),
        }
    }

    pub fn get_line_String(&self, bytes: u32) -> String {
        match self {
            InstructionType::I { .. } => IEncodeTypeInstruction::get_line_String(bytes),
            InstructionType::R { .. } => REncodeTypeInstruction::get_line_String(bytes),
            InstructionType::S { .. } => SEncodeTypeInstruction::get_line_String(bytes),
            InstructionType::Sb { .. } => SbEncodeTypeInstruction::get_line_String(bytes),
            InstructionType::U { .. } => UEncodeTypeInstruction::get_line_String(bytes),
            InstructionType::Uj { .. } => UjEncodeTypeInstruction::get_line_String(bytes),
        }
    }

    pub fn instruction_line_String(bytes: u32) -> String {
        let opcode = bytes & 0b111_1111;
        let instruct = Self::all().into_iter().find(|instruction| instruction.get_opcodeList().contains(&opcode));
        match instruct {
            None => return String::from(""),
            Some(response) => {
                return response.get_line_String(bytes);
            }
        }
        // PEUT ETRE RETOURNER DIRECTEMENT INSTRUCT
    }
}