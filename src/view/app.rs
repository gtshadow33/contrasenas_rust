use eframe::egui;
use eframe::App;
use crate::files::file_manager::*;
use crate::secure::encrypt::*;

pub struct PasswordApp {
    master_input: String,
    master_password: String, //  contraseña maestra guardada tras login
    logged_in: bool,
    message: String,
    service: String,
    username: String,
    password: String,
}

impl Default for PasswordApp {
    fn default() -> Self {
        Self {
            master_input: String::new(),
            master_password: String::new(),
            logged_in: false,
            message: String::new(),
            service: String::new(),
            username: String::new(),
            password: String::new(),
        }
    }
}

impl App for PasswordApp {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Gestor de Contraseñas");

            if !self.logged_in {
                ui.label("Introduce la contraseña maestra:");
                ui.add(egui::TextEdit::singleline(&mut self.master_input).password(true));

                if ui.button("Entrar").clicked() {
                    if crate::files::file_manager::verify_or_create_master(&self.master_input) {
                        self.logged_in = true;
                        self.message = "Acceso correcto".to_string();
                        self.master_password = self.master_input.clone(); //  guardamos la contraseña maestra
                    } else {
                        self.message = "Contraseña incorrecta".to_string();
                    }
                    self.master_input.clear(); // limpiamos solo el input de login
                }
                ui.label(&self.message);
            } else {
                ui.horizontal(|ui| {
                    ui.label("Servicio:");
                    ui.text_edit_singleline(&mut self.service);
                    ui.label("Usuario:");
                    ui.text_edit_singleline(&mut self.username);
                    ui.label("Contraseña:");
                    ui.add(egui::TextEdit::singleline(&mut self.password).password(true));
                    if ui.button("Agregar").clicked() {
                        let encrypted = encrypt_data(&self.master_password, &self.password); //  usar master_password
                        save_password(&PasswordEntry{
                            service: self.service.clone(),
                            username: self.username.clone(),
                            password: encrypted
                        });
                        self.message = format!("{} guardado", self.service);
                        self.service.clear();
                        self.username.clear();
                        self.password.clear();
                    }
                });

                ui.label(&self.message);

                ui.separator();
                ui.label("Contraseñas guardadas:");
                for entry in load_passwords() {
                    if ui.button(&entry.service).clicked() {
                        if let Some(pass) = decrypt_data(&self.master_password, &entry.password) { //  usar master_password
                            self.message = format!("{}:{} -> {}", entry.service, entry.username, pass);
                        } else {
                            self.message = "Error al descifrar".to_string();
                        }
                    }
                    if ui.button(format!("Eliminar {}", entry.service)).clicked() {
                        delete_password(&entry.service);
                        self.message = format!("{} eliminado", entry.service);
                    }
                }
            }
        });
    }
}
