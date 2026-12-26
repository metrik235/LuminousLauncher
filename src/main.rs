use eframe::egui;
use std::{
    ffi::OsString,
    path::PathBuf,
    process::Command,
};

const HORIZON_FREE_VERSION: &str = "26.4.1";

struct LauncherApp {
    minecraft_dir: Option<PathBuf>,
    horizon_free_launcher: Option<PathBuf>,
    offline_name: String,
    status: String,
}

impl Default for LauncherApp {
    fn default() -> Self {
        Self {
            minecraft_dir: None,
            horizon_free_launcher: None,
            offline_name: "Player".into(),
            status: "Выберите Horizon Free и папку с вашими файлами Minecraft.".into(),
        }
    }
}

impl LauncherApp {
    fn choose_minecraft_dir(&mut self) {
        if let Some(path) = rfd::FileDialog::new().pick_folder() {
            self.minecraft_dir = Some(path);
            self.status = "Папка Minecraft выбрана.".into();
        }
    }

    fn choose_horizon_free_launcher(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Horizon Free launcher", &["exe"])
            .pick_file()
        {
            self.horizon_free_launcher = Some(path);
            self.status = "Исполняемый файл Horizon Free выбран.".into();
        }
    }

    fn validate_folder(&mut self) -> bool {
        let Some(path) = self.minecraft_dir.as_ref() else {
            self.status = "Сначала выберите папку Minecraft.".into();
            return false;
        };

        if !path.is_dir() {
            self.status = "Выбранный путь не является папкой.".into();
            return false;
        }

        let has_assets = path.join("assets").is_dir();
        let has_versions = path.join("versions").is_dir();
        if has_assets && has_versions {
            self.status = "Папка содержит assets и versions.".into();
            true
        } else {
            self.status = "Не найдены assets и versions. Нужна корневая папка вашей установки Minecraft Java Edition.".into();
            false
        }
    }

    fn run_horizon_free(&mut self, args: Vec<OsString>, action: &str) {
        let Some(exe) = self.horizon_free_launcher.as_ref() else {
            self.status = "Сначала выберите horizon-launcher.exe из установленной Horizon Free.".into();
            return;
        };

        if !exe.is_file() {
            self.status = "Файл Horizon Free не найден. Проверьте путь.".into();
            return;
        }

        let mut command = Command::new(exe);
        command.args(args);

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x00000010); // CREATE_NEW_CONSOLE
        }

        match command.spawn() {
            Ok(_) => self.status = format!("{action}: команда отправлена Horizon Free. Подробности — в отдельном окне."),
            Err(error) => self.status = format!("Не удалось запустить Horizon Free: {error}"),
        }
    }

    fn install_or_update(&mut self) {
        self.run_horizon_free(
            vec!["install".into(), "latest".into()],
            "Установка/обновление движка Horizon Free",
        );
    }

    fn select_offline_profile(&mut self) {
        let name = self.offline_name.trim();
        let valid = (3..=16).contains(&name.len())
            && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');

        if !valid {
            self.status = "Имя офлайн-профиля: 3–16 символов, только латинские буквы, цифры и _.".into();
            return;
        }

        self.run_horizon_free(
            vec!["account".into(), "offline".into(), name.into()],
            "Выбор локального профиля",
        );
    }

    fn prepare(&mut self) {
        if !self.validate_folder() {
            return;
        }

        let Some(path) = self.minecraft_dir.clone() else {
            return;
        };

        let mut args = vec!["prepare".into(), "--minecraft".into()];
        args.push(path.into_os_string());
        self.run_horizon_free(args, "Подготовка ресурсов Horizon Free");
    }

    fn play(&mut self) {
        self.run_horizon_free(vec!["play".into()], "Запуск Horizon Free");
    }
}

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Luminous Launcher");
            ui.label("Запуск через Horizon Free");
            ui.add_space(8.0);

            ui.group(|ui| {
                ui.heading("Компоненты");
                if ui.button("Выбрать horizon-launcher.exe").clicked() {
                    self.choose_horizon_free_launcher();
                }
                ui.monospace(
                    self.horizon_free_launcher
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| "Horizon Free не выбран".into()),
                );

                ui.add_space(8.0);
                if ui.button("Выбрать папку Minecraft").clicked() {
                    self.choose_minecraft_dir();
                }
                ui.monospace(
                    self.minecraft_dir
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| "Папка Minecraft не выбрана".into()),
                );
                if ui.button("Проверить папку").clicked() {
                    self.validate_folder();
                }
            });

            ui.add_space(12.0);
            ui.group(|ui| {
                ui.heading("Профиль без Microsoft-входа");
                ui.label("Имя игрока (3–16 символов, A–Z, 0–9, _):");
                ui.text_edit_singleline(&mut self.offline_name);
                if ui.button("1. Выбрать локальный профиль").clicked() {
                    self.select_offline_profile();
                }
            });

            ui.add_space(12.0);
            ui.heading("Управление игрой");
            ui.horizontal_wrapped(|ui| {
                if ui.button("Установить / обновить Horizon Free").clicked() {
                    self.install_or_update();
                }
                if ui.button("2. Подготовить ресурсы").clicked() {
                    self.prepare();
                }
                if ui.button("3. Запустить игру").clicked() {
                    self.play();
                }
            });

            ui.add_space(12.0);
            ui.separator();
            ui.label("Статус:");
            ui.label(&self.status);

            ui.add_space(8.0);
            ui.colored_label(
                egui::Color32::YELLOW,
                format!("Ограничение версии: текущий Horizon Free README указывает Minecraft {HORIZON_FREE_VERSION}. Запуск Minecraft Java 1.21.11 этим движком не подтверждён и не поддерживается заявленной версией."),
            );
            ui.small("Luminous не требует регистрации и не выполняет Microsoft-вход. Локальный профиль Horizon Free предназначен для офлайн-игры и серверов, допускающих offline-mode.");
            ui.small("Используйте собственные игровые файлы. Horizon Free не поставляет Minecraft assets. Команды запускаются в отдельных окнах, чтобы были видны сообщения об ошибках.");
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([860.0, 650.0])
            .with_min_inner_size([640.0, 520.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Luminous Launcher",
        options,
        Box::new(|_cc| Ok(Box::<LauncherApp>::default())),
    )
}
