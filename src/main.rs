#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

use image::GenericImageView;
mod app;
mod utils;

fn main() -> eframe::Result<()> {
    let option = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900f32, 600f32])
            .with_drag_and_drop(true)
            .with_icon(load_icon_from_file().unwrap_or_default()),
        ..Default::default()
    };
    let mut app = app::App::default();
    if let Some(path) = std::env::args().nth(1) {
        app = app::App::new(path);
    }
    eframe::run_native(
        "A1111 Info Reader",
        option,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            setup_custom_fonts(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
}

fn setup_custom_fonts(ctx: &egui::Context) {
    // 创建一个默认的字体定义对象
    let mut fonts = egui::FontDefinitions::default();

    //安装的字体支持.ttf和.otf文件
    //文件放在main.rs的同级目录下（可以自定义到其它目录）
    fonts.font_data.insert(
        "source_han_sans_sc".to_owned(),
        egui::FontData::from_static(include_bytes!("../assets/SourceHanSansSC-Regular.otf")).into(),
    );

    // 将字体添加到 Proportional 字体族的第一个位置
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "source_han_sans_sc".to_owned());

    // 将字体添加到 Monospace 字体族的末尾
    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .push("source_han_sans_sc".to_owned());

    // 将加载的字体设置到 egui 的上下文中
    ctx.set_fonts(fonts);
}

fn load_icon_from_file() -> Option<egui::IconData> {
    // 1. 使用 include_bytes! 将 PNG 文件嵌入
    let icon_bytes = include_bytes!("../assets/icon.png");

    // 2. 加载图像
    let image = image::load_from_memory_with_format(icon_bytes, image::ImageFormat::Png).ok()?;

    // 3. 转换为 RGBA8 格式
    let rgba = image.to_rgba8();

    // 4. 提取尺寸和数据
    let (width, height) = image.dimensions();
    Some(egui::IconData {
        rgba: rgba.into_vec(),
        width,
        height,
    })
}
