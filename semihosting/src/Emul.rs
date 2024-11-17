use std::fs;
use std::io::{stdin,stdout,stderr,Write};

use crate::Instruction;
use crate::Cpu::Cpu;

pub struct Emul{
    cpu: Cpu,
    memoire: [u8; 512 * 1024],
    // stdin: &char,
    // stdout: &char,
    // stderr: &char,

}

impl Emul{

    pub fn init() -> Emul{
        return Self {
            cpu: Cpu::init(),
            memoire: [0b0; 512 * 1024],
            // stdin: &0x40000000,
            // stdout: &0x40000004,
            // stderr: &0x40000008,
        };
    }

    pub fn load_file(&mut self, file_path: &String){
        // LIRE UN FICHIER
        let contents = fs::read(file_path).unwrap();
    
        let taille_a_copier = contents.len().min(self.memoire.len());
    
        // Copier les données dans le tableau memoire
        self.memoire[..taille_a_copier].copy_from_slice(&contents[..taille_a_copier]);
    }

    pub fn decode_message(&self, bytes: u32, offset: u32) -> String{
        let opcode = bytes & 0b111_1111;
        match Instruction::instruction_line_String(bytes){
            Err(_err) => return String::from(&format!("instruction set error: invalid opcode: error value: 0x{:x} for {:08x} at offset {:08x}",opcode, bytes, offset)),
            Ok(response) => {
                return String::from(&format!("{:08x}: {response}", offset));
            }
        }
    }

    pub fn decode_memoire(&self){
        let mut offset = 0;
        for byte_pair in self.memoire.chunks(4) {
            let short = if byte_pair.len() == 4 {
                // Si nous avons un chunk complet de 4 octets
                u32::from_le_bytes([byte_pair[0], byte_pair[1], byte_pair[2], byte_pair[3]])
            } else {
                // Si nous avons un chunk partiel (moins de 4 octets), on complète avec des zéros devant
                let  padded = [0u8; 4];
                u32::from_le_bytes(padded)
            };
            println!("{}",self.decode_message(short, offset));
            offset = offset + 0b0100;
        }
    }

    pub fn get_next_instruction(&self) -> Result<u32,String>{
        let start = self.cpu.get_pc() as usize;
        let end = self.cpu.get_pc().wrapping_add(0b0100) as usize; 
        if start > self.memoire.len() || end > self.memoire.len() {
            return Err(String::from("end_of_file"));
        }
        return Ok(u32::from_le_bytes(self.memoire[start..end].try_into().expect("Slice with incorrect length")));
    }

    pub fn execute_next_instruction(&mut self) -> Result<(),String> {
        let instruc = match self.get_next_instruction() {
            Err(err) => return Err(err),
            Ok(response) => response,
        };
        // en fonction de l'instruction, execute mets à jour state->pc pour pointer vers
        // l'instruction suivante
        println!("{}",self.decode_message(instruc,self.cpu.get_pc()));
        return Instruction::execute_line_String(instruc, &mut self.cpu, &mut self.memoire);
    }
    
    pub fn emu_loop(&mut self) {
        // boucle infinie
        // PENSER A METTRE UNE FIN
        let end = loop {
            match self.execute_next_instruction(){
                Ok(_response) => {self.cpu.incr_bytes_pc(); ""},
                Err(error) => break error,
            };
        };

        if end != "end_of_file" {
            if end == "ebreak" && self.IsSemihosting(){
                self.start_semi_hosting();
            }else{
                self.emu_step_by_step_loop();
            }
        }else{
            self.decode_memoire();
        }
    }
    
    pub fn emu_step_by_step_loop(&mut self) {
        // boucle infinie
        // PENSER A METTRE UNE FIN
        let end = loop {
            self.cpu.show_cpu();
            let instruc = u32::from_le_bytes(self.memoire[self.cpu.get_pc() as usize..(self.cpu.get_pc()+4) as usize].try_into().expect("Slice with incorrect length"));
            println!("{}",self.decode_message(instruc,0b0));
            match Emul::input_user_debug_command().as_str(){
                "step" => {
                    self.cpu.incr_bytes_pc();
                    match self.execute_next_instruction(){
                        Ok(_response) => "next instruction good",
                        Err(_error) =>{"next instruction bug"},
                    }
                },
                "reset" =>  break "",
                "continue" => break "emu_loop",
                "exit" => break "",
                _ => "",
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
        // registre x10 pour l'action a executer
        let x10_cpu_register = self.cpu.get_regs_value_at(10);
        if x10_cpu_register == 0x04 {
            self.sys_write0();
        } else if x10_cpu_register == 0x03 {
            self.sys_writec();
        } else{
            
        }
        // registre x11 pour le character a afficher
    }

    pub fn sys_write0(&self){
        let mut x11_cpu_register = self.cpu.get_regs_value_at(11);
        let mut c = self.memoire[x11_cpu_register as usize];
        while c != 0{
            stderr().write(&[c]);
            x11_cpu_register = x11_cpu_register + 1;
            c = self.memoire[x11_cpu_register as usize];
        }
    }

    pub fn sys_writec(&self){
        let mut x11_cpu_register = self.cpu.get_regs_value_at(11);
        let mut c = self.memoire[x11_cpu_register as usize];
        while c != 0{
            stdout().write(&[c]);
            x11_cpu_register = x11_cpu_register + 1;
            c = self.memoire[x11_cpu_register as usize];
        }
    }
}