use crossterm::event::{read, Event, Event::Key, KeyCode::Char, KeyEvent, KeyModifiers, };
use std::io::Error;
mod terminal;
use terminal::{Terminal, Size, Position};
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
         self.refresh_screen()?;
            Self::welcome()?;
        loop {
            
           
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
                _ => (),
            }            
        }
    }
    fn refresh_screen(&self) -> Result<(),Error> {
        Terminal::hide_cursor()?;
        if self.should_quit {
          Terminal::clear_screen()?;
          Terminal::print("Goodbye\r\n")?;

        } else {
        Self::draw_rows()?;
        Terminal::move_cursor_to(Position { x: 0, y: 0 })?;
        Terminal::show_cursor()?;
        Terminal::execute()?;
        }
        Ok(())
    }
    fn draw_rows() -> Result<(),Error> {
        
        let Size{height, ..} = Terminal::size()?;
            for current_row in 0..height {
            Terminal::clear_line()?;
            Terminal::print("~")?;
            if current_row + 1 < height {
                Terminal::print("\r\n")?;
            }
        }
    Ok(())
    }
    fn welcome() -> Result<(),Error>{
        let tam = Terminal::size()?;
        let msg_position =  Position{
            x: tam.width / 2,
            y: tam.height / 3,
        };
        Terminal::move_cursor_to(msg_position)?;
        Terminal::print("Welcome to Rustpad, version 0.1")?;
        Terminal::execute()?;
        Ok(())
    }
}