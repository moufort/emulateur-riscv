use std::env;
use std::fs;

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

fn emu_loop(cpu: &mut OtherCpu, memoire: &mut [u8]) {
    // boucle infinie
    loop {
        let start = cpu.get_pc() as usize;
        let end = cpu.get_pc().wrapping_add(0b0100) as usize; 
        cpu.set_pc(u32::from_le_bytes(memoire[start..end].try_into().expect("Slice with incorrect length")));
        // en fonction de l'instruction, execute mets à jour state->pc pour pointer vers
        // l'instruction suivante
        Instruction::execute_line_String(cpu.get_pc(), cpu, memoire);
    }
}