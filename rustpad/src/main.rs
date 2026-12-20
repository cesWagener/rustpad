#![warn(clippy::all, clippy::pedantic, clippy::print_stdout)] //avisame de todo con todo lujo de detalles
mod editor; 
use editor::Editor;
fn main(){
  Editor::default().run();
}
