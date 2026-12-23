use std::fmt::Write;

use crate::bus::*;
use crate::dram::*;
use crate::trap::*;

// Machine-level CSRs.
/// Machine thread ID.
pub const MHARTID: usize = 0xf14;
/// Machine status register.
pub const MSTATUS: usize = 0x300;
/// Machine exception delefation register.
pub const MEDELEG: usize = 0x302;
/// Machine interrupt delefation register.
pub const MIDELEG: usize = 0x303;
/// Machine interrupt-enable register.
pub const MIE: usize = 0x304;
/// Machine trap-handler base address.
pub const MTVEC: usize = 0x305;
/// Machine counter enable.
pub const MCOUNTEREN: usize = 0x306;
/// Scratch register for machine trap handlers.
pub const MSCRATCH: usize = 0x340;
/// Machine exception program counter.
pub const MEPC: usize = 0x341;
/// Machine trap cause.
pub const MCAUSE: usize = 0x342;
/// Machine bad address or instruction.
pub const MTVAL: usize = 0x343;
/// Machine interrupt pending.
pub const MIP: usize = 0x344;

// Supervisor-level CSRs.
/// Supervisor status register.
pub const SSTATUS: usize = 0x100;
/// Supervisor interrupt-enable register.
pub const SIE: usize = 0x104;
/// Supervisor trap handler base address.
pub const STVEC: usize = 0x105;
/// Scratch register for supervisor trap handlers.
pub const SSCRATCH: usize = 0x140;
/// Supervisor exception program counter.
pub const SEPC: usize = 0x141;
/// Supervisor trap cause.
pub const SCAUSE: usize = 0x142;
/// Supervisor bad address or instruction.
pub const STVAL: usize = 0x143;
/// Supervisor interrupt pending.
pub const SIP: usize = 0x144;
/// Supervisor address translation and protection.
pub const SATP: usize = 0x180;

#[derive(Debug, PartialEq, Eq, PartialOrd, Clone, Copy)]
pub enum Mode {
    User = 0b00,
    Supervisor = 0b01,
    Machine = 0b11,
}

pub struct Cpu {
    pub regs: [u64; 32],
    pub pc: u64,
    pub mode: Mode,
    pub csrs: [u64; 4096],
    pub bus: Bus,
}

fn decode_rd(inst: u64) -> usize { 
    ((inst >> 7) & 0x1f) as usize
}

fn decode_funct3(inst: u64) -> u64 { 
    (inst >> 12) & 0x7
}

fn decode_rs1(inst: u64) -> usize { 
    ((inst >> 15) & 0x1f) as usize
}

fn decode_rs2(inst: u64) -> usize { 
    ((inst >> 20) & 0x1f) as usize
}

fn decode_funct7(inst: u64) -> u64 { 
    (inst >> 25) & 0x7f
}

fn decode_i(inst: u64) -> u64 { // imm[11:0] = inst[31:20]
    ((inst as i32 as i64) >> 20) as u64
}

fn decode_u(inst: u64) -> u64 { // imm[19:0] = inst[31:12], imm << 12
    (inst & 0xfffff000) as i32 as i64 as u64
}

impl Cpu {
    pub fn new(binary: Vec<u8>) -> Self {
        let mut regs = [0; 32];
        regs[2] = DRAM_BASE + DRAM_SIZE;

        Self {
            regs,
            pc: DRAM_BASE,
            mode: Mode::Machine,
            csrs: [0; 4096],
            bus: Bus::new(binary),
        }
    }

    pub fn step(&mut self) -> Result<(), ()> {
        let inst = self.fetch()?;
        let next_pc = self.execute(inst)?;
        self.pc = next_pc;
        Ok(())
    }

    pub fn dump_registers(&self) {
        let mut output = String::from("");
        let abi = [
            "zero", " ra ", " sp ", " gp ", " tp ", " t0 ", " t1 ", " t2 ", 
            " s0 ", " s1 ", " a0 ", " a1 ", " a2 ", " a3 ", " a4 ", " a5 ",
            " a6 ", " a7 ", " s2 ", " s3 ", " s4 ", " s5 ", " s6 ", " s7 ",
            " s8 ", " s9 ", " s10", " s11", " t3 ", " t4 ", " t5 ", " t6 ",
        ];
        writeln!(
            output,
            "-------------------------------------------------------------------------------------------------------------------------")
        .unwrap();
        for i in (0..32).step_by(4) {
            writeln!(
                output,
                "x{:02}({})={:>#18x} | x{:02}({})={:>#18x} | x{:02}({})={:>#18x} | x{:02}({})={:>#18x}",
                i, abi[i], self.regs[i],
                i + 1, abi[i + 1], self.regs[i + 1],
                i + 2, abi[i + 2], self.regs[i + 2],
                i + 3, abi[i + 3], self.regs[i + 3],
).unwrap();
        }
        writeln!(
            output,
            "-------------------------------------------------------------------------------------------------------------------------")
        .unwrap();
        println!("{}", output);
    }

