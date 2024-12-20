use std::env;
use std::fs;
use std::process::exit;
use std::str::FromStr;
use std::path::Path;

mod Emul;
mod Instruction;
mod Cpu;
mod Memory;

fn main() {
    let args: Vec<String> = env::args().collect();

    if let Some(_) = args.iter().position(|x| *x == String::from("-h")) {
        show_help();
        exit(0);
    }

    if let Some(_) = args.iter().position(|x| *x == String::from("-V")) {
        println!("Version 0.1.0");
        exit(0);
    }

    let mut memory_size = 512;
    if let Some(index) = args.iter().position(|x| *x == String::from("-m")) {
        match u32::from_str(&args[index + 1]){
            Ok(response) => memory_size = response,
            Err(err) => {println!("{} {}",&args[index + 1],err); exit(1)},
        };
    }

    let mut reset_address = 0;
    if let Some(index) = args.iter().position(|x| *x == String::from("-r")) {
        match u32::from_str(&args[index + 1]){
            Ok(response) => reset_address = response,
            Err(err) => {println!("{} {}",&args[index + 1],err); exit(1)},
        };
    }

    let mut emul = Emul::Emul::init(reset_address,memory_size);
    
    let file_path = &args[args.len() - 1];
    if Path::new(file_path).exists() {
        emul.load_file(file_path);
    }else{
        eprintln!("Le fichier {} n'existe pas", file_path);
        exit(1);
    }

    // if let Some(_) = args.iter().position(|x| *x == String::from("-i")) {
    //     emul.emu_step_by_step_loop();
    // }else{
    //     emul.emu_loop();
    // }

    if let Some(index) = args.iter().position(|x| *x == String::from("-t")) {
        match fs::write(args[index + 1].clone(), emul.decode_memoire()){
            Ok(_) => (),
            Err(err) => {eprintln!("{} \n {}", args[index + 1],err);exit(1)},
        }
    }
   
}

fn show_help(){
    let contents = fs::read_to_string("../res/disas_help.txt")
        .expect("Should have been able to read the file");
    println!("{contents}");
}