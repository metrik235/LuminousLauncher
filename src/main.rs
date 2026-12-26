use eframe::egui;
use std::path::PathBuf;

#[derive(Default)]
struct LauncherApp {
    minecraft_dir: Option<PathBuf>,
    status: String,
}

impl LauncherApp {
    fn choose_minecraft_dir(&mut self) {
        if let Some(path) = rfd::FileDialog::new().pick_folder() {
            self.minecraft_dir = Some(path);
            self.status = "Папка выбрана. Проверьте, что это ваша локальная папка Minecraft.".into();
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

        let assets = path.join("assets");
        let versions = path.join("versions");
        let has_assets = assets.is_dir();
        let has_versions = versions.is_dir();

        self.status = match (has_assets, has_versions) {
            (true, true) => "Папка выглядит как локальная установка Minecraft: найдены assets и versions.".into(),
            (true, false) => "Найдена папка assets, но отсутствует versions.".into(),
            (false, true) => "Найдена папка versions, но отсутствует assets.".into(),
            (false, false) => "Не найдены стандартные папки assets и versions. Проверьте выбранный путь.".into(),
        };
    }
}

impl eframe::App for LauncherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Luminous Launcher");
            ui.label("Подготовка локальной среды Minecraft Java");
            ui.add_space(12.0);

            ui.horizontal(|ui| {
                if ui.button("Выбрать папку Minecraft").clicked() {
                    self.choose_minecraft_dir();
                }
                if ui.button("Проверить папку").clicked() {
                    self.validate_folder();
                }
            });

            ui.add_space(8.0);
            ui.label("Выбранная папка:");
            ui.monospace(
                self.minecraft_dir
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "Не выбрана".into()),
            );

            ui.add_space(16.0);
            ui.separator();
            ui.label("Статус:");
            ui.label(&self.status);

            ui.add_space(16.0);
            ui.label("Версия-цель: Minecraft Java 1.21.11");
            ui.label("Это начальная сборка интерфейса. Запуск игры, Horizon API и Ely.by auth пока не реализованы.");
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([720.0, 420.0])
            .with_min_inner_size([560.0, 340.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Luminous Launcher",
        options,
        Box::new(|_cc| Ok(Box::<LauncherApp>::default())),
    )
}
