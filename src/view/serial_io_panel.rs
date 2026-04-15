use eframe::egui;
pub struct SerialIOPanel {
    rx_text: String,
    tx_text: String,
    is_send_button_click: bool,
}

impl SerialIOPanel {
    pub fn new() -> Self{
        Self {  
            rx_text: String::new(),
            tx_text: String::new(),
            is_send_button_click: false,
        }
    }
    pub fn get_send_button_state(&mut self) -> bool{
        self.is_send_button_click.clone()
    }
    pub fn get_tx_text(&mut self) -> String{
        self.tx_text.clone()
    }
    pub fn add_log(&mut self, msg:&str){
        self.rx_text+=msg;
    }
    fn rx_panel(&mut self, ui: &mut egui::Ui){
        egui::Frame::new()
        .inner_margin(egui::Margin{ left: 4, right: 4, top: 2, bottom: 2 })
        .stroke(egui::Stroke::new(1.0, egui::Color32::GRAY))
        .fill(egui::Color32::from_gray(240))
        .corner_radius(egui::CornerRadius::same(4))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("rx_scrollarea")
                .auto_shrink([false; 2])
                .show(ui, |ui| {
                    ui.label(&self.rx_text);
            });
        });
    }
    fn tx_panel(&mut self, ui: &mut egui::Ui){
        egui::Frame::new()
        .inner_margin(egui::Margin{ left: 0, right: 0, top: 2, bottom: 2 })
        .stroke(egui::Stroke::new(1.0, egui::Color32::GRAY))
        .fill(egui::Color32::from_gray(240))
        .corner_radius(egui::CornerRadius::same(4))
        .show(ui, |ui|{
            egui::ScrollArea::vertical()
            .id_salt("tx_scrollarea")
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                ui.add_sized(ui.available_size(),
                egui::TextEdit::multiline(&mut self.tx_text)
                .frame(false));
            });
        });
        ui.with_layout(egui::Layout::centered_and_justified(egui::Direction::LeftToRight), |ui| {
            self.is_send_button_click = ui.add(
                egui::Button::new("Send")
                    .min_size(ui.available_size())
            ).clicked();
        });
    }
    pub fn ui(&mut self, ui: &mut egui::Ui){
        ui.vertical(|ui|{
            let total = ui.available_size();
            ui.allocate_ui(total * egui::vec2(1.0, 0.8), |ui|{
                self.rx_panel(ui);
            });
            ui.allocate_ui(total * egui::vec2(1.0, 0.16), |ui|{
                self.tx_panel(ui);
            });
        });
    }
}