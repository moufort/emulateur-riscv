use std::env;
use std::fs;
use std::io::{stdin,stdout,Write};

mod Instruction;
mod Cpu;
use crate::Cpu::Cpu as OtherCpu;

fn main() {
    // Récupérer le 1er argument passé en paramètre
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 && &args[1] == "-h" {
        show_help();
    } else {
        let file_path = &args[args.len() - 1];
        init_emul(file_path);
    }
}

fn init_emul(file_path: &String){


    let mut memoire: [u8; 512 * 1024] = [0b0; 512 * 1024];
    let mut cpu = OtherCpu::init();
    // LIRE UN FICHIER
    let contents = fs::read(file_path).unwrap();

    let taille_a_copier = contents.len().min(memoire.len());

    // Copier les données dans le tableau memoire
    memoire[..taille_a_copier].copy_from_slice(&contents[..taille_a_copier]);

    emu_loop(&mut cpu, &mut memoire);
}

fn decode_file(memoire: &mut [u8]){
    let mut offset = 0b0000;

    for byte_pair in memoire.chunks(4) {
        let short = if byte_pair.len() == 4 {
            // Si nous avons un chunk complet de 4 octets
            u32::from_le_bytes([byte_pair[0], byte_pair[1], byte_pair[2], byte_pair[3]])
        } else {
            // Si nous avons un chunk partiel (moins de 4 octets), on complète avec des zéros devant
            let  padded = [0u8; 4];
            u32::from_le_bytes(padded)
        };
        if short == 0 {break}
        decode_message(short, offset);
        offset = offset + 0b0100;
    }
}

fn decode_message(bytes: u32, offset: u32){
    let opcode = bytes & 0b111_1111;
    match Instruction::instruction_line_String(bytes){
        Err(_err) => println!("instruction set error: invalid opcode: error value: 0x{:x} for {:08x} at offset {:08x}",opcode, bytes, offset),
        Ok(response) => {
            println!("{:08x}: {response}", offset);
        }
    }
}

fn show_help(){
    let contents = fs::read_to_string("../res/disas_help.txt")
        .expect("Should have been able to read the file");
    println!("{contents}");
}

fn execute_next_instruction(cpu: &mut OtherCpu, memoire: &mut [u8]) -> Result<(),String> {
    let start = cpu.get_pc() as usize;
    let end = cpu.get_pc().wrapping_add(0b0100) as usize; 
    if start > memoire.len() || end > memoire.len() {
        return Err(String::from("end_of_file"));
    }
    let instruc = u32::from_le_bytes(memoire[start..end].try_into().expect("Slice with incorrect length"));
    cpu.incr_bytes_pc();
    // en fonction de l'instruction, execute mets à jour state->pc pour pointer vers
    // l'instruction suivante
    return Instruction::execute_line_String(instruc, cpu, memoire);
}

fn emu_loop(cpu: &mut OtherCpu, memoire: &mut [u8]) {
    // boucle infinie
    // PENSER A METTRE UNE FIN
    let end = loop {
        match execute_next_instruction(cpu, memoire){
            Ok(_response) => "",
            Err(error) => break error,
        };
    };

    if end != "end_of_file" {
        emu_step_by_step_loop(cpu,memoire);
    }else{
        decode_file(memoire);
    }
}

fn emu_step_by_step_loop(cpu: &mut OtherCpu, memoire: &mut [u8]) {
    // boucle infinie
    // PENSER A METTRE UNE FIN
    let end = loop {
        cpu.show_cpu();
        let instruc = u32::from_le_bytes(memoire[cpu.get_pc() as usize..(cpu.get_pc()+4) as usize].try_into().expect("Slice with incorrect length"));
        decode_message(instruc,0b0);
        let test = match input_user_debug_command().as_str(){
            "step" => {
                match execute_next_instruction(cpu, memoire){
                    Ok(_response) => "next instruction good",
                    Err(error) =>{"next instruction bug"},
                }
            },
            "reset" =>  break "",
            "continue" => break "emu_loop",
            "exit" => break "",
            _ => "",
        };
    };

    if end == "emu_loop" {
        emu_loop(cpu,memoire);
    }
}

fn input_user_debug_command() -> String {
    let mut s=String::new();
    print!("Please enter some text: ");
    let _=stdout().flush();
    stdin().read_line(&mut s).expect("Did not enter a correct string");
    if let Some('\n')=s.chars().next_back() {
        s.pop();
    }
    if let Some('\r')=s.chars().next_back() {
        s.pop();
    }
    return s;
}