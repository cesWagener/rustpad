use crossterm::event::{read, Event::Key, KeyCode::Char};
use crossterm::terminal::{enable_raw_mode, disable_raw_mode};
pub struct Editor {}
impl Editor {
    pub fn default() -> Self {
        Editor{}
    }
    pub fn run(&self){
        if let Err(err) = self.repl() {
            //Si self.repl devuelve un error, llamalo err
            panic!("{err:#?}");
        }
        print!("Adios.\r\n");
    }
    fn repl(&self) -> Result<(), std::io::Error> {
        //Devuelve el resultado y nada o error    
          enable_raw_mode()?;
          //Unwrap aborta el programa, ? devuelve el error de la funcion
        loop {
            if let Key(event) = read()? {
            //Si read, devuelve un OK y devuelve una Key, llamala evento y sigue
                println!("{event:?} \r");
                if let Char(c) = event.code { //Si el evenet.code (struct) es un char, llamalo c y continua
                    if c == 'q' {
                        break;
                    }
                }
            }
        }
    disable_raw_mode()?;
    Ok(())//Devuelve un Ok
    }
}