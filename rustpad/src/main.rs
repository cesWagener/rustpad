#![warn(clippy::all, clippy::pedantic)] //avisame de todo con todo lujo de detalles
mod editor; 
use editor::Editor;
fn main(){
  let editor = Editor::default();
  editor.run();
}
