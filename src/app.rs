extern crate sdl2;

use sdl2::Sdl;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::render::WindowCanvas;
use std::sync::mpsc::TryRecvError;
use std::time::Duration;
use std::{env, fs};

use crate::emulator::Emulator;
use crate::emulator::host::handle::Handle;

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

        let mut canvas = window.into_canvas().build().unwrap();

        canvas.set_draw_color(Color::RGB(0, 255, 255));
        canvas.clear();
        canvas.present();

        Self {
            emulator_handle: handle,
            sdl_context,
            canvas,
        }
    }

    pub fn run(&mut self) {
        let mut event_pump = self.sdl_context.event_pump().unwrap();
        let mut i = 0;
        'running: loop {
            i = (i + 1) % 255;
            self.canvas.set_draw_color(Color::RGB(i, 64, 255 - i));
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

            self.canvas.present();
            ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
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
