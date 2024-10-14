mod IType;
mod RType;
mod SbType;
mod SType;
mod UjType;
mod UType;
use crate::Cpu;

pub fn get_line_String(bytes: u32) -> Result<String,String> {
    let opcode = bytes & 0b1111111;
    match opcode {
        // I Type
        0b0000011 => Ok(IType::get_line_String(bytes)),
        0b0001111 => Ok(IType::get_line_String(bytes)),
        0b0010011 => Ok(IType::get_line_String(bytes)),
        0b1100111 => Ok(IType::get_line_String(bytes)),
        0b1110011 => Ok(IType::get_line_String(bytes)),
        // R Type
        0b0110011 => Ok(RType::get_line_String(bytes)),
        // S Type
        0b0100011 => Ok(SType::get_line_String(bytes)),
        // Sb Type
        0b1100011 => Ok(SbType::get_line_String(bytes)),
        // U Type
        0b0010111 => Ok(UType::get_line_String(bytes)),
        0b0110111 => Ok(UType::get_line_String(bytes)),
        // Uj Type
        0b1101111 => Ok(UjType::get_line_String(bytes)),
        _ => Err(String::from("error")),
    }
}

pub fn instruction_line_String(bytes: u32) -> Result<String, String> {
    let instruct = get_line_String(bytes);
    // Utiliser avec un objet Result<> dans les fichiers instrucion pour faire un match avec possibilité de remonter l'erreur
    match instruct {
        Err(err) => Err(err),
        Ok(response) => {
            if response.eq(&String::from("error")) {
                return Err(response);
            }else {
                return Ok(response);
            }
        },
    }
}

pub fn execute_line_String(bytes: u32, cpu: Cpu, memoire: &[u8]) -> Result<String,String> {
    let opcode = bytes & 0b1111111;
    match opcode {
        // I Type
        0b0000011 => Ok(IType::execute(bytes, cpu, memoire)),
        0b0001111 => Ok(IType::execute(bytes, cpu, memoire)),
        0b0010011 => Ok(IType::execute(bytes, cpu, memoire)),
        0b1100111 => Ok(IType::execute(bytes, cpu, memoire)),
        0b1110011 => Ok(IType::execute(bytes, cpu, memoire)),
        // R Type
        0b0110011 => Ok(RType::execute(bytes, cpu, memoire)),
        // S Type
        0b0100011 => Ok(SType::execute(bytes, cpu, memoire)),
        // Sb Type
        0b1100011 => Ok(SbType::execute(bytes, cpu, memoire)),
        // U Type
        0b0010111 => Ok(UType::execute(bytes, cpu, memoire)),
        0b0110111 => Ok(UType::execute(bytes, cpu, memoire)),
        // Uj Type
        0b1101111 => Ok(UjType::execute(bytes, cpu, memoire)),
        _ => Err(String::from("error")),
    }
}