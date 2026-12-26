use eframe::egui;
use std::{
    ffi::OsString,
    path::PathBuf,
    process::Command,
};

#[derive(Default)]
struct LauncherApp {
    minecraft_dir: Option<PathBuf>,
    horizon_launcher: Option<PathBuf>,
    status: String,
}

impl LauncherApp {
    fn choose_minecraft_dir(&mut self) {
        if let Some(path) = rfd::FileDialog::new().pick_folder() {
            self.minecraft_dir = Some(path);
            self.status = "Папка Minecraft выбрана.".into();
        }
    }

    fn choose_horizon_launcher(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Horizon Launcher", &["exe"])
            .pick_file()
        {
            self.horizon_launcher = Some(path);
            self.status = "Horizon Launcher выбран.".into();
        }
    }

    fn validate_folder(&mut self) {
        let Some(path) = self.minecraft_dir.as_ref() else {
            self.status = "Сначала выберите папку Minecraft.".into();
            return;
        };

        if !path.is_dir() {
            self.status = "Указанный путь не является папкой.".into();
            return;
        }

        let has_assets = path.join("assets").is_dir();
        let has_versions = path.join("versions").is_dir();
        self.status = match (has_assets, has_versions) {
            (true, true) => "Папка похожа на установку Minecraft: найдены assets и versions.".into(),
            (true, false) => "Найдена assets, но отсутствует versions.".into(),
            (false, true) => "Найдена versions, но отсутствует assets.".into(),
            (false, false) => "Не найдены assets и versions. Выберите корневую папку игры.".into(),
        };
    }

    fn run_horizon(&mut self, args: Vec<OsString>, action: &str) {
        let Some(exe) = self.horizon_launcher.as_ref() else {
            self.status = "Сначала укажите файл horizon-launcher.exe.".into();
            return;
        };

        if !exe.is_file() {
            self.status = "Файл Horizon Launcher не найден.".into();
            return;
        }

        let mut command = Command::new(exe);
        command.args(args);

        // Show Horizon's CLI output and Microsoft device-code sign-in in a
        // separate console window instead of hiding it inside the GUI process.
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x00000010); // CREATE_NEW_CONSOLE
        }

        match command.spawn() {
            Ok(_) => self.status = format!("{action}: команда Horizon запущена в отдельном окне."),
            Err(error) => self.status = format!("Не удалось запустить Horizon: {error}"),
        }
    }

    fn install_horizon(&mut self) {
        self.run_horizon(
            vec!["install".into(), "latest".into()],
            "Установка/обновление Horizon",
        );
    }

    fn sign_in(&mut self) {
        self.run_horizon(
            vec!["account".into(), "sign-in".into()],
            "Вход в аккаунт",
        );
    }

    fn prepare(&mut self) {
        let Some(path) = self.minecraft_dir.clone() else {
            self.status = "Сначала выберите папку Minecraft.".into();
            return;
        };

        let mut args = vec!["prepare".into(), "--minecraft".into()];
        args.push(path.into_os_string());
        self.run_horizon(args, "Подготовка ресурсов");
    }

    fn play(&mut self) {
        self.run_horizon(vec!["play".into()], "Запуск Horizon");
    }
}

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Luminous Launcher");
            ui.label("Minecraft Java 1.21.11 — совместимость через Horizon Rust");
            ui.add_space(12.0);

            ui.group(|ui| {
                ui.heading("Пути");
                ui.horizontal(|ui| {
                    if ui.button("Выбрать horizon-launcher.exe").clicked() {
                        self.choose_horizon_launcher();
                    }
                });
                ui.monospace(
                    self.horizon_launcher
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| "Horizon Launcher не выбран".into()),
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
            ui.heading("Horizon Rust");
            ui.horizontal_wrapped(|ui| {
                if ui.button("1. Установить / обновить Horizon").clicked() {
                    self.install_horizon();
                }
                if ui.button("2. Войти через Microsoft").clicked() {
                    self.sign_in();
                }
                if ui.button("3. Подготовить ресурсы").clicked() {
                    self.prepare();
                }
                if ui.button("4. Запустить игру").clicked() {
                    self.play();
                }
            });

            ui.add_space(12.0);
            ui.separator();
            ui.label("Статус:");
            ui.label(&self.status);

            ui.add_space(8.0);
            ui.small("Важно: Horizon требует Microsoft-аккаунт с Minecraft: Java Edition. Ely.by не заменяет эту авторизацию.");
            ui.small("Horizon использует собственную актуальную сборку Rust; совместимость 1.21.11 означает подключение к серверам этого протокола, а не запуск старого Java-клиента 1.21.11.");
            ui.small("Команды Horizon открываются в отдельных окнах, чтобы показывать ход установки, входа и подготовки.");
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
