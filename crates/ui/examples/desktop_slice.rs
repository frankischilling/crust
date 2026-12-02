//! Local toolkit comparison. Both windows use the same growing transcript.
use eframe::egui;
use std::time::{Duration, Instant};

struct Slice {
    start: Instant,
    draft: String,
    child_draft: String,
    child: bool,
    emote: egui::TextureHandle,
}

fn pane(ctx: &egui::Context, draft: &mut String, count: usize, emote: &egui::TextureHandle) {
    egui::TopBottomPanel::bottom("compose").show(ctx, |ui| {
        let label = ui.label("#studio");
        if draft.ends_with(":Stu")
            && ui.memory(|m| m.has_focus(ui.id().with("input")))
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Tab))
        {
            draft.truncate(draft.len() - 4);
            draft.push_str("StudioWave ");
        }
        ui.add(
            egui::TextEdit::multiline(draft)
                .id(ui.id().with("input"))
                .desired_rows(2)
                .lock_focus(true),
        )
        .labelled_by(label.id);
        if draft.ends_with(":Stu") {
            ui.label("StudioWave");
        }
    });
    egui::CentralPanel::default().show(ctx, |ui| {
        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .show_rows(ui, 20.0, count, |ui, range| {
                for i in range {
                    ui.horizontal(|ui| {
                        ui.strong(format!("Reader {}", i % 8));
                        ui.label("A message with an inline emote");
                        ui.image((emote.id(), egui::vec2(16.0, 16.0)));
                        ui.label(format!("at row {i}"));
                    });
                }
            });
    });
    ctx.request_repaint_after(Duration::from_millis(100));
}

impl eframe::App for Slice {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::TopBottomPanel::top("windows").show(ctx, |ui| {
            if ui.button("Open detached chat").clicked() {
                self.child = true;
            }
        });
        let count = 2000 + self.start.elapsed().as_millis() as usize / 100;
        pane(ctx, &mut self.draft, count, &self.emote);
        if self.child {
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("detached"),
                egui::ViewportBuilder::default()
                    .with_title("Detached slice")
                    .with_inner_size([450.0, 450.0]),
                |ctx, _| {
                    pane(ctx, &mut self.child_draft, count, &self.emote);
                    if ctx.input(|i| i.viewport().close_requested()) {
                        self.child = false;
                    }
                },
            );
        }
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "Crust desktop slice",
        eframe::NativeOptions::default(),
        Box::new(|cc| {
            let emote = cc.egui_ctx.load_texture(
                "StudioWave",
                egui::ColorImage::new([16, 16], egui::Color32::GOLD),
                Default::default(),
            );
            Ok(Box::new(Slice {
                start: Instant::now(),
                draft: String::new(),
                child_draft: String::new(),
                child: false,
                emote,
            }))
        }),
    )
}
