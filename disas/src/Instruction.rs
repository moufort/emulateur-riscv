mod IType;
mod RType;
mod SbType;
mod SType;
mod UjType;
mod UType;

pub fn get_line_String(bytes: u32) -> String {
    let opcode = bytes & 0b1111111;
    match opcode {
        // I Type
        0b0000011 => IType::get_line_String(bytes),
        0b0001111 => IType::get_line_String(bytes),
        0b0010011 => IType::get_line_String(bytes),
        0b1100111 => IType::get_line_String(bytes),
        0b1110011 => IType::get_line_String(bytes),
        // R Type
        0b0110011 => RType::get_line_String(bytes),
        // S Type
        0b0100011 => SType::get_line_String(bytes),
        // Sb Type
        0b1100011 => SbType::get_line_String(bytes),
        // U Type
        0b0010111 => UType::get_line_String(bytes),
        0b0110111 => UType::get_line_String(bytes),
        // Uj Type
        0b1101111 => UjType::get_line_String(bytes),
    }
}

pub fn instruction_line_String(bytes: u32) -> Result<String, _> {
    let instruct = get_line_String(bytes);
    // Utiliser avec un objet Result<> dans les fichiers instrucion pour faire un match avec possibilité de remonter l'erreur
    match instruct {
        None => Err(),
        Some(response) => Ok(response)
    }
}