    pub fn dump_csrs(&self) {
        let mut output = String::from("");
        writeln!(
            output,
            "-----------------------------------------------------------------------------------------------------------")
        .unwrap();
        writeln!(
            output,
            "mstatus={:>#18x} | mtvec={:>#18x} | mepc={:>#18x} | mcause={:>#18x}",
            self.load_csr(MSTATUS),
            self.load_csr(MTVEC),
            self.load_csr(MEPC),
            self.load_csr(MCAUSE),
        ).unwrap();
        writeln!(
            output,
            "sstatus={:>#18x} | stvec={:>#18x} | sepc={:>#18x} | scause={:>#18x}",
            self.load_csr(SSTATUS),
            self.load_csr(STVEC),
            self.load_csr(SEPC),
            self.load_csr(SCAUSE),
        ).unwrap();
        writeln!(
            output,
            "-----------------------------------------------------------------------------------------------------------")
        .unwrap();
        println!("{}", output);
    }

    pub fn load_csr(&self, addr: usize) -> u64 {
        match addr {
            SIE => self.csrs[MIE] & self.csrs[MIDELEG],
            _ => self.csrs[addr],
        }
    }

    pub fn store_csr(&mut self, addr: usize, value: u64) {
        match addr {
            SIE => {
                self.csrs[MIE] =
                    (self.csrs[MIE] & !self.csrs[MIDELEG]) | (value & self.csrs[MIDELEG]);
            }
            _ => self.csrs[addr] = value,
        }
    }

    pub fn load(&mut self, addr: u64, size: u64) -> Result<u64, Exception> {
        self.bus.load(addr, size)
    }

    pub fn store(&mut self, addr: u64, size: u64, value: u64) -> Result<(), Exception> {
        self.bus.store(addr, size, value)
    }

    pub fn fetch(&self) -> Result<u64, ()> {
        match self.bus.load(self.pc, 32) {
            Ok(inst) => Ok(inst),
            Err(e) => {
                e.take_trap(&mut self);

            }
        }
    }

    pub fn execute(&mut self, inst: u64) -> Result<u64, ()> {
        let opcode = inst & 0x7f;
        let mut next_pc = self.pc.wrapping_add(4);

        // I-type：inst[31:20]，sign extend
        // S-type：inst[31:25] | inst[11:7]，sign extend
        // B-type：inst[31] | inst[7] | inst[30:25] | inst[11:8] | 0
        // U-type：inst[31:12] << 12
        // J-type：inst[31] | inst[19:12] | inst[20] | inst[30:21] | 0

        // 31        25 24    20 19    15 14  12 11     7 6      0
        // +-----------+--------+--------+------+--------+--------+
        // |  funct7   |  rs2   |  rs1   |funct3|   rd   | opcode |  R-type (Register-to-Register)
        // +-----------+--------+--------+------+--------+--------+
        // |      imm[11:0]     |  rs1   |funct3|   rd   | opcode |  I-type (Immediate / Load / JALR)
        // +-----------+--------+--------+------+--------+--------+
        // | imm[11:5] |  rs2   |  rs1   |funct3|imm[4:0]| opcode |  S-type (Store)
        // +-----------+--------+--------+------+--------+--------+
        // |imm[12|10:5]| rs2   |  rs1   |funct3|imm[4:1|11]|opcode|  B-type (Conditional branches)
        // +--------------------+--------+------+--------+--------+
        // |         imm[31:12]                 |   rd   | opcode |  U-type (LUI / AUIPC)
        // +------------------------------------+--------+--------+
        // |      imm[20|10:1|11|19:12]         |   rd   | opcode |  J-type (JAL)
        // +------------------------------------+--------+--------+

        // (I-type)
        // 11  10  9   8  7                      0
        // +---+---+---+---+----------------------+
        // |  R/W  | Priv  |      CSR Index       |
        // +---+---+---+---+----------------------+

        match opcode {
            0x03 => self.execute_load(inst)?,
            0x13 => self.execute_op_imm(inst)?,
            0x1b => self.execute_op_imm_32(inst)?,
            0x17 | 0x37 => self.execute_lui_auipc(inst)?,
            0x23 => self.execute_store(inst)?,
            0x2f => self.execute_atomic(inst)?,
            0x33 => self.execute_op(inst)?,
            0x3b => self.execute_op_32(inst)?,
            0x63 => next_pc = self.execute_branch(inst)?,
            0x67 => next_pc = self.execute_jalr(inst)?,
            0x6f => next_pc = self.execute_jal(inst)?,
            0x73 => next_pc = self.execute_system(inst)?,
            _ => {
                dbg!(format!("not implemented yet: opcode {:#x}", opcode));
                return Err(());
            }
        }
        self.regs[0] = 0;
        Ok(next_pc)
    }

