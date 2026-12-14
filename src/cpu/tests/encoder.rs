pub(super) fn r_type(opcode: u64, rd: usize, funct3: u64, rs1: usize, rs2: usize, funct7: u64) -> u64 {
    (funct7 << 25) 
    | (rs2 << 20) as u64
    | (rs1 << 15) as u64 
    | (funct3 << 12)
    | (rd << 7) as u64
    | opcode
}

pub(super) fn i_type(opcode: u64, rd: usize, funct3: u64, rs1: usize, imm: i64) -> u64 {
    let imm = imm as u64 & 0xfff;
    (imm << 20) 
    | (rs1 << 15) as u64 
    | (funct3 << 12)
    | (rd << 7) as u64
    | opcode
}

pub(super) fn s_type(opcode: u64, funct3: u64, rs1: usize, rs2: usize, imm: i64) -> u64 {
    let imm = imm as u64 & 0xfff;
    ((imm & 0xfe0) << 20) 
    | (rs2 << 20) as u64
    | (rs1 << 15) as u64 
    | (funct3 << 12)
    | ((imm & 0x1f) << 7)
    | opcode
}

pub(super) fn b_type(opcode: u64, funct3: u64, rs1: usize, rs2: usize, imm: i64) -> u64 {
    let imm = imm as u64 & 0x1fff;
    ((imm & 0x1000) << 19)
    | ((imm & 0x7e0) << 20)
    | (rs2 << 20) as u64
    | (rs1 << 15) as u64 
    | (funct3 << 12)
    | ((imm & 0x1e) << 7)
    | ((imm & 0x800) >> 4)
    | opcode
}

pub(super) fn u_type(opcode: u64, rd: usize, imm_high_20: i64) -> u64 {
    let imm = imm_high_20 as u64 & 0xfffff;
    (imm << 12)
    | (rd << 7) as u64
    | opcode
}

pub(super) fn j_type(opcode: u64, rd: usize, imm: i64) -> u64 {
    let imm = imm as u64 & 0x1fffff;
    ((imm & 0x100000) << 11)
    | ((imm & 0x7fe) << 20)
    | ((imm & 0x800) << 9)
    | (imm & 0xff000)
    | (rd << 7) as u64
    | opcode
}

#[test]
fn encoder_matches_known_machine_codes() {
// addi x1, x0, 5
assert_eq!(i_type(0x13, 1, 0x0, 0, 5), 0x0050_0093);
// addi x1, x0, -1
assert_eq!(i_type(0x13, 1, 0x0, 0, -1), 0xfff0_0093);
// slti x2, x1, 1
assert_eq!(i_type(0x13, 2, 0x2, 1, 1), 0x0010_a113);
// add x3, x1, x2
assert_eq!(r_type(0x33, 3, 0x0, 1, 2, 0x00), 0x0020_81b3);
// sub x4, x1, x2
assert_eq!(r_type(0x33, 4, 0x0, 1, 2, 0x20), 0x4020_8233);
// lb x5, 0(x10)
assert_eq!(i_type(0x03, 5, 0x0, 10, 0), 0x0005_0283);
// sd x11, 0(x10)
assert_eq!(s_type(0x23, 0x3, 10, 11, 0), 0x00b5_3023);
// bne x1, x0, -8
assert_eq!(b_type(0x63, 0x1, 1, 0, -8), 0xfe00_9ce3);
// lui x5, 0x12345
assert_eq!(u_type(0x37, 5, 0x12345), 0x1234_52b7);
// jal x1, 8
assert_eq!(j_type(0x6f, 1, 8), 0x0080_00ef);
// jalr x0, x1, 0
assert_eq!(i_type(0x67, 0, 0x0, 1, 0), 0x0000_8067);
}
