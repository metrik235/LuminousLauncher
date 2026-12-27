use eframe::egui;
use mc_launcher_core::prelude::*;
use std::{
    path::{Path, PathBuf},
    process::Command,
    sync::mpsc::{self, Receiver},
    thread,
    time::Duration,
};

struct LauncherApp {
    minecraft_dir: Option<PathBuf>,
    version: String,
    player_name: String,
    status: String,
    busy: bool,
    worker: Option<Receiver<String>>,
}

impl Default for LauncherApp {
    fn default() -> Self {
        Self {
            minecraft_dir: None,
            version: "1.21.11".into(),
            player_name: "Player".into(),
            status: "Выберите папку игры. Horizon Free больше не нужен.".into(),
            busy: false,
            worker: None,
        }
    }
}

impl LauncherApp {
    fn choose_minecraft_dir(&mut self) {
        if let Some(path) = rfd::FileDialog::new().pick_folder() {
            self.minecraft_dir = Some(resolve_game_dir(&path));
            self.status = "Папка выбрана.".into();
        }
    }

    fn start_task(&mut self, install: bool, ctx: egui::Context) {
        if self.busy {
            return;
        }
        let Some(game_dir) = self.minecraft_dir.clone() else {
            self.status = "Сначала выберите папку Minecraft.".into();
            return;
        };
        let version_id = self.version.trim().to_owned();
        let player_name = self.player_name.trim().to_owned();

        if version_id.is_empty() || player_name.is_empty() {
            self.status = "Укажите версию Minecraft и имя игрока.".into();
            return;
        }
        if !valid_player_name(&player_name) {
            self.status = "Имя игрока должно содержать 3–16 латинских букв, цифр или подчёркиваний.".into();
            return;
        }

        let (tx, rx) = mpsc::channel();
        self.worker = Some(rx);
        self.busy = true;
        self.status = if install {
            format!("Установка Minecraft {version_id}…")
        } else {
            format!("Запуск Minecraft {version_id}…")
        };

        thread::spawn(move || {
            let result = (|| -> std::result::Result<String, Box<dyn std::error::Error + Send + Sync>> {
                let launcher = Launcher::new(game_dir);
                if install {
                    let installed = launcher.install(InstallRequest::vanilla(version_id.clone()))?;
                    return Ok(format!("Minecraft {} установлен. Теперь нажмите «Играть».", installed.version_id));
                }

                let version = launcher.load_version(&version_id)?;
                let launch = launcher.build_launch_command_from_version(
                    &version,
                    LaunchOptions {
                        account: Account::offline(player_name),
                        ..Default::default()
                    },
                )?;

                let mut process = Command::new(&launch.executable);
                process
                    .args(&launch.args)
                    .current_dir(&launch.working_dir);

                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    process.creation_flags(0x08000000);
                }

                process.spawn()?;
                Ok("Команда запуска Minecraft отправлена. Если окно игры не появилось, проверьте Java и файлы версии.".into())
            })();

            let message = match result {
                Ok(message) => message,
                Err(error) => format!("Ошибка: {error}"),
            };
            let _ = tx.send(message);
            ctx.request_repaint();
        });
    }
}

fn valid_player_name(name: &str) -> bool {
    (3..=16).contains(&name.len())
        && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn has_game_files(path: &Path) -> bool {
    path.is_dir() && path.join("versions").is_dir()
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
        if let Some(worker) = &self.worker {
            if let Ok(message) = worker.try_recv() {
                self.status = message;
                self.busy = false;
                self.worker = None;
            } else if self.busy {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
        }

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("LUMINOUS");
                ui.label(egui::RichText::new("RUST LAUNCHER").small().color(egui::Color32::from_rgb(125, 165, 255)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new("NATIVE ENGINE").small().weak());
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(8.0);
            ui.heading("Minecraft без Horizon Free");
            ui.label("Установка и запуск Java Edition выполняются Rust-движком прямо внутри Luminous.");
            ui.add_space(12.0);

            ui.group(|ui| {
                ui.heading("01 · Папка игры");
                if ui.button("Выбрать папку Minecraft / Prism…").clicked() {
                    self.choose_minecraft_dir();
                }
                ui.small(format!(
                    "Путь: {}",
                    self.minecraft_dir.as_ref().map(|p| p.display().to_string()).unwrap_or_else(|| "не выбрана".into())
                ));
                ui.small("Можно выбрать .minecraft или папку экземпляра Prism с подпапкой .minecraft.");
            });

            ui.add_space(10.0);
            ui.group(|ui| {
                ui.heading("02 · Параметры");
                ui.horizontal(|ui| {
                    ui.label("Версия:");
                    ui.text_edit_singleline(&mut self.version);
                });
                ui.horizontal(|ui| {
                    ui.label("Имя офлайн-профиля:");
                    ui.text_edit_singleline(&mut self.player_name);
                });
                ui.small("Офлайн-профиль не подтверждает владение игрой и не подходит для серверов, требующих лицензионную авторизацию.");
            });

            ui.add_space(10.0);
            ui.group(|ui| {
                ui.heading("03 · Minecraft");
                ui.horizontal_wrapped(|ui| {
                    if ui.add_enabled(!self.busy, egui::Button::new("Скачать / установить версию")).clicked() {
                        self.start_task(true, ctx.clone());
                    }
                    if ui.add_enabled(!self.busy, egui::Button::new("▶  Играть")).clicked() {
                        self.start_task(false, ctx.clone());
                    }
                });
            });

            ui.add_space(10.0);
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("СТАТУС").strong());
                if self.busy {
                    ui.spinner();
                }
                ui.label(&self.status);
            });
            ui.add_space(4.0);
            ui.label(egui::RichText::new(
                "Luminous использует mc-launcher-core — библиотеку Rust для загрузки файлов Minecraft и подготовки команды Java. Сам Minecraft остаётся Java-приложением; установленная Java должна быть доступна через PATH."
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
