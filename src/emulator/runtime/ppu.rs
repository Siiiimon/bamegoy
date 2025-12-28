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

pub fn new_buffer() -> FrameBuffer {
    Box::new([0u32; FRAME_ACTUAL_SIZE * FRAME_ACTUAL_SIZE])
}

pub fn render_frame(bus: &mut Bus) -> Box<[RGBA8888; WIDTH * HEIGHT]> {
    // todo: respect priorities
    // render background
    let background = render_background(bus);
    // render window
    // render objects
    // blit layers together
    // crop frame
    let mut lcd_frame = Box::new([0u32; WIDTH * HEIGHT]);
    for y in 0..HEIGHT {
        let canvas_start = y * 256;
        let canvas_end = canvas_start + WIDTH;

        let lcd_start = y * WIDTH;
        let lcd_end = lcd_start + WIDTH;

        lcd_frame[lcd_start..lcd_end].copy_from_slice(&background[canvas_start..canvas_end]);
    }

    lcd_frame
}

pub fn render_background(bus: &mut Bus) -> FrameBuffer {
    let mut buffer = new_buffer();

    for y in 0..(FRAME_ACTUAL_SIZE as u16) / 8 {
        for x in 0..(FRAME_ACTUAL_SIZE as u16) / 8 {
            // `* 32` because tile map is 32 x 32
            let tile_index = bus.read_byte(TILE_MAP_0 + x + y * 32).unwrap();
            let tile_address = TILE_BASE + (tile_index as u16) * 16;
            blit_tile_into_frame_buffer(bus, tile_address, &mut buffer, 0, 0);
        }
    }

    buffer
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
            let buffer_index =
                ((row_index as usize + y_offset) * FRAME_ACTUAL_SIZE) + (column_index + x_offset);
            frame_buffer[buffer_index] = BG_PALETTE[color_index as usize];
        }
    }
}

fn _read_tile(bus: &mut Bus, base_index: u16) -> Tile {
    let mut tile = [0u32; 8 * 8]; // fixme: ideally use RGBA8888 here instead of u32

    for row_index in 0..8 {
        let first = bus.read_byte(base_index + row_index * 2).unwrap();
        let second = bus.read_byte(base_index + row_index * 2 + 1).unwrap();

        for column_index in 0..8 {
            let bit_low = (first >> 7 - column_index) & 0x1;
            let bit_high = (second >> 7 - column_index) & 0x1;
            let color_index = (bit_high << 1) | bit_low;
            tile[(row_index * 8 + column_index) as usize] = BG_PALETTE[color_index as usize];
        }
    }

    Box::new(tile)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_render_tile() {
        let mut bus = Bus::new();
        // https://www.huderlem.com/demos/gameboy2bpp.html
        let in_tile: Vec<u8> = vec![
            0x7C, 0x7C, 0x00, 0xC6, 0xC6, 0x00, 0x00, 0xFE, 0xC6, 0xC6, 0x00, 0xC6, 0xC6, 0x00,
            0x00, 0x00,
        ];

        in_tile
            .iter()
            .enumerate()
            .for_each(|(i, b)| bus.write_byte((0x8000 + i) as u16, *b).unwrap());

        let white = BG_PALETTE[0];
        let light_gray = BG_PALETTE[1];
        let dark_gray = BG_PALETTE[2];
        let black = BG_PALETTE[3];
        let expected: Vec<u32> = vec![
            white, black, black, black, black, black, white, white, dark_gray, dark_gray, white,
            white, white, dark_gray, dark_gray, white, light_gray, light_gray, white, white, white,
            light_gray, light_gray, white, dark_gray, dark_gray, dark_gray, dark_gray, dark_gray,
            dark_gray, dark_gray, white, black, black, white, white, white, black, black, white,
            dark_gray, dark_gray, white, white, white, dark_gray, dark_gray, white, light_gray,
            light_gray, white, white, white, light_gray, light_gray, white, white, white, white,
            white, white, white, white, white,
        ];

        let actual = _read_tile(&mut bus, 0x8000);

        for i in 0..64 {
            assert_eq!(
                expected[i], actual[i],
                "pixel {} should be {:X} but is {:X}",
                i, expected[i], actual[i]
            );
        }
    }

    #[test]
    fn test_render_background() {
        let mut bus = Bus::new();
        // https://www.huderlem.com/demos/gameboy2bpp.html
        let in_tile: Vec<u8> = vec![
            0x7C, 0x7C, 0x00, 0xC6, 0xC6, 0x00, 0x00, 0xFE, 0xC6, 0xC6, 0x00, 0xC6, 0xC6, 0x00,
            0x00, 0x00,
        ];

        in_tile
            .iter()
            .enumerate()
            .for_each(|(i, b)| bus.write_byte((0x8000 + i) as u16, *b).unwrap());

        bus.write_byte(TILE_MAP_0, 0).unwrap();

        let mut expected = new_buffer();
        let white = BG_PALETTE[0];
        let light_gray = BG_PALETTE[1];
        let dark_gray = BG_PALETTE[2];
        let black = BG_PALETTE[3];
        let tile_pixels = [
            white, black, black, black, black, black, white, white, dark_gray, dark_gray, white,
            white, white, dark_gray, dark_gray, white, light_gray, light_gray, white, white, white,
            light_gray, light_gray, white, dark_gray, dark_gray, dark_gray, dark_gray, dark_gray,
            dark_gray, dark_gray, white, black, black, white, white, white, black, black, white,
            dark_gray, dark_gray, white, white, white, dark_gray, dark_gray, white, light_gray,
            light_gray, white, white, white, light_gray, light_gray, white, white, white, white,
            white, white, white, white, white,
        ];
        for row in 0..8 {
            for col in 0..8 {
                let idx = (row * 256) + col;
                expected[idx] = tile_pixels[row * 8 + col];
            }
        }

        let actual = render_background(&mut bus);

        for row in 0..8 {
            for col in 0..8 {
                let i = (row * 256) + col;
                assert_eq!(
                    expected[i], actual[i],
                    "Pixel at row {}, col {} should be {:X} but is {:X}",
                    row, col, expected[i], actual[i]
                );
            }
        }
    }
}