    // Load：I-type
    fn execute_load(&mut self, inst: u64) -> Result<(), ()> { 
        let opcode = inst & 0x7f;
        let rd = decode_rd(inst);
        let funct3 = decode_funct3(inst);
        let rs1 = decode_rs1(inst);

        let imm = decode_i(inst);
        let addr = self.regs[rs1].wrapping_add(imm);

        match funct3 {
            0x0 => {
                // lb
                let val = self.load(addr, 8)?;
                self.regs[rd] = val as i8 as i64 as u64;
            }
            0x1 => {
                // lh
                let val = self.load(addr, 16)?;
                self.regs[rd] = val as i16 as i64 as u64;
            }
            0x2 => {
                // lwc
                let val = self.load(addr, 32)?;
                self.regs[rd] = val as i32 as i64 as u64;
            }
            0x3 => {
                // ld
                let val = self.load(addr, 64)?;
                self.regs[rd] = val;
            }
            0x4 => {
                // lbu
                let val = self.load(addr, 8)?;
                self.regs[rd] = val;
            }
            0x5 => {
                // lhu
                let val = self.load(addr, 16)?;
                self.regs[rd] = val;
            }
            0x6 => {
                // lwu
                let val = self.load(addr, 32)?;
                self.regs[rd] = val;
            }
            _ => {
                println!(
                    "not implemented yet: opcode {:#x} funct3 {:#x}",
                    opcode, funct3
                );
                return Err(());
            }
        }

        Ok(())
    }

    // Immediate(short): I-type
    fn execute_op_imm(&mut self, inst: u64) -> Result<(), ()> { 
        let rd = decode_rd(inst);
        let funct3 = decode_funct3(inst);
        let rs1 = decode_rs1(inst);
        let funct7 = decode_funct7(inst);

        let imm = decode_i(inst);
        let shamt = (imm & 0x3f) as u32;
        let v_rs1 = self.regs[rs1];

        match funct3 {
            0x0 => {
                // addi
                self.regs[rd] = v_rs1.wrapping_add(imm);
            }
            0x1 => {
                // slli
                self.regs[rd] = v_rs1 << shamt;
            }
            0x2 => {
                // slti
                self.regs[rd] = if (v_rs1 as i64) < (imm as i64) { 1 } else { 0 };
            }
            0x3 => {
                // sltiu
                self.regs[rd] = if v_rs1 < imm { 1 } else { 0 };
            }
            0x4 => {
                // xori
                self.regs[rd] = v_rs1 ^ imm;
            }
            0x5 => {
                match funct7 >> 1 {
                    // srli
                    0x00 => {
                        self.regs[rd] = v_rs1.wrapping_shr(shamt);
                    }
                    // srai
                    0x10 => {
                        self.regs[rd] = (v_rs1 as i64).wrapping_shr(shamt) as u64;
                    }
                    _ => {}
                }
            }
            0x6 => {
                // ori
                self.regs[rd] = v_rs1 | imm;
            }
            0x7 => {
                // andi
                self.regs[rd] = v_rs1 & imm;
            }
            _ => {}
        }

        Ok(())
    }

