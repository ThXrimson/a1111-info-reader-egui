use egui::{CentralPanel, Color32, Context, Direction, Layout, SidePanel, text::LayoutJob};

use crate::utils;

#[derive(Default, Debug)]
pub(crate) struct App {
    pub(crate) path: String,
    info: String,
    parsed_info: Vec<utils::parse_info::InfoEntry>,
    opened_key: String,
}

impl App {
    pub(crate) fn new(path: String) -> Self {
        if utils::is_valid_local_image_file(path.as_str()).is_err() {
            return Self::default();
        }
        let info = utils::read_info::read_info(path.as_str()).unwrap_or_default();
        let parsed_info = utils::parse_info::parse(info.as_str()).unwrap_or_default();
        Self {
            path,
            info,
            parsed_info,
            opened_key: String::new(),
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        CentralPanel::default().show(ctx, |ui| {
            let width = ctx.input(|i| i.viewport_rect().width());
            SidePanel::left("left_panel")
                .default_width(width * 0.5)
                .width_range(0.25 * width..=width * 0.75)
                .show_inside(ui, |ui| {
                    ui.take_available_space();
                    if self.path.is_empty() {
                        ui.with_layout(Layout::centered_and_justified(Direction::TopDown), |ui| {
                            ui.label("Drag and drop an image file here");
                        });
                    } else {
                        ui.with_layout(Layout::centered_and_justified(Direction::TopDown), |ui| {
                            ui.image(format!("file:///{}", self.path));
                        });
                    }
                });
            CentralPanel::default().show_inside(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (i, entry) in self.parsed_info.iter().enumerate() {
                        let heading = ui
                            .add_sized([ui.available_width(), 0.0], |ui: &mut egui::Ui| {
                                ui.button(entry.key.clone())
                            });
                        if heading.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if heading.clicked() {
                            if self.opened_key == entry.key {
                                self.opened_key.clear();
                            } else {
                                self.opened_key = entry.key.clone();
                            }
                        }

                        if entry.key == self.opened_key {
                            let mut job = LayoutJob::single_section(
                                entry.value.to_owned(),
                                egui::TextFormat {
                                    font_id: egui::FontId::proportional(14.0),
                                    color: Color32::DARK_GRAY,
                                    ..Default::default()
                                },
                            );
                            job.wrap = egui::text::TextWrapping {
                                break_anywhere: true,
                                ..Default::default()
                            };
                            ui.label(job);
                        }
                        if i < self.parsed_info.len() - 1 {
                            ui.separator();
                        }
                    }
                });
            });
        });
        preview_files_being_dropped(ctx);
        ctx.input(|i| {
            if let Some(file) = i.raw.dropped_files.first()
                && let Some(path) = file.path.as_ref()
                && utils::is_valid_local_image_file(path.display().to_string().as_str()).is_ok()
            {
                self.path = path.display().to_string();
                self.info = utils::read_info::read_info(path).unwrap_or_default();
                self.parsed_info = utils::parse_info::parse(&self.info).unwrap_or_default();
            }
        });
    }
}

fn preview_files_being_dropped(ctx: &egui::Context) {
    use egui::{Align2, Color32, Id, LayerId, Order, TextStyle};
    use std::fmt::Write as _;

    if !ctx.input(|i| i.raw.hovered_files.is_empty()) {
        let text = ctx.input(|i| {
            let mut text = "Dropping files:\n".to_owned();
            for file in &i.raw.hovered_files {
                if let Some(path) = &file.path {
                    write!(text, "\n{}", path.display()).ok();
                } else if !file.mime.is_empty() {
                    write!(text, "\n{}", file.mime).ok();
                } else {
                    text += "\n???";
                }
            }
            text
        });

        let painter =
            ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("file_drop_target")));

        let content_rect = ctx.content_rect();
        painter.rect_filled(content_rect, 0.0, Color32::from_black_alpha(192));
        painter.text(
            content_rect.center(),
            Align2::CENTER_CENTER,
            text,
            TextStyle::Heading.resolve(&ctx.style()),
            Color32::WHITE,
        );
    }
}
