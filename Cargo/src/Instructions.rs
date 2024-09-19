#[derive(Debug)]
pub enum InstructionType {
    I,
    R,
    S,
    SB,
    U,
}

#[derive(Debug)]
pub enum InstructionDefinition {
    Branch { name: String, opcode: u32, encoding: InstructionType },
    Jalr { name: String, opcode: u32, encoding: InstructionType },
    Load { name: String, opcode: u32, encoding: InstructionType },
    MiscMem { name: String, opcode: u32, encoding: InstructionType },
    OpImm { name: String, opcode: u32, encoding: InstructionType },
    System { name: String, opcode: u32, encoding: InstructionType },
    Jal { name: String, opcode: u32, encoding: InstructionType },
    Op { name: String, opcode: u32, encoding: InstructionType },
    Store { name: String, opcode: u32, encoding: InstructionType },
    Auipc { name: String, opcode: u32, encoding: InstructionType },
    Lui { name: String, opcode: u32, encoding: InstructionType },
}

impl InstructionDefinition {
    pub fn all() -> Vec<InstructionDefinition> {
        vec![
            InstructionDefinition::Branch { name: String::from("Branch"), opcode: 0b1100011, encoding: InstructionType::SB },
            InstructionDefinition::Jalr { name: String::from("Jalr"), opcode: 0b1100111, encoding: InstructionType::I },
            InstructionDefinition::Load { name: String::from("Load"), opcode: 0b0000011, encoding: InstructionType::I },
            InstructionDefinition::MiscMem { name: String::from("MiscMem"), opcode: 0b0001111, encoding: InstructionType::I },
            InstructionDefinition::OpImm { name: String::from("OpImm"), opcode: 0b0010011, encoding: InstructionType::I },
            InstructionDefinition::System { name: String::from("System"), opcode: 0b1110011, encoding: InstructionType::I },
            InstructionDefinition::Jal { name: String::from("Jal"), opcode: 0b1101111, encoding: InstructionType::U },
            InstructionDefinition::Op { name: String::from("Op"), opcode: 0b0110011, encoding: InstructionType::R },
            InstructionDefinition::Store { name: String::from("Store"), opcode: 0b0100011, encoding: InstructionType::S },
            InstructionDefinition::Auipc { name: String::from("Auipc"), opcode: 0b0010111, encoding: InstructionType::U },
            InstructionDefinition::Lui { name: String::from("Lui"), opcode: 0b0110111, encoding: InstructionType::U },
        ]
    }

    pub fn get_opcode(&self) -> u32 {
        match self {
            InstructionDefinition::Branch { opcode, .. } => *opcode,
            InstructionDefinition::Jalr { opcode, .. } => *opcode,
            InstructionDefinition::Load { opcode, .. } => *opcode,
            InstructionDefinition::MiscMem { opcode, .. } => *opcode,
            InstructionDefinition::OpImm { opcode, .. } => *opcode,
            InstructionDefinition::System { opcode, .. } => *opcode,
            InstructionDefinition::Jal { opcode, .. } => *opcode,
            InstructionDefinition::Op { opcode, .. } => *opcode,
            InstructionDefinition::Store { opcode, .. } => *opcode,
            InstructionDefinition::Auipc { opcode, .. } => *opcode,
            InstructionDefinition::Lui { opcode, .. } => *opcode,
        }
    }

    pub fn get_encoding(&self) -> &InstructionType {
        match self {
            InstructionDefinition::Branch { encoding, .. } => encoding,
            InstructionDefinition::Jalr { encoding, .. } => encoding,
            InstructionDefinition::Load { encoding, .. } => encoding,
            InstructionDefinition::MiscMem { encoding, .. } => encoding,
            InstructionDefinition::OpImm { encoding, .. } => encoding,
            InstructionDefinition::System { encoding, .. } => encoding,
            InstructionDefinition::Jal { encoding, .. } => encoding,
            InstructionDefinition::Op { encoding, .. } => encoding,
            InstructionDefinition::Store { encoding, .. } => encoding,
            InstructionDefinition::Auipc { encoding, .. } => encoding,
            InstructionDefinition::Lui { encoding, .. } => encoding,
        }
    }

    pub fn get_name(&self) -> &String {
        match self {
            InstructionDefinition::Branch { name, .. } => name,
            InstructionDefinition::Jalr { name, .. } => name,
            InstructionDefinition::Load { name, .. } => name,
            InstructionDefinition::MiscMem { name, .. } => name,
            InstructionDefinition::OpImm { name, .. } => name,
            InstructionDefinition::System { name, .. } => name,
            InstructionDefinition::Jal { name, .. } => name,
            InstructionDefinition::Op { name, .. } => name,
            InstructionDefinition::Store { name, .. } => name,
            InstructionDefinition::Auipc { name, .. } => name,
            InstructionDefinition::Lui { name, .. } => name,
        }
    }

    pub fn from_opcode(opcode: u32) -> Option<InstructionDefinition> {
        Self::all().into_iter().find(|instruction| instruction.get_opcode() == opcode)
    }
}

fn main() {
    /*for instruction in InstructionDefinition::all() {
        println!(
            "Instruction: {:?}, Opcode: 0b{:07b}, Encoding: {:?}",
            instruction,
            instruction.get_opcode(),
            instruction.get_encoding()
        );
    }*/

    let search_opcode = 0b1100011;
    let instruction = InstructionDefinition::from_opcode(search_opcode);
    match instruction {
        Some(i) => println!("Instruction: {:?}, Opcode: 0b{:07b}, Encoding: {:?}", i, i.get_opcode(), i.get_encoding()),
        None => println!("Instruction not found"),
    }
}
