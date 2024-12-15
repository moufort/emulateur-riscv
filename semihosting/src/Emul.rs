use std::fs;
use std::io::{stdin,stdout,Write};

use crate::Instruction;
use crate::Cpu::Cpu;
use crate::Memory::Memory;

pub struct Emul{
    cpu: Cpu,
    memoire: Memory,
}

impl Emul{

    pub fn init(reset_address: u32, memory_size: u32) -> Emul{
        return Self {
            cpu: Cpu::init(reset_address),
            memoire: Memory::init(memory_size),
        };
    }

    pub fn load_file(&mut self, file_path: &String){
        // LIRE UN FICHIER
        let contents = fs::read(file_path).unwrap();
        let taille_a_copier = contents.len().min(self.memoire.capacity());
        // Copier les données dans le tableau memoire
        self.memoire.set_slice_of_memory(0,taille_a_copier as u32, &contents);
        // self.memoire.get_mutable_memory()[..taille_a_copier].copy_from_slice(&contents[..taille_a_copier]);
    }

    pub fn decode_message(&self, bytes: u32, offset: u32) -> String{
        let opcode = bytes & 0b111_1111;
        match Instruction::instruction_line_string(bytes){
            Err(_err) => return String::from(&format!("instruction set error: invalid opcode: error value: 0x{:x} for {:08x} at offset {:08x}",opcode, bytes, offset)),
            Ok(response) => {
                return String::from(&format!("{:08x}: {response}", offset));
            }
        }
    }

    // pub fn decode_memoire(&mut self){
    //     let mut offset = 0;
    //     for byte_pair in self.memoire.get_memory()[0 as usize..self.cpu.get_pc() as usize].chunks(4) {
    //         let short = if byte_pair.len() == 4 {
    //             // Si nous avons un chunk complet de 4 octets
    //             u32::from_le_bytes([byte_pair[0], byte_pair[1], byte_pair[2], byte_pair[3]])
    //         } else {
    //             // Si nous avons un chunk partiel (moins de 4 octets), on complète avec des zéros devant
    //             let  padded = [0u8; 4];
    //             u32::from_le_bytes(padded)
    //         };
    //         println!("{}",self.decode_message(short, offset));
    //         offset = offset + 0b0100;
    //     }
    // }

    pub fn get_next_instruction(&mut self) -> Result<u32,String>{
        let slice = match self.memoire.get_slice_of_memory(self.cpu.get_pc(),self.cpu.get_pc()+4) {
            Err(err) => return Err(err),
            Ok(response) => response.try_into().unwrap(),
        };
        return Ok(u32::from_le_bytes(slice));
    }

    pub fn execute_next_instruction(&mut self) -> Result<(),String> {
        let instruc = match self.get_next_instruction() {
            Err(err) => return Err(err),
            Ok(response) => response,
        };
        return Instruction::execute_line_String(instruc, &mut self.cpu, &mut self.memoire);
    }
    
    pub fn emu_loop(&mut self) {
        let end = loop {
            match self.execute_next_instruction(){
                Ok(_response) => {self.cpu.incr_bytes_pc(); ""},
                Err(error) => break error,
            };
        };
        if end != "out of file" {
            println!("{end}");
            if end == "ebreak" && self.IsSemihosting(){
                self.start_semi_hosting();
            }else{
                self.emu_step_by_step_loop();
            }
        }else{
            println!("NOUS SOMME SORTI DU VEC");
            // self.decode_memoire();
        }
    }
    
    pub fn emu_step_by_step_loop(&mut self) {
        let end = loop {
            self.cpu.show_cpu();
            match self.memoire.get_slice_of_memory(self.cpu.get_pc(),self.cpu.get_pc()+4) {
                Ok(response) => println!("{}",self.decode_message(u32::from_le_bytes(response.try_into().unwrap()),self.cpu.get_pc())),
                Err(error) => println!("{}",error),
            }
            match Emul::input_user_debug_command().as_str(){
                "step" => {
                    self.cpu.incr_bytes_pc();
                    match self.execute_next_instruction(){
                        Ok(_response) => "next instruction good",
                        Err(_error) =>{"next instruction bug"},
                    }
                },
                "reset" => {self.cpu.reset_pc(); ""},
                "continue" => break "emu_loop",
                "exit" => break "",
                cmd if cmd.starts_with("x/") => {
                    // Analyse de la commande `x/COUNT ADDRESS`
                    let parts: Vec<&str> = cmd[2..].split_whitespace().collect();
                    if parts.len() == 2 {
                        if let (Ok(count), Ok(address)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>()) {
                            for i in 0..count{
                                let temp_addr = address + (i * 4);
                                let slice = match self.memoire.get_slice_of_memory(temp_addr, temp_addr + 4){
                                    Ok(response) => {
                                        let short = u32::from_le_bytes([response[0], response[1], response[2], response[3]]);
                                        println!("{:x}",short);
                                    },
                                    Err(err) => println!("{err}"),
                                };
                            }
                        } else {
                            println!("Erreur : paramètres invalides pour la commande x/COUNT ADDRESS.");
                        }
                    } else {
                        println!("Usage : x/COUNT ADDRESS");
                    }
                    ""
                },
                _ => "invalid input",
            };
        };
    
        if end == "emu_loop" {
            self.emu_loop();
        }
    }
    
    pub fn input_user_debug_command() -> String {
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

    pub fn IsSemihosting(&mut self) -> bool{
        self.cpu.decr_bytes_pc();
        let mut instruc = match self.get_next_instruction() {
            Err(_err) => return false,
            Ok(response) => response,
        };
        let part1 = self.decode_message(instruc, 0) == "00000000: slli         x0, x0, 31    // 0x1f";
        self.cpu.incr_bytes_pc();
        self.cpu.incr_bytes_pc();
        instruc = match self.get_next_instruction() {
            Err(_err) => return false,
            Ok(response) => response,
        };
        self.cpu.decr_bytes_pc();
        let part2 = self.decode_message(instruc, 0) == "00000000: srai         x0, x0, 7    // 0x7";
        return part1 && part2
    }

    pub fn start_semi_hosting(&mut self){
        let mut x10_cpu_register = match self.cpu.get_regs_value_at(10){
            Ok(response) => response,
            Err(_err) => 0,
        };

        let mut x11_cpu_register = match self.cpu.get_regs_value_at(11){
            Ok(response) => response,
            Err(_err) => 0,
        };

        if x10_cpu_register == 0x101 {
            println!("All test pass");
        } else if x10_cpu_register == 0x102 {
            println!("Test {x11_cpu_register} didnt pass");
        }

        if x10_cpu_register == 0x03 || x10_cpu_register == 0x04{

            x10_cpu_register = x10_cpu_register << 0 | 0x40000 << 8;
            let mut c = self.memoire.read(x11_cpu_register);

            while c != 0{
                self.memoire.write(x10_cpu_register, c);
                x11_cpu_register = x11_cpu_register + 1;
                c = self.memoire.read(x11_cpu_register);
            }

        } else{
            
        }
    }
}