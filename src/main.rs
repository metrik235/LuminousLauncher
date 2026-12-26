use eframe::egui;
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    process::Command,
};

struct LauncherApp {
    minecraft_dir: Option<PathBuf>,
    horizon_launcher: Option<PathBuf>,
    status: String,
}

impl Default for LauncherApp {
    fn default() -> Self {
        Self {
            minecraft_dir: None,
            horizon_launcher: None,
            status: "Выберите Horizon Free и папку Minecraft.".into(),
        }
    }
}

impl LauncherApp {
    fn choose_minecraft_dir(&mut self) {
        if let Some(path) = rfd::FileDialog::new().pick_folder() {
            self.minecraft_dir = Some(resolve_game_dir(&path));
            self.status = "Путь выбран. Нажмите «Проверить папку».".into();
        }
    }

    fn choose_horizon_launcher(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("Horizon Free launcher", &["exe"])
            .pick_file()
        {
            self.horizon_launcher = Some(path);
            self.status = "Файл Horizon Free выбран.".into();
        }
    }

    fn validate_folder(&mut self) -> bool {
        let Some(path) = self.minecraft_dir.as_ref() else {
            self.status = "Сначала выберите папку экземпляра Prism или папку Minecraft.".into();
            return false;
        };

        let resolved = resolve_game_dir(path);
        if has_game_files(&resolved) {
            self.minecraft_dir = Some(resolved);
            self.status = "Папка найдена: assets и versions на месте.".into();
            true
        } else {
            self.status = "Не найдены assets и versions. Выберите папку .minecraft внутри экземпляра Prism.".into();
            false
        }
    }

    fn run_horizon(&mut self, args: Vec<OsString>, action: &str) {
        let Some(exe) = self.horizon_launcher.as_ref() else {
            self.status = "Сначала выберите horizon-launcher.exe.".into();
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
            command.creation_flags(0x00000010);
        }

        match command.spawn() {
            Ok(_) => self.status = format!("{action}: процесс запущен. Дождитесь результата в отдельном окне."),
            Err(error) => self.status = format!("Не удалось запустить Horizon Free: {error}"),
        }
    }

    fn install_or_update(&mut self) {
        self.run_horizon(vec!["install".into(), "latest".into()], "Установка/обновление");
    }

    fn set_offline_account(&mut self) {
        self.run_horizon(vec!["account".into(), "offline".into()], "Локальный офлайн-профиль");
    }

    fn prepare(&mut self) {
        if !self.validate_folder() {
            return;
        }
        let Some(path) = self.minecraft_dir.clone() else {
            return;
        };
        self.run_horizon(
            vec!["prepare".into(), "--minecraft".into(), path.into_os_string()],
            "Подготовка игровых файлов",
        );
    }

    fn play(&mut self) {
        self.run_horizon(vec!["play".into()], "Запуск игры");
    }
}

fn has_game_files(path: &Path) -> bool {
    path.is_dir() && path.join("assets").is_dir() && path.join("versions").is_dir()
}

fn resolve_game_dir(path: &Path) -> PathBuf {
    if has_game_files(path) {
        return path.to_path_buf();
    }

    let nested = path.join(".minecraft");
    if has_game_files(&nested) {
        return nested;
    }

    path.to_path_buf()
}

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("LUMINOUS");
                ui.label(egui::RichText::new("LAUNCHER").small().color(egui::Color32::from_rgb(125, 165, 255)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new("HORIZON FREE").small().weak());
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(8.0);
            ui.heading("Готов к запуску?");
            ui.label("Настрой один раз — затем подготовь файлы и запускай игру.");
            ui.add_space(12.0);

            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("01").strong().color(egui::Color32::from_rgb(125, 165, 255)));
                    ui.heading("Пути и файлы");
                });
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Выбрать Horizon Free…").clicked() {
                        self.choose_horizon_launcher();
                    }
                    if ui.button("Выбрать папку Minecraft…").clicked() {
                        self.choose_minecraft_dir();
                    }
                    if ui.button("Проверить папку").clicked() {
                        self.validate_folder();
                    }
                });
                ui.small(format!("Horizon: {}", self.horizon_launcher.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "не выбран".into())));
                ui.small(format!("Minecraft: {}", self.minecraft_dir.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "не выбрана".into())));
                ui.small("Для Prism выбери папку экземпляра — Luminous попробует найти .minecraft внутри автоматически.");
            });

            ui.add_space(10.0);
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("02").strong().color(egui::Color32::from_rgb(125, 165, 255)));
                    ui.heading("Подготовка");
                });
                ui.label("Команды Horizon Free выполняются в отдельном окне, чтобы были видны сообщения и ошибки.");
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Установить / обновить Horizon").clicked() {
                        self.install_or_update();
                    }
                    if ui.button("Включить офлайн-профиль").clicked() {
                        self.set_offline_account();
                    }
                    if ui.button("Подготовить файлы").clicked() {
                        self.prepare();
                    }
                });
            });

            ui.add_space(10.0);
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("03").strong().color(egui::Color32::from_rgb(125, 165, 255)));
                    ui.heading("Игра");
                });
                if ui.add_sized([ui.available_width(), 42.0], egui::Button::new(
                    egui::RichText::new("▶   ЗАПУСТИТЬ MINECRAFT").strong()
                )).clicked() {
                    self.play();
                }
            });

            ui.add_space(10.0);
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("СТАТУС").strong());
                ui.label(&self.status);
            });
            ui.add_space(4.0);
            ui.label(egui::RichText::new(
                "Важно: Luminous — интерфейс для Horizon Free, а не сам игровой движок. Используй собственные игровые файлы. Поддерживаемые версии и требования смотри в документации установленного Horizon Free."
            ).small().weak());
            ui.label(egui::RichText::new(
                "Запуск команды означает только старт процесса — дождись результата в его окне, прежде чем переходить к следующему шагу."
            ).small().weak());
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([820.0, 640.0])
            .with_min_inner_size([620.0, 480.0]),
        vsync: true,
        multisampling: 0,
        depth_buffer: 0,
        stencil_buffer: 0,
        ..Default::default()
    };

    eframe::run_native(
        "Luminous Launcher",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            let mut style = (*cc.egui_ctx.style()).clone();
            style.spacing.item_spacing = egui::vec2(12.0, 10.0);
            style.spacing.button_padding = egui::vec2(14.0, 9.0);
            cc.egui_ctx.set_style(style);
            Ok(Box::<LauncherApp>::default())
        }),
    )
}
