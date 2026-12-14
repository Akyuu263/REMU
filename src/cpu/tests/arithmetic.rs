use crate::cpu::tests::i_type;
use crate::cpu::tests::new_cpu;
use crate::cpu::tests::r_type;

// add
#[test]
fn add() {
    let mut cpu = new_cpu();

    cpu.regs[1] = 78;
    cpu.regs[2] = 13;

    let inst = r_type(0x33, 3, 0, 1, 2, 0x00);
    cpu.execute(inst).unwrap();

    assert_eq!(cpu.regs[3], 91);
}

#[test]
fn add_zero() {
    let mut cpu = new_cpu();

    cpu.regs[1] = 91;
    cpu.regs[2] = 0;

    let inst = r_type(0x33, 3, 0, 1, 2, 0x00);
    cpu.execute(inst).unwrap();

    assert_eq!(cpu.regs[3], 91);
}

#[test]
fn add_negative_number() {
    let mut cpu = new_cpu();

    cpu.regs[1] = (-91i64) as u64;
    cpu.regs[2] = 13;

    let inst = r_type(0x33, 3, 0, 1, 2, 0x00);
    cpu.execute(inst).unwrap();

    assert_eq!(cpu.regs[3], (-78i64) as u64);
}

#[test]
fn add_overflow_unsigned() {
    let mut cpu = new_cpu();

    cpu.regs[1] = u64::MAX;
    cpu.regs[2] = 1;

    let inst = r_type(0x33, 3, 0, 1, 2, 0x00);
    cpu.execute(inst).unwrap();

    assert_eq!(cpu.regs[3], 0);
}

#[test]
fn add_overflow() {
    let mut cpu = new_cpu();

    cpu.regs[1] = i64::MAX as u64;
    cpu.regs[2] = 1;

    let inst = r_type(0x33, 3, 0, 1, 2, 0x00);
    cpu.execute(inst).unwrap();

    assert_eq!(cpu.regs[3], i64::MIN as u64);
}

#[test]
fn write_x0() {
    let mut cpu = new_cpu();

    let inst = i_type(0x13, 0, 0x0, 0, 114514);
    cpu.execute(inst).unwrap();

    assert_eq!(cpu.regs[0], 0);
}

#[test]
fn add_regs_same() {
    let mut cpu = new_cpu();

    cpu.regs[1] = 13;
    cpu.regs[2] = 78;

    let inst = r_type(0x33, 1, 0, 1, 2, 0x00);
    cpu.execute(inst).unwrap();

    assert_eq!(cpu.regs[1], 91);
}

//sub
#[test]
fn sub() {
    let mut cpu = new_cpu();

    cpu.regs[1] = 91;
    cpu.regs[2] = 13;

    let inst = r_type(0x33, 3, 0, 1, 2, 0x20);
    cpu.execute(inst).unwrap();

    assert_eq!(cpu.regs[3], 78);
}

