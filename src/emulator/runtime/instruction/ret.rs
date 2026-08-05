use crate::emulator::runtime::bus;
use crate::emulator::runtime::disassemble::Operand;
use crate::emulator::runtime::{cpu, disassemble::Disasm};

pub fn ret(cpu: &mut cpu::CPU, bus: &mut bus::Bus, opcode: u8) {

    let should_jump = match opcode >> 4 {
        2 => !cpu.flags.zero,
        3 => cpu.flags.zero,
        4 => !cpu.flags.carry,
        5 => cpu.flags.carry,
        _ => false,
    };

    if should_jump || opcode == 0o311 || opcode == 0o331 {
        let addr = match bus.pop_word(&mut cpu.sp) {
            Ok(addr) => addr,
            Err(e) => {
                panic!("Failed to pop return address: {}", e);
            }
        };

        if opcode == 0o331 {
            bus.interrupts.ime = true;
        }
        println!("returned to addr: {:X?}", addr);
        cpu.pc = addr;
    } else {
        cpu.pc += 1;
    }
}

pub fn ret_disasm(_bus: &bus::Bus, addr: u16, opcode: u8) -> Option<Disasm> {
    let instr = match opcode {
        0xC9 => vec!["RET".to_string(), "".to_string()],
        0xC0 => vec!["RET".to_string(), "NZ".to_string()],
        0xC8 => vec!["RET".to_string(), "Z".to_string()],
        0xD0 => vec!["RET".to_string(), "NC".to_string()],
        0xD8 => vec!["RET".to_string(), "C".to_string()],
        0xD9 => vec!["RETI".to_string(), "".to_string()],
        _ => return None,
    };

    Some(Disasm {
        address: addr,
        bytes: vec![opcode],
        length: 1,
        mnemonic: instr.join(" ").to_string(),
        verb: instr[0].to_string(),
        operands: if instr[1].is_empty() {
            vec![]
        } else {
            vec![Operand::Conditional(instr[1].to_string())]
        },
    })
}
