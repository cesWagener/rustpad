use crossterm::event::{read, Event::Key, KeyCode::Char, KeyEvent, KeyModifiers};
use crossterm::terminal::{enable_raw_mode, disable_raw_mode};
pub struct Editor {
    should_quit: bool,
}
impl Editor {
    pub fn default() -> Self {
        Editor{
            should_quit: false
        }
    }
    pub fn run(&mut self){
        if let Err(err) = self.repl() {
            //Si self.repl devuelve un error, llamalo err
            panic!("{err:#?}");
        }
        print!("Adiós.\r\n");
    }
    fn repl(&mut self) -> Result<(), std::io::Error> {
        //Devuelve el resultado y nada o error    
          enable_raw_mode()?;
          //Unwrap aborta el programa, ? devuelve el error de la funcion
        loop {
           if let Key(KeyEvent { 
            code, modifiers, kind, state
         }) = read()? {
            println!("Código: {code:?} Modificadores: {modifiers:?} Tipo: {kind:?} Estado: {state:?} \r");
            match code {
                Char('q') if modifiers == KeyModifiers::CONTROL => {
                    self.should_quit = true;
                },
                _ => (),
            }
         }
         if self.should_quit { break; }
        }
    disable_raw_mode()?;
    Ok(())//Devuelve un Ok
    }
}