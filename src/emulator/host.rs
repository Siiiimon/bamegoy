use std::sync::{
    Arc, Mutex,
    mpsc::{Receiver, Sender, TryRecvError},
};

use crate::emulator::runtime::{
    Runtime, State,
    ppu::{HEIGHT, RGBA8888, WIDTH},
};

pub mod handle;
pub mod policy;

pub enum DriverMessage {
    Run(Option<policy::Policy>),
    PauseRequest,
}

#[derive(Debug, PartialEq)]
pub enum EmulatorMessage {
    Paused,
    Running,
}

pub struct Host {
    sender: Sender<EmulatorMessage>,
    receiver: Receiver<DriverMessage>,
    frame: Arc<Mutex<Box<[RGBA8888; WIDTH * HEIGHT]>>>,
}

impl Host {
    pub fn new(sender: Sender<EmulatorMessage>, receiver: Receiver<DriverMessage>) -> Self {
        // fixme: this is basically the handle, so we should have the host own the handle
        // general todo would be to un-pub any mod we can
        Self {
            sender,
            receiver,
            frame: Arc::new(Mutex::new(Box::new([0u32; WIDTH * HEIGHT]))),
        }
    }

    pub fn emit_message(&mut self, message: EmulatorMessage) {
        self.sender.send(message).unwrap();
    }

    pub fn handle_driver_message(&mut self, runtime: &mut Runtime) {
        let message = match self.receiver.try_recv() {
            Ok(m) => m,
            Err(err) => {
                if err == TryRecvError::Empty {
                    return;
                }
                panic!("{}", err)
            }
        };

        match message {
            DriverMessage::Run(policy) => {
                runtime.transition_to(State::Running, policy);
                self.emit_message(EmulatorMessage::Running);
            }
            DriverMessage::PauseRequest => {
                runtime.transition_to(State::Paused, None);
                self.emit_message(EmulatorMessage::Paused);
            }
        }
    }

    pub fn swap_frames(&mut self, new_frame: &Box<[RGBA8888; WIDTH * HEIGHT]>) {
        if let Ok(mut shared_frame) = self.frame.lock() {
            shared_frame.copy_from_slice(&new_frame[..]);
        }
    }

    pub fn get_shared_frame(&self) -> Arc<Mutex<Box<[RGBA8888; WIDTH * HEIGHT]>>> {
        Arc::clone(&self.frame)
    }
}
