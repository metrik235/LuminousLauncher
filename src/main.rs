use eframe::egui;
use std::{
    ffi::OsString,
    path::PathBuf,
    process::Command,
};

#[derive(Default)]
struct LauncherApp {
    minecraft_dir: Option<PathBuf>,
    horizon_free_launcher: Option<PathBuf>,
    status: String,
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
            .add_filter("Horizon Free", &["exe"])
            .pick_file()
        {
            self.horizon_free_launcher = Some(path);
            self.status = "Horizon Free выбран.".into();
        }
    }

    fn validate_folder(&mut self) -> bool {
        let Some(path) = self.minecraft_dir.as_ref() else {
            self.status = "Сначала выберите папку с файлами Minecraft.".into();
            return false;
        };

        if !path.is_dir() {
            self.status = "Указанный путь не является папкой.".into();
            return false;
        }

        let has_assets = path.join("assets").is_dir();
        let has_versions = path.join("versions").is_dir();
        if has_assets && has_versions {
            self.status = "Папка найдена: assets и versions на месте.".into();
            true
        } else {
            self.status = "Не найдены assets и versions. Выберите корневую папку установленной Minecraft Java Edition.".into();
            false
        }
    }

    fn run_horizon_free(&mut self, args: Vec<OsString>, action: &str) {
        let Some(exe) = self.horizon_free_launcher.as_ref() else {
            self.status = "Сначала выберите исполняемый файл Horizon Free (horizon-launcher.exe).".into();
            return;
        };

        if !exe.is_file() {
            self.status = "Файл Horizon Free не найден.".into();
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
            Ok(_) => self.status = format!("{action}: команда Horizon Free запущена."),
            Err(error) => self.status = format!("Не удалось запустить Horizon Free: {error}"),
        }
    }

    fn use_offline_account(&mut self) {
        self.run_horizon_free(
            vec!["account".into(), "offline".into()],
            "Включение локального профиля",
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
        self.run_horizon_free(args, "Подготовка локальных игровых ресурсов");
    }

    fn play(&mut self) {
        self.run_horizon_free(vec!["play".into()], "Запуск игры");
    }
}

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Luminous Launcher");
            ui.label("Запуск Minecraft через Horizon Free");
            ui.add_space(12.0);

            ui.group(|ui| {
                ui.heading("Пути");
                if ui.button("Выбрать Horizon Free (horizon-launcher.exe)").clicked() {
                    self.choose_horizon_free_launcher();
                }
                ui.monospace(
                    self.horizon_free_launcher
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| "Horizon Free не выбран".into()),
                );

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Выбрать папку Minecraft").clicked() {
                        self.choose_minecraft_dir();
                    }
                    if ui.button("Проверить папку").clicked() {
                        self.validate_folder();
                    }
                });
                ui.monospace(
                    self.minecraft_dir
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| "Папка Minecraft не выбрана".into()),
                );
            });

            ui.add_space(12.0);
            ui.heading("Запуск Horizon Free");
            ui.horizontal_wrapped(|ui| {
                if ui.button("1. Локальный профиль").clicked() {
                    self.use_offline_account();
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
            ui.small("Нужна установленная Horizon Free. Выберите папку Minecraft Java Edition с уже имеющимися файлами assets и versions.");
            ui.small("Локальный профиль не требует регистрации в Luminous или входа Microsoft. Используйте игровые файлы из собственной копии Minecraft; лаунчер не скачивает их из неавторизованных источников.");
            ui.small("Команды Horizon Free запускаются в отдельных окнах.");
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([820.0, 560.0])
            .with_min_inner_size([620.0, 440.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Luminous Launcher",
        options,
        Box::new(|_cc| Ok(Box::<LauncherApp>::default())),
    )
}
