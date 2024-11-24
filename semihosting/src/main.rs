use std::env;
use std::fs;

mod Emul;
mod Instruction;
mod Cpu;
mod Memory;

fn main() {
    // Récupérer le 1er argument passé en paramètre
    let args: Vec<String> = env::args().collect();
    if args.len() > 1 && &args[1] == "-h" {
        show_help();
    } else {
        let file_path = &args[args.len() - 1];
        let mut emul = Emul::Emul::init();
        emul.load_file(file_path);
        emul.emu_loop();
    }
}

fn show_help(){
    let contents = fs::read_to_string("../res/disas_help.txt")
        .expect("Should have been able to read the file");
    println!("{contents}");
}