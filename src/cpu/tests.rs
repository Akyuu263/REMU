use super::*;

mod arithmetic;
mod branch;
mod csr;
mod encoder;
mod jump;
mod memory;
mod program;
mod shift;

use encoder::*;

fn new_cpu() -> Cpu {
    Cpu::new(vec![])
}

fn cpu_with(insts: &[u64]) -> Cpu {
    let code = insts
        .iter()
        .flat_map(|&inst| (inst as u32).to_le_bytes())
        .collect();

    Cpu::new(code)
}

fn run_steps(cpu: &mut Cpu, steps: usize) {
    for _ in 0..steps {
        cpu.step().unwrap();
    }
}