    // 32w
    fn execute_op_imm_32(&mut self, inst: u64) -> Result<(), ()> { 
        let opcode = inst & 0x7f;
        let rd = decode_rd(inst);
        let funct3 = decode_funct3(inst);
        let rs1 = decode_rs1(inst);
        let funct7 = decode_funct7(inst);

        let imm = decode_i(inst);
        let shamt = (imm & 0x3f) as u32;
        let v_rs1 = self.regs[rs1];

        match funct3 {
            0x0 => {
                // addiw
                self.regs[rd] = v_rs1.wrapping_add(imm) as i32 as i64 as u64;
            }
            0x1 => {
                // slliw
                self.regs[rd] = v_rs1.wrapping_shl(shamt) as i32 as i64 as u64;
            }
            0x5 => {
                match funct7{
                    // srliw
                    0x00 => {
                        self.regs[rd] = (v_rs1 as u32).wrapping_shr(shamt) as i32 as i64 as u64;
                    }
                    // sraiw
                    0x20 => {
                        self.regs[rd] = (v_rs1 as i32).wrapping_shr(shamt) as i64 as u64;
                    }
                    _ => {
                        println!(
                            "not implemented yet: opcode {:#x} funct7 {:#x}",
                            opcode, funct7
                        );
                        return Err(());
                    }
                }
            }
            _ => {
                println!(
                    "not implemented yet: opcode {:#x} funct7 {:#x}",
                    opcode, funct3
                );
                return Err(());
            }
        }

        Ok(())
    }

    // AUIPC, LUI: U-type
    fn execute_lui_auipc(&mut self, inst: u64) -> Result<(), ()> { 
        let opcode = inst & 0x7f;
        let rd = decode_rd(inst);

        let imm = decode_u(inst);

        match opcode {
            0x17 => { 
                // auipc
                self.regs[rd] = self.pc.wrapping_add(imm);
            }
            0x37 => { 
                // lui
                self.regs[rd] = imm;
            }
            _ => {}
        }

        Ok(())
    }

    // Store: S-type
    fn execute_store(&mut self, inst: u64) -> Result<(), ()> {
        let funct3 = decode_funct3(inst);
        let rs1 = decode_rs1(inst);
        let rs2 = decode_rs2(inst);

        let imm = (((inst & 0xfe000000) as i32 as i64 >> 20) as u64) 
            | ((inst >> 7) & 0x1f);
        let v_rs1 = self.regs[rs1];
        let v_rs2 = self.regs[rs2];
        let addr = v_rs1.wrapping_add(imm);

        match funct3 {
            0x0 => {
                // sb
                self.store(addr, 8, v_rs2)?;
            }
            0x1 => {
                // sh
                self.store(addr, 16, v_rs2)?;
            }
            0x2 => {
                // sw
                self.store(addr, 32, v_rs2)?;
            }
            0x3 => {
                // sd
                self.store(addr, 64, v_rs2)?;
            }
            _ => {}
        }

        Ok(())
    }

    // RV64A: "A" standard extension for atomic instructions
    fn execute_atomic(&mut self, inst: u64) -> Result<(), ()> {
        let opcode = inst & 0x7f;
        let rd = decode_rd(inst);
        let funct3 = decode_funct3(inst);
        let rs1 = decode_rs1(inst);
        let rs2 = decode_rs2(inst);
        let funct7 = decode_funct7(inst);
        let funct5 = (funct7 & 0b1111100) >> 2;
        let _aq = (funct7 & 0b0000010) >> 1;
        let _rl = funct7 & 0b0000001;

        let v_rs1 = self.regs[rs1];
        let v_rs2 = self.regs[rs2];
        match (funct3, funct5) {
            (0x2, 0x00) => {
                // amoadd.w
                let t = self.load(v_rs1, 32)?;
                self.store(v_rs1, 32, t.wrapping_add(v_rs2))?;
                self.regs[rd] = t;
            }
            (0x3, 0x00) => {
                // amoadd.d
                let t = self.load(v_rs1, 64)?;
                self.store(v_rs1, 64, t.wrapping_add(v_rs2))?;
                self.regs[rd] = t;
            }
            (0x2, 0x01) => {
                // amoswap.w
                let t = self.load(v_rs1, 32)?;
                self.store(v_rs1, 32, v_rs2)?;
                self.regs[rd] = t;
            }
            (0x3, 0x01) => {
                // amoswap.d
                let t = self.load(v_rs1, 64)?;
                self.store(v_rs1, 64, v_rs2)?;
                self.regs[rd] = t;
            }
            _ => {
                println!(
                    "not implemented yet: opcode {:#x} funct3 {:#x} funct7 {:#x}",
                    opcode, funct3, funct7
                );
                return Err(());
            }
        }

        Ok(())
    }

