extern crate sdl2;

use sdl2::Sdl;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::{Color, PixelFormatEnum};
use sdl2::render::{Texture, WindowCanvas};
use std::sync::mpsc::TryRecvError;
use std::time::Duration;
use std::{env, fs};

use crate::emulator::Emulator;
use crate::emulator::host::handle::Handle;
use crate::emulator::host::{
    DriverMessage,
    policy::{self},
};
use crate::emulator::runtime::ppu::{HEIGHT, WIDTH};

pub struct BamegoyApp {
    emulator_handle: Handle,

    sdl_context: Sdl,
    canvas: WindowCanvas,
}

impl BamegoyApp {
    pub fn new() -> Self {
        let (cartridge_rom, should_trace_log) = Self::get_args();
        let handle = Emulator::init(cartridge_rom, should_trace_log);

        let sdl_context = sdl2::init().unwrap();
        let video_subsystem = sdl_context.video().unwrap();

        let window = video_subsystem
            .window("BameGoy", 800, 600)
            .position_centered()
            .build()
            .unwrap();

        let canvas = window.into_canvas().build().unwrap();

        Self {
            emulator_handle: handle,
            sdl_context,
            canvas,
        }
    }

    pub fn run(&mut self) {
        self.emulator_handle
            .tx
            .send(DriverMessage::Run(Some(policy::run_all())))
            .unwrap();

        let mut event_pump = self.sdl_context.event_pump().unwrap();
        let texture_creator = self.canvas.texture_creator();
        let mut frame_texture = texture_creator
            .create_texture_streaming(PixelFormatEnum::RGBA8888, WIDTH as u32, HEIGHT as u32)
            .unwrap();

        'running: loop {
            self.canvas.set_draw_color(Color::RGB(0, 0, 0));
            self.canvas.clear();

            for event in event_pump.poll_iter() {
                match event {
                    Event::Quit { .. }
                    | Event::KeyDown {
                        keycode: Some(Keycode::Escape),
                        ..
                    } => break 'running,
                    _ => {}
                }
            }

            self.handle_emulator_message();
            Self::draw_frame(&self.emulator_handle, &mut frame_texture);

            self.canvas.present();
            ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
        }
    }

    fn draw_frame(emulator_handle: &Handle, frame_texture: &mut Texture) {
        if let Ok(frame) = emulator_handle.frame.lock() {
            frame_texture
                .update(None, bytemuck::cast_slice(&frame[..]), WIDTH * 4)
                .unwrap();
        }
    }

    fn handle_emulator_message(&mut self) {
        let message = match self.emulator_handle.rx.try_recv() {
            Ok(m) => m,
            Err(err) => {
                if err == TryRecvError::Empty {
                    return;
                }
                panic!("{}", err);
            }
        };
        println!("{:?}", message);
    }

    fn get_args() -> (Vec<u8>, bool) {
        let mut args: Vec<String> = env::args().collect();

        let rom_filepath = args.pop();

        let mut should_trace_log = false;
        for arg in args.into_iter().skip(1) {
            if arg == "--trace" {
                should_trace_log = true;
            }
        }

        let cartridge_rom: Vec<u8> = match rom_filepath {
            Some(p) => match fs::read(&p) {
                Err(e) => {
                    eprintln!("failed to read {:?}: {}", p, e);
                    vec![0; 0x8000]
                }
                Ok(c) => c,
            },
            None => vec![0; 0x8000],
        };

        (cartridge_rom, should_trace_log)
    }
}
