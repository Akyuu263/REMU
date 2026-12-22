mod cpu;
mod dram;
mod bus;
mod trap;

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
    while cpu.step().is_ok() {}
    cpu.dump_registers();
    cpu.dump_csrs();

    Ok(())
}
