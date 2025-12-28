use std::sync::{
    Arc, Mutex,
    mpsc::{Receiver, Sender},
};

use crate::emulator::{
    host::{DriverMessage, EmulatorMessage},
    runtime::ppu::{HEIGHT, RGBA8888, WIDTH},
};

pub struct Handle {
    pub tx: Sender<DriverMessage>,
    pub rx: Receiver<EmulatorMessage>,
    pub frame: Arc<Mutex<Box<[RGBA8888; WIDTH * HEIGHT]>>>,
}
