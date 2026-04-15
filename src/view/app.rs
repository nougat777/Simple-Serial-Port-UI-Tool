use std::io::Write;

use eframe::{egui::{self, Visuals}};
use crate::view::{serial_config_panel::SerialConfigPanel, serial_io_panel::SerialIOPanel};
use crate::controller::serial_port_manager::SerialPortManager;

#[derive(PartialEq, Eq)]
pub enum ConnectionState {
    Disconnecting,
    Disconnected,
    Connecting,
    Connected,
}

struct MyEguiApp {
    serialiopanel: SerialIOPanel,
    serialconfigpanel: SerialConfigPanel,
    serialportm: SerialPortManager,
}
impl MyEguiApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(Visuals::light());
        // Customize egui here with cc.egui_ctx.set_fonts and cc.egui_ctx.set_visuals.
        // Restore app state using cc.storage (requires the "persistence" feature).
        // Use the cc.gl (a glow::Context) to create graphics shaders and buffers that you can use
        // for e.g. egui::PaintCallback.
        // Self::default()
        Self {
            serialiopanel:SerialIOPanel::new(),
            serialconfigpanel:SerialConfigPanel::new(),
            serialportm:SerialPortManager::new(),
        }
    }
}
impl eframe::App for MyEguiApp {
   fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(std::time::Duration::from_millis(200));
        egui::CentralPanel::default().show(ctx, |ui|{
            ui.vertical(|ui|{
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui|{
                    ui.set_min_height(ui.available_height() * 0.03);
                    self.serialconfigpanel.ui(ui);
                });
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui|{
                    ui.set_min_height(ui.available_height() * 0.97);
                    self.serialiopanel.ui(ui);
                });
            });
            if self.serialconfigpanel.connection_state == ConnectionState::Connected{
                if let Some(data) = self.serialportm.read(){
                    self.serialiopanel.add_log(&data);
                    ctx.request_repaint();
                    
                }
                if self.serialiopanel.get_send_button_state(){
                    let tx_text = self.serialiopanel.get_tx_text();
                    self.serialportm.write(&tx_text.as_bytes());
                }
            }
            else if self.serialconfigpanel.connection_state == ConnectionState::Connecting{
                let p = &self.serialconfigpanel.portparameter;
                
                let is_connect = self.serialportm.connect(
                    p.path.clone(),
                    p.baud_rate,
                    p.data_bits,
                    p.parity,
                    p.stop_bits);
                if is_connect{
                    self.serialconfigpanel.connection_state = ConnectionState::Connected;
                }
                else {
                    self.serialconfigpanel.connection_state = ConnectionState::Disconnected;    
                }
            }
            else if self.serialconfigpanel.connection_state == ConnectionState::Disconnecting{
                self.serialportm.disconnect();
                self.serialconfigpanel.connection_state = ConnectionState::Disconnected;
            }
        });
    }
}
pub fn run(){
    if let Err(err) = eframe::run_native(
        "SSPORT", 
        eframe::NativeOptions::default(), 
        Box::new(|cc| Ok(Box::new(MyEguiApp::new(cc))))
    )
    {
        eprintln!("Application error: {:?}",err);
    }
}