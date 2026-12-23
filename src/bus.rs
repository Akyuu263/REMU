/*
static const struct MemmapEntry {
    hwaddr base;
    hwaddr size;
} virt_memmap[] = {
    [VIRT_DEBUG] =       {        0x0,         0x100 },
    [VIRT_MROM] =        {     0x1000,        0xf000 },
    [VIRT_TEST] =        {   0x100000,        0x1000 },
    [VIRT_RTC] =         {   0x101000,        0x1000 },
    [VIRT_CLINT] =       {  0x2000000,       0x10000 },
    [VIRT_PCIE_PIO] =    {  0x3000000,       0x10000 },
    [VIRT_PLIC] =        {  0xc000000, VIRT_PLIC_SIZE(VIRT_CPUS_MAX * 2) },
    [VIRT_UART0] =       { 0x10000000,         0x100 },
    [VIRT_VIRTIO] =      { 0x10001000,        0x1000 },
    [VIRT_FLASH] =       { 0x20000000,     0x4000000 },
    [VIRT_PCIE_ECAM] =   { 0x30000000,    0x10000000 },
    [VIRT_PCIE_MMIO] =   { 0x40000000,    0x40000000 },
    [VIRT_DRAM] =        { 0x80000000,           0x0 },
};
*/
use crate::dram::*;
use crate::trap::Exception;

pub const DRAM_BASE: u64 = 0x80000000;

pub struct Bus {
    dram: Dram,
}

impl Bus {
    pub fn new(code: Vec<u8>) -> Bus {
        Self {
            dram: Dram::new(code),
        }
    }

    fn dram_offset(addr: u64, size: u64) -> Option<u64> {
        let offset = addr.checked_sub(DRAM_BASE)?;
        let end = offset.checked_add(size / 8)?;
        if end > DRAM_SIZE {
            return None;
        }
        Some(offset)
    }

    pub fn load(&self, addr: u64, size: u64) -> Result<u64, Exception> {
        let offset = Self::dram_offset(addr, size).ok_or(Exception::LoadAccessFault(addr))?;
        self.dram.load(offset, size)
    }

    pub fn store(&mut self, addr: u64, size: u64, value: u64) -> Result<(), Exception> {
        let offset = Self::dram_offset(addr, size).ok_or(Exception::StoreAMOAccessFault(addr))?;
        self.dram.store(offset, size, value)
    }
}
