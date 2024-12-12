mod IType;
mod RType;
mod SbType;
mod SType;
mod UjType;
mod UType;
use crate::Cpu::Cpu as OtherCpu;
use crate::Memory::Memory;

pub fn get_line_string(bytes: u32) -> Result<String,String> {
    match bytes & 0b1111111 {
        0b0000011 | 0b0001111 | 0b0010011 |0b1100111 |0b1110011 => Ok(IType::get_line_string(bytes)),// I Type
        0b0110011 => Ok(RType::get_line_string(bytes)),// R Type
        0b0100011 => Ok(SType::get_line_string(bytes)),// S Type
        0b1100011 => Ok(SbType::get_line_string(bytes)),// Sb Type
        0b0010111 | 0b0110111 => Ok(UType::get_line_string(bytes)),// U Type
        0b1101111 => Ok(UjType::get_line_string(bytes)),// Uj Type
        0b0000000 => {match bytes == 0 {
            _True => return Err(String::from("end_of_file")),
        }},
        _ => Err(String::from("invalid opcode")),
    }
}

pub fn instruction_line_string(bytes: u32) -> Result<String, String> {
    match get_line_string(bytes) {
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

pub fn execute_line_String(bytes: u32, cpu: &mut OtherCpu, memoire: &mut Memory) -> Result<(),String> {
    match bytes & 0b1111111 {
        0b0000011 | 0b0001111 | 0b0010011 |0b1100111 |0b1110011 => IType::execute(bytes, cpu, memoire),// I Type
        0b0110011 => RType::execute(bytes, cpu),// R Type
        0b0100011 => SType::execute(bytes, cpu, memoire),// S Type
        0b1100011 => SbType::execute(bytes, cpu),// Sb Type
        0b0010111 | 0b0110111 => UType::execute(bytes, cpu),// U Type
        0b1101111 => UjType::execute(bytes, cpu),// Uj Type
        0b0000000 => {match bytes == 0 {
            _True => return Err(String::from("end_of_file")),
        }},
       _ => Err(String::from("invalid opcode")),
    }
}