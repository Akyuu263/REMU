pub const DRAM_SIZE: u64 = 1024 * 1024 * 128;

#[derive(Debug)]
pub struct Dram {
    pub dram: Vec<u8>,
}

impl Dram {
    pub fn new(code: Vec<u8>) -> Dram {
        let mut dram = vec![0; DRAM_SIZE as usize];
        dram[..code.len()].copy_from_slice(&code);

        Self { dram }
    }

    pub fn load(&self, addr: u64, size: u64) -> Result<u64, ()> {
        match size {
            8 => Ok(self.load8(addr)),
            16 => Ok(self.load16(addr)),
            32 => Ok(self.load32(addr)),
            64 => Ok(self.load64(addr)),
            _ => Err(()),
        }
    }

    pub fn store(&mut self, addr: u64, size: u64, value: u64) -> Result<(), ()> {
        match size {
            8 => Ok(self.store8(addr, value)),
            16 => Ok(self.store16(addr, value)),
            32 => Ok(self.store32(addr, value)),
            64 => Ok(self.store64(addr, value)),
            _ => Err(()),
        }
    }

    fn load8(&self, addr: u64) -> u64 {
        let index = (addr - DRAM_SIZE) as usize;
        u8::from_le_bytes([self.dram[index]]) as u64
    }

    fn load16(&self, addr: u64) -> u64 {
        let index = (addr - DRAM_SIZE) as usize;
        u16::from_le_bytes([self.dram[index], 
                            self.dram[index + 1]]) as u64
    }

    fn load32(&self, addr: u64) -> u64 {
        let index = (addr - DRAM_SIZE) as usize;
        u32::from_le_bytes([self.dram[index], 
                            self.dram[index + 1],
                            self.dram[index + 2],
                            self.dram[index + 3]]) as u64
    }

    fn load64(&self, addr: u64) -> u64 {
        let index = (addr - DRAM_SIZE) as usize;
        u64::from_le_bytes([self.dram[index], 
                            self.dram[index + 1],
                            self.dram[index + 2],
                            self.dram[index + 3],
                            self.dram[index + 4],
                            self.dram[index + 5],
                            self.dram[index + 6],
                            self.dram[index + 7]])
    }

    fn store8(&mut self, addr: u64, value: u64) {
        let index = (addr - DRAM_SIZE) as usize;
        self.dram[index..index + 1]
            .copy_from_slice(&(value as u8)
            .to_le_bytes());
    }

    fn store16(&mut self, addr: u64, value: u64) {
        let index = (addr - DRAM_SIZE) as usize;
        self.dram[index..index + 2]
            .copy_from_slice(&(value as u16)
            .to_le_bytes());
    }

    fn store32(&mut self, addr: u64, value: u64) {
        let index = (addr - DRAM_SIZE) as usize;
        self.dram[index..index + 4]
            .copy_from_slice(&(value as u32)
            .to_le_bytes());
    }

    fn store64(&mut self, addr: u64, value: u64) {
        let index = (addr - DRAM_SIZE) as usize;
        self.dram[index..index + 8]
            .copy_from_slice(&value
            .to_le_bytes());
    }
}
