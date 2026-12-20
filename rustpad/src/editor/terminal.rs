use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::{queue,Command};
use crossterm::style::{Print};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, size, Clear, ClearType};
use std::io::{stdout, Write, Error};
use core::fmt::Display;

#[derive(Copy,Clone)]
pub struct Size {
    pub height: u16,
    pub width:  u16,
}
#[derive(Copy,Clone)]
pub struct Position {
    pub x: u16,
    pub y:  u16,
}
pub struct Terminal;
impl Terminal {
    pub fn terminate() -> Result<(), Error> {
        Self::execute()?; //Makes sure nothing is in queue
        disable_raw_mode()?;
        Ok(())
    }
    pub fn initialize() -> Result<(), Error> {
        enable_raw_mode()?;
        Self::clear_screen()?;
        Self::move_cursor_to(Position { x: 0, y: 0 })?;
        Self::execute()?;
        Ok(())
    }
    pub fn clear_screen() -> Result<(), Error> {
        Self::queue_command(Clear(ClearType::All))?;
        Ok(())
    }
        pub fn move_cursor_to(position: Position) -> Result<(), Error> {
        Self::queue_command(MoveTo(position.x , position.y))?;
        Ok(())
    }
    pub fn size() -> Result<Size, Error> {
        let (width, height) = size()?;
        Ok(Size {height, width}) //Devuelve una estructura OK con el struct de Size
    }
    pub fn hide_cursor() -> Result<(), Error> {
        Self::queue_command(Hide)?;
        Ok(())
    }
    pub fn show_cursor() -> Result<(), Error> {
        Self::queue_command(Show)?;
        Ok(())
    }
    pub fn execute() -> Result<(),Error> {
        stdout().flush()?;
        Ok(())
    }
    pub fn print(string: impl Display) -> Result<(),Error> { //Toma como entrada un string con el trait Display
        Self::queue_command(Print(string))
    }
    pub fn clear_line() -> Result<(), Error> {
        Self::queue_command(Clear(ClearType::CurrentLine))?;
        Ok(())
    }
    pub fn queue_command<T:Command>(command :T) -> Result<(), Error> {
        queue!(stdout(),command)?;
        Ok(())
    }
}