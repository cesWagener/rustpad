use crossterm::{cursor::MoveUp, event::{Event::{self, Key}, KeyCode::{Char, Left}, KeyEvent, KeyModifiers, read, }};
use std::{env, io::Error};
mod terminal;
use terminal::{Terminal, Size, Position};
const NAME: &str = env!("CARGO_PKG_NAME");
const VERSION: &str = env!("CARGO_PKG_VERSION");
pub struct Editor {
    should_quit: bool,
}
impl Editor {
    pub const fn default() -> Self {
        Self{
            should_quit: false,
        }
    }
    pub fn run(&mut self){

        Terminal::initialize().unwrap();
        let result = self.repl();
        Terminal::terminate().unwrap();
        result.unwrap();
    } 
    fn repl(&mut self) -> Result<(), Error> {
        
        loop {
            self.refresh_screen()?;
            if self.should_quit {break;}
            let event = read()?;
            self.evaluate_event(&event);
           
        }
    Ok(())//Devuelve un Ok
    }
    fn evaluate_event(&mut self, event: &Event) { //event es una referencia a una variable de tipo Event
        if let Key(KeyEvent { code, modifiers, .. }) = event //De event extraigo code y modifiers
        {
            match code {
                Char('q') if *modifiers == KeyModifiers::CONTROL => {
                self.should_quit = true;
                },
                Left => {
                    Terminal::move_cursor_up();
                }
                _ => (),
            }            
        }
    }
    fn refresh_screen(&self) -> Result<(),Error> {
        Terminal::hide_cursor()?;
        if self.should_quit {
          Terminal::clear_screen()?;
          Terminal::print("Goodbye\r\n")?;
          Terminal::execute()?;

        } else {
        Self::draw_rows()?;
        Terminal::save_cursor()?;
        Terminal::move_cursor_to(Position { x: 0, y: 0 })?;
        Terminal::show_cursor()?;
        Terminal::restore_cursor()?;
        Terminal::execute()?;
        }
        Ok(())
    }
    fn draw_rows() -> Result<(),Error> {
        
        let Size{height, ..} = Terminal::size()?;
            for current_row in 0..height {
            Terminal::clear_line()?;
            #[allow(clippy::integer_division)]
            if current_row == height / 3 {
                Self::welcome()?;
            } else {
                Self::draw_empty_row()?;
            }
            if current_row.saturating_add(1) < height {
                Terminal::print("\r\n")?;
            }
        }
    Ok(())
    }
    fn welcome() -> Result<(),Error>{
        let mut welcome_msg = format!("{NAME} editor -- version {VERSION}");
        let tam = Terminal::size()?;
        let len = welcome_msg.len();
        #[allow(clippy::integer_division)]
        let padding = (tam.width.saturating_sub(len)) / 2;
        let spaces = " ".repeat(padding.saturating_sub(1));
        welcome_msg = format!("~{spaces}{welcome_msg}");
        welcome_msg.truncate(tam.width as usize);
        Terminal::print(&welcome_msg)?;
        Terminal::execute()?;
        Ok(())
    }
    fn draw_empty_row() -> Result<(),Error> {
        Terminal::print("~")?;
        Ok(())
    }
}