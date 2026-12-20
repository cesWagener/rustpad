use crossterm::event::{read, Event, Event::Key, KeyCode::Char, KeyEvent, KeyModifiers, };
use crossterm::queue;
use crossterm::style::{Print};
mod terminal;
use terminal::Terminal;
use std::io::{stdout, Write};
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
    
    fn repl(&mut self) -> Result<(), std::io::Error> {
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
                _ => (),
            }            
        }
    }
    fn refresh_screen(&self) -> Result<(),std::io::Error> {
        Terminal::hide_cursor()?;
        if self.should_quit {
          Terminal::clear_screen()?;
          queue!(stdout(),Print("Goodbye.\r\n"))?;
          Write::flush(&mut stdout())?;

        } else {
        self.draw_rows()?;
        Terminal::move_cursor_to(0,0)?;
        Terminal::show_cursor()?;
        }
        Ok(())
    }
    fn draw_rows(&self) -> Result<(),std::io::Error> {
        
        let height = Terminal::size()?.1;
        for current_row in 0..height {
            queue!(stdout(),Print("~"))?;
            if current_row + 1 < height {
                queue!(stdout(),Print("\r\n"))?;
            }
        Write::flush(&mut stdout());
        }
    Ok(())
    }
}