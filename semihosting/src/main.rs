use std::env;
use std::fs;
use std::process::exit;
use std::str::FromStr;

mod Emul;
mod Instruction;
mod Cpu;
mod Memory;

fn main() {
    let args: Vec<String> = env::args().collect();

    if let Some(index) = args.iter().position(|x| *x == String::from("-h")) {
        show_help();
        exit(0);
    }

    if let Some(index) = args.iter().position(|x| *x == String::from("-V")) {
        println!("Version 0.1.0");
        exit(0);
    }

    let mut memory_size = 512;
    if let Some(index) = args.iter().position(|x| *x == String::from("-m")) {
        match u32::from_str(&args[index + 1]){
            Ok(response) => memory_size = response,
            Err(err) => {println!("{}",err); exit(1)},
        };
    }

    let mut reset_address = 0;
    if let Some(index) = args.iter().position(|x| *x == String::from("-r")) {
        match u32::from_str(&args[index + 1]){
            Ok(response) => reset_address = response,
            Err(err) => {println!("{}",err); exit(1)},
        };
    }

    // let file_path = &args[args.len() - 1];
    // let mut emul = Emul::Emul::init(reset_address,memory_size);
    // emul.load_file(file_path);
    // emul.emu_loop();
}

// A AJOUTER :
// -  -i start debug
// -  -t generate trace file


fn show_help(){
    let contents = fs::read_to_string("../res/disas_help.txt")
        .expect("Should have been able to read the file");
    println!("{contents}");
}