    // Register-to-Registor： R-type
    fn execute_op(&mut self, inst: u64) -> Result<(), ()> { 
        let rd = decode_rd(inst);
        let funct3 = decode_funct3(inst);
        let rs1 = decode_rs1(inst);
        let rs2 = decode_rs2(inst);
        let funct7 = decode_funct7(inst);

        let v_rs1 = self.regs[rs1];
        let v_rs2 = self.regs[rs2];
        let shamt = (v_rs2 & 0x3f) as u32;

        match (funct3, funct7) {
            (0x0, 0x00) => {
                // add
                self.regs[rd] = v_rs1.wrapping_add(v_rs2);
            }
            (0x0, 0x01) => {
                // mul
                self.regs[rd] = v_rs1.wrapping_mul(v_rs2);
            }
            (0x0, 0x20) => {
                // sub
                self.regs[rd] = v_rs1.wrapping_sub(v_rs2);
            }
            (0x1, 0x00) => {
                // sll
                self.regs[rd] = v_rs1.wrapping_shl(shamt);
            }
            (0x2, 0x00) => {
                // slt
                self.regs[rd] = if (v_rs1 as i64) < (v_rs2 as i64) { 1 } else { 0 };
            }
            (0x3, 0x00) => {
                // sltu
                self.regs[rd] = if v_rs1 < v_rs2 { 1 } else { 0 };
            }
            (0x4, 0x00) => {
                // xor
                self.regs[rd] = v_rs1 ^ v_rs2;
            }
            (0x5, 0x00) => {
                // srl
                self.regs[rd] = v_rs1.wrapping_shr(shamt);
            }
            (0x5, 0x20) => {
                // sra
                self.regs[rd] = (v_rs1 as i64).wrapping_shr(shamt) as u64;
            }
            (0x6, 0x00) => {
                // or
                self.regs[rd] = v_rs1 | v_rs2;
            }
            (0x7, 0x00) => {
                // and
                self.regs[rd] = v_rs1 & v_rs2;
            }
            _ => {
                println!("unimplemented: opcode 0x33 funct3={:#x} funct7={:#x}", funct3, funct7);
                return Err(());
            }
        }

        Ok(())
    }

    // 32w
    fn execute_op_32(&mut self, inst: u64) -> Result<(), ()> {
        let rd = decode_rd(inst);
        let funct3 = decode_funct3(inst);
        let rs1 = decode_rs1(inst);
        let rs2 = decode_rs2(inst);
        let funct7 = decode_funct7(inst);

        let v_rs1 = self.regs[rs1];
        let v_rs2 = self.regs[rs2];
        let shamt = (v_rs2 & 0x1f) as u32;

        match (funct3, funct7) {
            (0x0, 0x00) => {
                // addw
                self.regs[rd] = v_rs1.wrapping_add(v_rs2) as i32 as i64 as u64;
            }
            (0x0, 0x20) => {
                // subw
                self.regs[rd] = v_rs1.wrapping_sub(v_rs2) as i32 as i64 as u64;
            }
            (0x1, 0x00) => {
                // sllw
                self.regs[rd] = v_rs1.wrapping_shl(shamt) as i32 as i64 as u64;
            }
            (0x5, 0x00) => {
                // srlw
                self.regs[rd] = (v_rs1 as u32).wrapping_shr(shamt) as i32 as i64 as u64;
            }
            (0x5, 0x20) => {
                // sraw
                self.regs[rd] = (v_rs1 as i32).wrapping_shr(shamt) as u64;
            }
            _ => {
                println!("unimplemented: opcode 0x33 funct3={:#x} funct7={:#x}", funct3, funct7);
                return Err(());
            }
        }

        Ok(())
    }

    // Conditional branches: B-type
    fn execute_branch(&mut self, inst: u64) -> Result<u64, ()> {
        let opcode = inst & 0x3f;
        let funct3 = decode_funct3(inst);
        let rs1 = decode_rs1(inst);
        let rs2 = decode_rs2(inst);

        let imm = (((inst & 0x80000000) as i32 as i64 >> 19) as u64)
            | ((inst & 0x80) << 4)
            | ((inst >> 20) & 0x7e0)
            | ((inst >> 7) & 0x1e);
        let v_rs1 = self.regs[rs1];
        let v_rs2 = self.regs[rs2];

        let taken = match funct3 {
            0x0 => v_rs1 == v_rs2, // beq
            0x1 => v_rs1 != v_rs2, // bne
            0x4 => (v_rs1 as i64) < (v_rs2 as i64), // blt
            0x5 => (v_rs1 as i64) >= (v_rs2 as i64), // bge
            0x6 => v_rs1 < v_rs2, // bltu
            0x7 => v_rs1 >= v_rs2, // bgeu
            _ => {
                println!(
                    "not implemented yet: opcode {:#x} funct3 {:#x}",
                    opcode, funct3
                );
                return Err(());
            }
        };
        
        if taken {
            Ok(self.pc.wrapping_add(imm))
        } else {
            Ok(self.pc.wrapping_add(4))
        }
    }

