use eframe::egui;
use eframe::App;

use crate::files::file_manager::*;
use crate::secure::encrypt::*;

pub struct PasswordApp {
    // Login
    master_input: String,
    master_password: String,
    logged_in: bool,
    message: String,

    // Nueva contraseña
    service: String,
    username: String,
    password: String,

    // 🔐 Cambiar contraseña maestra
    show_change_master: bool,
    old_master: String,
    new_master: String,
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

            show_change_master: false,
            old_master: String::new(),
            new_master: String::new(),
        }
    }
}

impl App for PasswordApp {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Gestor de Contraseñas");

            // ================= LOGIN =================
            if !self.logged_in {
                ui.label("Introduce la contraseña maestra:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.master_input)
                        .password(true)
                        .desired_width(200.0),
                );

                if ui.button("Entrar").clicked() {
                    if verify_or_create_master(&self.master_input) {
                        self.logged_in = true;
                        self.master_password = self.master_input.clone();
                        self.message = "Acceso correcto".to_string();
                    } else {
                        self.message = "Contraseña incorrecta".to_string();
                    }
                    self.master_input.clear();
                }

                ui.label(&self.message);
                return;
            }

            // ================= LOGEADO =================
            ui.horizontal(|ui| {
                if ui.button("Cambiar contraseña maestra").clicked() {
                    self.show_change_master = true;
                }
            });

            ui.separator();

            // ================= AGREGAR =================
            ui.group(|ui| {
                ui.label("Agregar nueva contraseña");

                ui.horizontal(|ui| {
                    ui.label("Servicio:");
                    ui.text_edit_singleline(&mut self.service);
                });

                ui.horizontal(|ui| {
                    ui.label("Usuario:");
                    ui.text_edit_singleline(&mut self.username);
                });

                ui.horizontal(|ui| {
                    ui.label("Contraseña:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.password)
                            .password(true),
                    );
                });

                if ui.button("Agregar").clicked() {
                    let encrypted =
                        encrypt_data(&self.master_password, &self.password);

                    save_password(&PasswordEntry {
                        service: self.service.clone(),
                        username: self.username.clone(),
                        password: encrypted,
                    });

                    self.message = format!("{} guardado", self.service);
                    self.service.clear();
                    self.username.clear();
                    self.password.clear();
                }
            });

            ui.separator();

            // ================= LISTA =================
            ui.group(|ui| {
                ui.label("Contraseñas guardadas");

                for entry in load_passwords() {
                    ui.horizontal(|ui| {
                        if ui.button(&entry.service).clicked() {
                            if let Some(pass) =
                                decrypt_data(&self.master_password, &entry.password)
                            {
                                self.message = format!(
                                    "{} : {} → {}",
                                    entry.service, entry.username, pass
                                );
                            } else {
                                self.message = "Error al descifrar".to_string();
                            }
                        }

                        if ui.button("Eliminar").clicked() {
                            delete_password(&entry.service);
                            self.message =
                                format!("{} eliminado", entry.service);
                        }
                    });
                }
            });

            ui.label(&self.message);
        });

        // ================= VENTANA CAMBIO =================
        if self.show_change_master {
            egui::Window::new("Cambiar contraseña maestra")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label("Contraseña actual:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.old_master)
                            .password(true),
                    );

                    ui.label("Nueva contraseña:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.new_master)
                            .password(true),
                    );

                    ui.horizontal(|ui| {
                        if ui.button("Guardar").clicked() {
                            if change_master_password(
                                &self.old_master,
                                &self.new_master,
                            ) {
                                self.master_password =
                                    self.new_master.clone();
                                self.message =
                                    "Contraseña maestra actualizada"
                                        .to_string();
                                self.show_change_master = false;
                            } else {
                                self.message =
                                    "Contraseña actual incorrecta"
                                        .to_string();
                            }

                            self.old_master.clear();
                            self.new_master.clear();
                        }

                        if ui.button("Cancelar").clicked() {
                            self.show_change_master = false;
                            self.old_master.clear();
                            self.new_master.clear();
                        }
                    });
                });
        }
    }
}
