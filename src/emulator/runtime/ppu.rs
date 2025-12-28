use crate::emulator::runtime::bus::Bus;

pub const WIDTH: usize = 160;
pub const HEIGHT: usize = 144;
pub const BPP: usize = 4;

pub const FRAME_ACTUAL_SIZE: usize = 256;

// white, light gray, dark gray, black
pub const BG_PALETTE: [u32; 4] = [0xE0F8D0FF, 0x88C070FF, 0x346856FF, 0x081820FF];

pub const TILE_BASE: u16 = 0x8000;
pub const TILE_MAP_0: u16 = 0x9800;

pub type RGBA8888 = u32;
pub type Tile = Box<[RGBA8888; 8 * 8]>; // fixme: support 8 * 16 tile size
pub type FrameBuffer = Box<[RGBA8888; FRAME_ACTUAL_SIZE * FRAME_ACTUAL_SIZE]>;

pub struct PPU {
    background: FrameBuffer,
    lcd_frame: Box<[RGBA8888; WIDTH * HEIGHT]>,
}

impl PPU {
    pub fn new() -> Self {
        Self {
            background: Self::new_buffer(),
            lcd_frame: Box::new([0u32; WIDTH * HEIGHT]),
        }
    }

    pub fn get_frame(&self) -> &Box<[RGBA8888; WIDTH * HEIGHT]> {
        &self.lcd_frame
    }

    pub fn render_frame(&mut self, bus: &mut Bus) {
        // todo: respect priorities
        // render background
        self.render_background(bus);
        // render window
        // render objects
        // blit layers together

        // crop frame
        for y in 0..HEIGHT {
            let canvas_start = y * 256;
            let canvas_end = canvas_start + WIDTH;

            let lcd_start = y * WIDTH;
            let lcd_end = lcd_start + WIDTH;

            self.lcd_frame[lcd_start..lcd_end]
                .copy_from_slice(&self.background[canvas_start..canvas_end]);
        }
    }

    fn render_background(&mut self, bus: &mut Bus) {
        for y in 0..(FRAME_ACTUAL_SIZE as u16) / 8 {
            for x in 0..(FRAME_ACTUAL_SIZE as u16) / 8 {
                // `* 32` because tile map is 32 x 32
                let tile_index = bus.read_byte(TILE_MAP_0 + x + y * 32).unwrap();
                let tile_address = TILE_BASE + (tile_index as u16) * 16;
                Self::blit_tile_into_frame_buffer(bus, tile_address, &mut self.background, 0, 0);
            }
        }
    }

    fn blit_tile_into_frame_buffer(
        bus: &mut Bus,
        base_index: u16,
        frame_buffer: &mut FrameBuffer,
        x_offset: usize,
        y_offset: usize,
    ) {
        for row_index in 0..8 {
            let first = bus.read_byte(base_index + row_index * 2).unwrap();
            let second = bus.read_byte(base_index + row_index * 2 + 1).unwrap();

            for column_index in 0..8 {
                let bit_low = (first >> 7 - column_index) & 0x1;
                let bit_high = (second >> 7 - column_index) & 0x1;
                let color_index = (bit_high << 1) | bit_low;
                let buffer_index = ((row_index as usize + y_offset) * FRAME_ACTUAL_SIZE)
                    + (column_index + x_offset);
                frame_buffer[buffer_index] = BG_PALETTE[color_index as usize];
            }
        }
    }

    fn new_buffer() -> FrameBuffer {
        Box::new([0u32; FRAME_ACTUAL_SIZE * FRAME_ACTUAL_SIZE])
    }
}

// fn _read_tile(bus: &mut Bus, base_index: u16) -> Tile {
//     let mut tile = [0u32; 8 * 8]; // fixme: ideally use RGBA8888 here instead of u32
//
//     for row_index in 0..8 {
//         let first = bus.read_byte(base_index + row_index * 2).unwrap();
//         let second = bus.read_byte(base_index + row_index * 2 + 1).unwrap();
//
//         for column_index in 0..8 {
//             let bit_low = (first >> 7 - column_index) & 0x1;
//             let bit_high = (second >> 7 - column_index) & 0x1;
//             let color_index = (bit_high << 1) | bit_low;
//             tile[(row_index * 8 + column_index) as usize] = BG_PALETTE[color_index as usize];
//         }
//     }
//
//     Box::new(tile)
// }
