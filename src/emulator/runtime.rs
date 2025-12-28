pub mod bus;
pub mod cpu;
pub mod disassemble;
pub mod instruction;
pub mod ppu;

use std::thread;
use std::time::{Duration, Instant};

use crate::emulator::host::{EmulatorMessage, policy::Policy};
use crate::emulator::runtime::ppu::{HEIGHT, PPU, RGBA8888, WIDTH};
use crate::emulator::runtime::{bus::Bus, cpu::CPU};

const CYCLES_PER_FRAME: u32 = 70_224;
const FRAME_DURATION: Duration = Duration::from_nanos(16_666_667);

pub struct Runtime {
    state: State,
    policy: Option<Policy>,

    cpu: CPU,
    bus: Bus,
    ppu: PPU,
}

#[derive(PartialEq)]
pub enum State {
    Paused,
    Running,
}

impl Runtime {
    pub fn new(cartridge: Vec<u8>, should_trace: bool) -> Self {
        Self {
            state: State::Paused,
            policy: None,
            cpu: CPU::new(should_trace),
            bus: Bus::from_cartridge_rom(cartridge).unwrap(),
            ppu: PPU::new(),
        }
    }

    pub fn transition_to(&mut self, new_state: State, new_policy: Option<Policy>) {
        self.state = new_state;
        self.policy = new_policy;
    }

    pub fn handle_current_state(&mut self) -> Option<EmulatorMessage> {
        match self.state {
            State::Paused => None,
            State::Running => {
                let frame_start = Instant::now();

                for _ in 0..=CYCLES_PER_FRAME {
                    self.cpu.step(&mut self.bus);

                    if let Some(p) = &mut self.policy {
                        if p(&self.cpu, &self.bus) {
                            self.policy = None;
                            self.state = State::Paused;
                            return Some(EmulatorMessage::Paused);
                        }
                    }
                }
                self.ppu.render_frame(&mut self.bus);

                let elapsed = frame_start.elapsed();
                if elapsed < FRAME_DURATION {
                    thread::sleep(FRAME_DURATION - elapsed);
                }

                None
            }
        }
    }

    pub fn get_frame(&self) -> &Box<[RGBA8888; WIDTH * HEIGHT]> {
        self.ppu.get_frame()
    }
}
