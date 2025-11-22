use anyhow::{Context, Result};
use std::path::PathBuf;

use crate::event::{AppEvent, Event, EventHandler};
use ratatui::{
    DefaultTerminal,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
};
use tokio::{
    fs::File,
    io::{AsyncReadExt, AsyncSeekExt},
};

/// Application.
#[derive(Debug)]
pub struct App {
    pub current_frame: usize,
    pub total_frames: usize,
    pub movie_file: File,
    pub image_data: [u8; 1024],
    /// Is the application running?
    pub running: bool,
    /// Counter.
    pub counter: u8,
    /// Event handler.
    pub events: EventHandler,
}

impl App {
    /// Constructs a new instance of [`App`].
    pub async fn new(file: PathBuf) -> Result<Self> {
        let movie_file = tokio::fs::File::open(file).await.context("opening file")?;
        let size = movie_file.metadata().await?.len();
        let total_frames = (size / 1024) as usize;
        Ok(Self {
            running: true,
            counter: 0,
            events: EventHandler::new(),
            image_data: [0; 1024],
            current_frame: 0,
            total_frames,
            movie_file,
        })
    }

    /// Run the application's main loop.
    pub async fn run(mut self, mut terminal: DefaultTerminal) -> Result<()> {
        while self.running {
            terminal.draw(|frame| frame.render_widget(&self, frame.area()))?;
            match self.events.next().await? {
                Event::Tick => self.tick().await,
                Event::Crossterm(event) => match event {
                    crossterm::event::Event::Key(key_event)
                        if key_event.kind == crossterm::event::KeyEventKind::Press =>
                    {
                        self.handle_key_events(key_event)?
                    }
                    _ => {}
                },
                Event::App(app_event) => match app_event {
                    AppEvent::Increment => self.increment_counter(),
                    AppEvent::Decrement => self.decrement_counter(),
                    AppEvent::SkipForward(percent) => {
                        let frames_to_skip =
                            (self.total_frames).saturating_mul(percent as usize) / 100;
                        self.current_frame =
                            (self.current_frame + frames_to_skip) % self.total_frames;
                    }
                    AppEvent::Quit => self.quit(),
                },
            }
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`App`].
    pub fn handle_key_events(&mut self, key_event: KeyEvent) -> anyhow::Result<()> {
        match key_event.code {
            KeyCode::Esc | KeyCode::Char('q') => self.events.send(AppEvent::Quit),
            KeyCode::Char('c' | 'C') if key_event.modifiers == KeyModifiers::CONTROL => {
                self.events.send(AppEvent::Quit)
            }
            KeyCode::Up => self.events.send(AppEvent::SkipForward(10)),
            KeyCode::Right => self.events.send(AppEvent::Increment),
            KeyCode::Left => self.events.send(AppEvent::Decrement),
            // Other handlers you could add here.
            _ => {}
        }
        Ok(())
    }

    async fn next_frame(&mut self) {
        self.current_frame = (self.current_frame + 1) % self.total_frames;
        self.movie_file
            .seek(std::io::SeekFrom::Start((self.current_frame * 1024) as u64))
            .await
            .context("could not seek to next frame")
            .unwrap();
        let result = self.movie_file.read_exact(self.image_data.as_mut()).await;
        if let Err(e) = result {
            tracing::error!("could not read frame data: {}", e);
        }
    }

    /// Handles the tick event of the terminal.
    ///
    /// The tick event is where you can update the state of your application with any logic that
    /// needs to be updated at a fixed frame rate. E.g. polling a server, updating an animation.
    pub async fn tick(&mut self) {
        self.next_frame().await;
    }

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }

    pub fn increment_counter(&mut self) {
        self.counter = self.counter.saturating_add(1);
    }

    pub fn decrement_counter(&mut self) {
        self.counter = self.counter.saturating_sub(1);
    }
}
