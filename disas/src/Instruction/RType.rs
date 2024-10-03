#[derive(Debug)]
pub enum REncodeTypeInstruction {
    ADD{name: String, func3: u32, func7: u32},
    SUB{name: String, func3: u32, func7: u32},
    SLL{name: String, func3: u32},
    SLT{name: String, func3: u32},
    SLTU{name: String, func3: u32},
    XOR{name: String, func3: u32},
    SRL{name: String, func3: u32, func7: u32},
    SRA{name: String, func3: u32, func7: u32},
    OR{name: String, func3: u32},
    AND{name: String, func3: u32},
}

impl REncodeTypeInstruction{
    pub fn all() -> Vec<REncodeTypeInstruction> {
        vec![
            REncodeTypeInstruction::ADD {name: String::from("add"), func3: 0b000, func7: 0b0000000},
            REncodeTypeInstruction::SUB {name: String::from("sub"), func3: 0b000, func7: 0b0100000},
            REncodeTypeInstruction::SLL {name: String::from("sll"), func3: 0b001},
            REncodeTypeInstruction::SLT {name: String::from("slt"), func3: 0b010},
            REncodeTypeInstruction::SLTU {name: String::from("sltu"), func3: 0b011},
            REncodeTypeInstruction::XOR {name: String::from("xor"), func3: 0b100},
            REncodeTypeInstruction::SRL {name: String::from("srl"), func3: 0b101, func7: 0b0000000},
            REncodeTypeInstruction::SRA {name: String::from("sra"), func3: 0b101, func7: 0b0100000},
            REncodeTypeInstruction::OR {name: String::from("or"), func3: 0b110},
            REncodeTypeInstruction::AND {name: String::from("and"), func3: 0b111},
        ]
    }

    pub fn get_func3(&self) -> u32 {
        match self {
            REncodeTypeInstruction::ADD { func3, .. } => *func3,
            REncodeTypeInstruction::SUB { func3, .. } => *func3,
            REncodeTypeInstruction::SLL { func3, .. } => *func3,
            REncodeTypeInstruction::SLT { func3, .. } => *func3,
            REncodeTypeInstruction::SLTU { func3, .. } => *func3,
            REncodeTypeInstruction::XOR { func3, .. } => *func3,
            REncodeTypeInstruction::SRL { func3, .. } => *func3,
            REncodeTypeInstruction::SRA { func3, .. } => *func3,
            REncodeTypeInstruction::OR { func3, .. } => *func3,
            REncodeTypeInstruction::AND { func3, .. } => *func3,
        }
    }

    pub fn get_name(&self) -> &String {
        match self {
            REncodeTypeInstruction::ADD { name, .. } => name,
            REncodeTypeInstruction::SUB { name, .. } => name,
            REncodeTypeInstruction::SLL { name, .. } => name,
            REncodeTypeInstruction::SLT { name, .. } => name,
            REncodeTypeInstruction::SLTU { name, .. } => name,
            REncodeTypeInstruction::XOR { name, .. } => name,
            REncodeTypeInstruction::SRL { name, .. } => name,
            REncodeTypeInstruction::SRA { name, .. } => name,
            REncodeTypeInstruction::OR { name, .. } => name,
            REncodeTypeInstruction::AND { name, .. } => name,
        }
    }

    pub fn get_line_String(bytes: u32) -> String {
        let func3 = (bytes >> 11) & 0b111;
        let instruc = Self::all().into_iter().find(|instruction| instruction.get_func3() == func3);
        match instruc {
            None => return (&"Error type R").to_string(),
            Some(response) => {
                return response.get_name().to_string();
            }
        }
        
    }
}