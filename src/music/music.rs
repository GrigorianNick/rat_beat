use std::{path::PathBuf, sync::mpsc::Receiver, time::Duration, vec};

use crate::music::cmd::Cmd;
use std::fs::File;
use std::io::BufReader;
use rodio::Decoder;

pub struct MusicPlayer {
    repeating: bool,
    sink: rodio::Sink,
    rx: Receiver<Cmd>,
    queue: Vec<PathBuf>,
}

impl MusicPlayer{
    pub fn new(rx: Receiver<Cmd>) -> Self {
        let (sink, _) = rodio::Sink::new();
        MusicPlayer { repeating: false, sink: sink, rx: rx, queue: vec![] }
    }

    fn append(&mut self, file: PathBuf) {
        self.queue.push(file.clone());
        let music_file = BufReader::new(File::open(file).unwrap());
        self.sink.append(Decoder::try_from(music_file).unwrap());
    }

    fn get_cmd(&self) -> Result<Cmd, Box<dyn std::error::Error>> {
        if self.repeating {
            Ok(self.rx.recv()?)
        } else {
            Ok(self.rx.recv_timeout(Duration::from_millis(25))?)
        }
    }

    pub fn play(&mut self) {
        let handle = rodio::OutputStreamBuilder::open_default_stream()
                .expect("open default audio stream");

        self.sink = rodio::Sink::connect_new(&handle.mixer());
        loop {
            let cmd = self.get_cmd();
            match cmd {
                Ok(Cmd::Start(file)) => {
                    self.sink.clear();
                    self.queue.clear();
                    self.append(file);
                    self.sink.play();

                },
                Ok(Cmd::Enqueue(file)) => {
                    self.append(file);
                }
                Ok(Cmd::TogglePause) => {
                    if self.sink.is_paused() {
                        self.sink.play();
                    } else {
                        self.sink.pause();
                    }
                }
                Ok(Cmd::Quit) => {return;},
                Err(_) => {
                    if self.repeating && self.sink.empty() {
                        for p in &self.queue {
                            let music_file = BufReader::new(File::open(p).unwrap());
                            self.sink.append(Decoder::try_from(music_file).unwrap());
                        }
                    }
                },
            }
        }
    }
}