use crossterm::event::{Event::{self, Key}, KeyCode::{Char, Down, End, Home, Left, PageDown, PageUp, Right, Up}, KeyEvent, KeyModifiers, read, };
use std::{env, io::Error};
mod terminal;
use terminal::{Terminal, Size, Position};
const NAME: &str = env!("CARGO_PKG_NAME");
const VERSION: &str = env!("CARGO_PKG_VERSION");
pub struct Editor {
    should_quit: bool,
    location:   Position,         //Location on document
    cursor_position: Position,    //Cursos position
    terminal_size: Size,
}
impl Editor {
    pub const fn default() -> Self {
        Self{
            should_quit: false,
            location: Position { x: 0, y: 0 },
            cursor_position: Position { x: 0, y: 0 },
            terminal_size: Size { height: 0, width: 0 },
            }

    }
    pub fn run(&mut self){

        self.cursor_position = Terminal::initialize().unwrap();
        Self::draw_rows();
        self.cursor_position =  Terminal::move_cursor_to(Position { x: 0, y: 0 }).unwrap();
        let result = self.repl();
        Terminal::terminate().unwrap();
        result.unwrap();
    } 
    fn repl(&mut self) -> Result<(), Error> {
        
        Terminal::show_cursor()?;
        Terminal::execute()?;
        loop {               
            if self.should_quit {
                self.refresh_screen()?;
                break;
            } 
            let event = read()?;
            self.terminal_size = Terminal::size()?;
            self.evaluate_event(&event);
            Terminal::execute()?;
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
                Right => {
                    if self.cursor_position.x < self.terminal_size.width.saturating_sub(1) {
                    self.cursor_position = Terminal::move_cursor_to(Position { x: (self.cursor_position.x+1), y: (self.cursor_position.y) }).unwrap();
                    }
                },
                Left => {
                     if self.cursor_position.x > 0  {
                    self.cursor_position = Terminal::move_cursor_to(Position { x: (self.cursor_position.x-1), y: (self.cursor_position.y) }).unwrap();
                    }
                },
                Up => {
                     if self.cursor_position.y > 0 {
                    self.cursor_position = Terminal::move_cursor_to(Position { x: (self.cursor_position.x), y: (self.cursor_position.y-1) }).unwrap();
                    }
                },
                Down => {
                     if self.cursor_position.y < self.terminal_size.height.saturating_sub(1){
                    self.cursor_position = Terminal::move_cursor_to(Position { x: (self.cursor_position.x), y: (self.cursor_position.y+1) }).unwrap();
                    }
                },
                PageUp => {
                    self.cursor_position = Terminal::move_cursor_to(Position { x: (self.cursor_position.x), y: (0) }).unwrap();
                },
                PageDown => {
                    self.cursor_position = Terminal::move_cursor_to(Position { x: (self.cursor_position.x), y: (self.terminal_size.height.saturating_sub(1)) }).unwrap();
                },
                Home => {
                    self.cursor_position = Terminal::move_cursor_to(Position { x: (self.terminal_size.width.saturating_sub(1)), y: (self.cursor_position.y) }).unwrap();
                },
                End => {
                    self.cursor_position = Terminal::move_cursor_to(Position { x: (0), y: (self.cursor_position.y) }).unwrap();
                },
                _ => (),
            }            
        }
    }
    fn refresh_screen(&self) -> Result<(),Error> {
        Terminal::hide_cursor()?;
        Terminal::clear_screen()?;
        Terminal::show_cursor()?;
        Terminal::print("Goodbye\r\n")?;
        Terminal::execute()?;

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
        welcome_msg.truncate(tam.width);
        Terminal::print(&welcome_msg)?;
        Terminal::execute()?;
        Ok(())
    }
    fn draw_empty_row() -> Result<(),Error> {
        Terminal::print("~")?;
        Ok(())
    }
}