    // JAL: J-type
    fn execute_jal(&mut self, inst: u64) -> Result<u64, ()> {
        let rd = decode_rd(inst);

        let imm = (((inst & 0x80000000) as i32 as i64 >> 11) as u64)
            | (inst & 0xff000)
            | ((inst >> 9) & 0x800)
            | ((inst >> 20) & 0x7fe);

        self.regs[rd] = self.pc.wrapping_add(4);

        Ok(self.pc.wrapping_add(imm))
    }

    // JALR: I-type
    fn execute_jalr(&mut self, inst: u64) -> Result<u64, ()> {
        let rd = decode_rd(inst);
        let rs1 = decode_rs1(inst);
        let imm = decode_i(inst);

        let target = self.regs[rs1].wrapping_add(imm) & !1;

        self.regs[rd] = self.pc.wrapping_add(4);

        Ok(target)
    }

    fn execute_system(&mut self, inst: u64) -> Result<u64, ()> {
        let opcode = inst & 0x7f;
        let rd = decode_rd(inst);
        let rs1_field = decode_rs1(inst);
        let rs2 = decode_rs2(inst);
        let funct3 = decode_funct3(inst);
        let funct7 = decode_funct7(inst);
        let csr_addr = ((inst >> 20) & 0xfff) as usize;
        let mut pc = self.pc;

        if funct3 == 0x0 {
            match (rs2, funct7) {
                (0x2, 0x08) => pc = self.sret()?, // sret
                (0x2, 0x18) => pc = self.mret()?, // mret
                (_, 0x9) => {} // sfence.vma
                _ => {
                     println!(
                        "not implemented yet: opcode {:#x} funct3 {:#x} funct7 {:#x}",
                        opcode, funct3, funct7
                     );
                }
            }
        }

        let old= self.load_csr(csr_addr);
        let new = match funct3 {
            0x1 => self.regs[rs1_field],          // csrrw
            0x2 => old | self.regs[rs1_field],    // csrrs
            0x3 => old & !(self.regs[rs1_field]), // csrrc
            0x5 => rs1_field as u64,              // csrrwi
            0x6 => old | (rs1_field as u64),      // csrrsi
            0x7 => old & !(rs1_field as u64),     // csrrci
            _ => {
                println!(
                    "not implemented yet: opcode {:#x} funct3 {:#x}",
                    opcode, funct3
                );
                return Err(());
            }
        };

        self.regs[rd] = old;
        self.store_csr(csr_addr, new);

        Ok(pc)
    }

    // mret
    fn mret(&mut self) -> Result<u64, ()> {
        let mut mstatus = self.load_csr(MSTATUS);

        self.mode = match (mstatus >> 11) & 0b11 {
            0b11 => Mode::Machine,
            0b01 => Mode::Supervisor,
            _ => Mode::User,
        };

        // MIE <- MPIE
        if (mstatus >> 7) & 1 == 1 {
            mstatus |= 1 << 3;
        } else {
            mstatus &= !(1 << 3);
        }

        // MPIE <- 1 (default value)
        mstatus |= 1 << 7;
        // MPP <- 0
        mstatus &= !(0b11 << 11);

        self.store_csr(MSTATUS, mstatus);
        let pc = self.load_csr(MEPC);
        Ok(pc)
    }

    // sret
    fn sret(&mut self) -> Result<u64, ()> {
        let mut sstatus = self.load_csr(SSTATUS);

        self.mode = match (sstatus >> 8) & 1 {
            1 => Mode::Supervisor,
            _ => Mode::User,
        };

        // SIE <- SPIE
        if (sstatus >> 5) & 1 == 1 {
            sstatus |= 1 << 1;
        } else {
            sstatus &= !(1 << 1);
        }

        // SPIE <- 1 (default value)
        sstatus |= 1 << 5;
        // MPP <- 0
        sstatus &= !(1 << 8);

        self.store_csr(MSTATUS, sstatus);
        let pc = self.load_csr(SEPC);
        Ok(pc)
    }
}

#[cfg(test)]
mod tests;
