#![allow(dead_code)]

use crate::cpu::*;

#[derive(Debug)]
pub enum Exception {
    InstructionAddressMisaligned(u64),
    InstructionAccessFault(u64),
    IllegalInstruction(u64),
    Breakpoint,

    LoadAddressMisaligned(u64),
    LoadAccessFault(u64),

    StoreAMOAddressMisaligned(u64),
    StoreAMOAccessFault(u64),

    EnvironmentCallFromUMode,
    EnvironmentCallFromSMode,
    EnvironmentCallFromMMode,

    InstructionPageFault(u64),
    LoadPageFault(u64),
    StoreAMOPageFault(u64),
}

pub trait Trap {
    fn exception_code(&self) -> u64;
    fn trap_value(&self) -> u64;

    fn take_trap(&self, cpu: &mut Cpu) {
        let exception_pc = cpu.pc;
        let previous_mode = cpu.mode;

        let cause = self.exception_code();
        let delegated = (previous_mode <= Mode::Supervisor)
            && ((cpu.load_csr(MEDELEG) >> cause) & 1 != 0);

        if delegated {
            cpu.mode = Mode::Supervisor;
            cpu.pc = cpu.load_csr(STVEC) & !3;
            cpu.store_csr(SEPC, exception_pc);
            cpu.store_csr(SCAUSE, cause);
            cpu.store_csr(STVAL, self.trap_value());

            let mut sstatus = cpu.load_csr(SSTATUS);
            // SPIE <- SIE
            if (sstatus >> 1) & 1 == 1 {
                sstatus |= 1 << 5;
            } else {
                sstatus &= !(1 << 5);
            }
            // SIE <- 0
            sstatus &= !(1 << 1);
            // SPP <- (U ? 0 : 1)
            match previous_mode {
                Mode::User => sstatus &= !(1 << 8),
                _ => sstatus |= 1 << 8,
            }
            cpu.store_csr(SSTATUS, sstatus);
        } else {
            cpu.mode = Mode::Machine;
            cpu.pc = cpu.load_csr(MTVEC) & !3;
            cpu.store_csr(MEPC, exception_pc);
            cpu.store_csr(MCAUSE, cause);
            cpu.store_csr(MTVAL, self.trap_value());

            let mut mstatus = cpu.load_csr(MSTATUS);
            // MPIE <- MIE
            if (mstatus >> 3) & 1 == 1 {
                mstatus |= 1 << 7;
            } else {
                mstatus &= !(1 << 7);
            }
            // MIE <- 0
            mstatus &= !(1 << 3);
            match previous_mode {
                Mode::User => mstatus &= !(0b11 << 11),
                Mode::Supervisor => {
                    mstatus &= !(0b11 << 11);
                    mstatus |= 0b01 << 11;
                }
                Mode::Machine => {
                    mstatus &= !(0b11 << 11);
                    mstatus |= 0b11 << 11;
                }
            }
            cpu.store_csr(MSTATUS, mstatus);
        }
    }
}

impl Trap for Exception {
    fn exception_code(&self) -> u64 {
        match self {
            Exception::InstructionAddressMisaligned(_) => 0,
            Exception::InstructionAccessFault(_) => 1,
            Exception::IllegalInstruction(_) => 2,
            Exception::Breakpoint => 3,

            Exception::LoadAddressMisaligned(_) => 4,
            Exception::LoadAccessFault(_) => 5,

            Exception::StoreAMOAddressMisaligned(_) => 6,
            Exception::StoreAMOAccessFault(_) => 7,

            Exception::EnvironmentCallFromUMode => 8,
            Exception::EnvironmentCallFromSMode => 9,
            Exception::EnvironmentCallFromMMode => 11,

            Exception::InstructionPageFault(_) => 12,
            Exception::LoadPageFault(_) => 13,
            Exception::StoreAMOPageFault(_) => 15,
        }
    }

    fn trap_value(&self) -> u64 {
        match *self {
            Self::InstructionAddressMisaligned(value)
            | Self::InstructionAccessFault(value)
            | Self::IllegalInstruction(value)
            | Self::LoadAddressMisaligned(value)
            | Self::LoadAccessFault(value)
            | Self::StoreAMOAddressMisaligned(value)
            | Self::StoreAMOAccessFault(value)
            | Self::InstructionPageFault(value)
            | Self::LoadPageFault(value)
            | Self::StoreAMOPageFault(value) => value,
            _ => 0,
        }
    }
}
