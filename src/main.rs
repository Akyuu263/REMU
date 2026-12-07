mod cpu;
mod dram;
mod bus;

use std::env;
use std::fs::File;
use std::io;
use std::io::Read;

use crate::cpu::*;

fn main() -> io::Result<()>{
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        panic!("Usage: REMU <filename>");
    }
    let mut file = File::open(&args[1])?;
    let mut code = Vec::new();
    file.read_to_end(&mut code)?;

    let mut cpu = Cpu::new(code);
    loop {
        let inst = match cpu.fetch() {
            Ok(inst) => inst,
            Err(_) => break,
        };

        cpu.pc += 4;

        match cpu.execute(inst) {
            Ok(_) => {},
            Err(_) => break,
        };
    }
    cpu.dump_registers();

    Ok(())
}
