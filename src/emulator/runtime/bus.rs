use error::BusError;
use io::interrupts::InterruptKind;

mod error;
pub mod io;

pub struct Bus {
    rom: Box<[u8]>,
    vram: Box<[u8]>,
    ram: Box<[u8]>, // includes wram
    oam: Box<[u8]>,
    serial: io::serial::Serial,
    // fixme: interrupts shouldn't need to be pub
    pub interrupts: io::interrupts::Interrupts,
    hram: Box<[u8]>,
}

impl Bus {
    pub fn new() -> Self {
        Self {
            rom: vec![0; 0x8000].into_boxed_slice(),
            vram: vec![0; 0x2000].into_boxed_slice(),
            ram: vec![0; 0x4000].into_boxed_slice(),
            oam: vec![0; 160].into_boxed_slice(),
            serial: io::serial::Serial::default(),
            interrupts: io::interrupts::Interrupts::default(),
            hram: vec![0; 0x7F].into_boxed_slice(),
        }
    }

    pub fn from_cartridge_rom(cart: Vec<u8>) -> Result<Self, String> {
        let mut bus = Self::new();
        if cart.len() > bus.rom.len() {
            return Err("Cartridge rom too big!".to_string());
        }
        bus.rom[..cart.len()].copy_from_slice(&cart);
        Ok(bus)
    }

    pub fn read_byte(&self, addr: u16) -> Result<u8, BusError> {
        match addr {
            0x0..=0x7FFF => Self::mem_read(&self.rom, addr),
            0x8000..=0x9FFF => Self::mem_read(&self.vram, addr - 0x8000),
            0xA000..=0xDFFF => Self::mem_read(&self.ram, addr - 0xA000),
            0xE000..=0xFDFF => Self::mem_read(&self.ram, addr - 0xC000),
            0xFE00..=0xFE9F => Self::mem_read(&self.oam, addr - 0xFE00),
            0xFF00..0xFF80 => match addr {
                0xFF01 | 0xFF02 => self.serial.read(addr),
                0xFF0F | 0xFFFF => self.interrupts.read(addr),
                0xFF44 => Ok(0x94), //fixme: replace placeholder once we have a pixel fifo
                _ => Ok(0x0),       //fixme: swallow any unimplemented io writes
            },
            0xFF80..=0xFFFE => Self::mem_read(&self.hram, addr - 0xFF80),
            _ => Ok(0x0), //fixme: swallow any unimplemented io writes
        }
    }

    pub fn write_byte(&mut self, addr: u16, content: u8) -> Result<(), BusError> {
        match addr {
            0x0..0x8000 => {
                println!(
                    "4XX - THIS SHOULDN'T HAPPEN: we're writing to rom at {:#X}",
                    addr
                );
                Ok(())
            }
            0x8000..=0x9FFF => Self::mem_write(&mut self.vram, addr - 0x8000, content),
            0xA000..=0xDFFF => Self::mem_write(&mut self.ram, addr - 0xA000, content),
            0xE000..=0xFDFF => Self::mem_write(&mut self.ram, addr - 0xC000, content),
            0xFE00..=0xFE9F => Self::mem_write(&mut self.oam, addr - 0xFE00, content),
            0xFF00..0xFF80 => match addr {
                0xFF01 | 0xFF02 => {
                    let serial_int = &mut self.interrupts.get_mut(InterruptKind::Serial);
                    self.serial.write(addr, content, serial_int)
                }
                0xFF0F | 0xFFFF => self.interrupts.write(addr, content),
                _ => Ok(()), //fixme: swallow any unimplemented io writes
            },
            0xFF80..=0xFFFE => Self::mem_write(&mut self.hram, addr - 0xFF80, content),
            _ => Ok(()), //fixme: swallow any unimplemented io writes
        }
    }

    pub fn read_word(&self, addr: u16) -> Result<u16, BusError> {
        let lo = self.read_byte(addr)?;
        let hi = self.read_byte(addr + 1)?;

        Ok(((hi as u16) << 8) | lo as u16)
    }

    pub fn write_word(&mut self, addr: u16, content: u16) -> Result<(), BusError> {
        let hi = (content >> 8) as u8;
        let lo = content as u8;

        self.write_byte(addr, hi)?;
        self.write_byte(addr + 1, lo)?;

        Ok(())
    }

    fn mem_read(mem: &[u8], addr: u16) -> Result<u8, BusError> {
        if addr as usize >= mem.len() {
            return Err(BusError::OutOfBounds(addr));
        }
        Ok(mem[addr as usize])
    }

    fn mem_write(mem: &mut [u8], addr: u16, content: u8) -> Result<(), BusError> {
        if addr as usize >= mem.len() {
            return Err(BusError::OutOfBounds(addr));
        }
        mem[addr as usize] = content;
        Ok(())
    }

    pub fn push_word(&mut self, sp: &mut u16, content: u16) -> Result<(), BusError> {
        *sp -= 2;

        self.write_word(*sp, content)
    }

    pub fn pop_word(&mut self, sp: &mut u16) -> Result<u16, BusError> {
        let content = self.read_word(*sp)?;

        *sp += 2;

        Ok(content)
    }
}
