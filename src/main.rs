mod view;
mod secure;
mod files;
use view::app::PasswordApp;

fn main() {
    let options = eframe::NativeOptions::default();
    let _ = eframe::run_native(
        "Gestor de Contraseñas",
        options,
        Box::new(|_| Ok(Box::new(PasswordApp::default()))),
    );
}
