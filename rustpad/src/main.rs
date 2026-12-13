use std::io::{self, Read};
use crossterm::terminal::enable_raw_mode;
use crossterm::terminal::disable_raw_mode;
fn main(){
    enable_raw_mode().unwrap();  //Todas las funciones devuelven un 
    // "struct" con el resultado y el error, unwrap lo interpreta y si da error, 
    // el programa aborta
    for b in io::stdin().bytes() {
        match b {
            Ok(b) => { //Si b es OK (no error)
                let c = b as char; 
                if c == 'q' {
                    break;
                }
                if c.is_control() {
                println!("Binary: {b:08b} ASCII: {b:#03} \r");
                } else {
                println!("Binary: {b:08b} ASCII: {b:#03} Caracter: {c:#?}\r");    
                }
            }
            Err(err) => println!("Error: {err}"),
        }

    }
    disable_raw_mode().unwrap();
}
