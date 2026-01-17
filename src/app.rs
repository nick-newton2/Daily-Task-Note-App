use eframe::egui;
use crate::storage::{self, Task};

pub struct DailyHeroApp {
    tasks: Vec<Task>,
    new_task_input: String,
}

impl DailyHeroApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        // Load tasks on startup
        let tasks = storage::load_tasks();
        Self {
            tasks,
            new_task_input: String::new(),
        }
    }
}

impl eframe::App for DailyHeroApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Daily Hero");

            ui.horizontal(|ui| {
                ui.label("New Task:");
                let response = ui.text_edit_singleline(&mut self.new_task_input);
                
                // Add on Enter
                if response.lost_focus() && ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                    if !self.new_task_input.trim().is_empty() {
                        self.tasks.push(Task {
                            description: self.new_task_input.clone(),
                            completed: false,
                        });
                        self.new_task_input.clear();
                        storage::save_tasks(&self.tasks);
                        
                        // Refocus to allow rapid entry
                        response.request_focus();
                    }
                }
            });

            ui.separator();

            let mut tasks_updated = false;
            let mut delete_index = None;

            egui::ScrollArea::vertical().show(ui, |ui| {
                 for (index, task) in self.tasks.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        // Checkbox
                        if ui.checkbox(&mut task.completed, "").changed() {
                            tasks_updated = true;
                        }
                        
                        // Editable Description
                        // we use a singleline text edit that modifies the description directly
                        let text_response = ui.text_edit_singleline(&mut task.description);
                        if text_response.changed() {
                            tasks_updated = true;
                        }

                        // Delete button (small 'x')
                        if ui.button("❌").clicked() {
                            delete_index = Some(index);
                        }
                    });
                }
            });

            // Handle deletion outside the borrow loop
            if let Some(index) = delete_index {
                self.tasks.remove(index);
                tasks_updated = true;
            }

            if tasks_updated {
                storage::save_tasks(&self.tasks);
            }
        });
    }
}
