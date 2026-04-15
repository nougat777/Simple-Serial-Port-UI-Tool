use std::{u32};

use eframe::egui::{self, TextEdit};
use serialport;
use super::app::ConnectionState;
pub struct SerialParameter{
    pub path: String,
    pub baud_rate: u32,
    pub data_bits: serialport::DataBits,
    pub parity: serialport::Parity,
    pub stop_bits:serialport::StopBits,
}
pub struct SerialConfigPanel {
    pub connection_state: ConnectionState,
    pub portparameter: SerialParameter,
    available_ports: Vec<String>,
}

impl SerialConfigPanel {
    pub fn new() -> Self {
        Self {
            connection_state:ConnectionState::Disconnected,
            portparameter:SerialParameter { path: ( "Select Port".to_string()),
            baud_rate: (9600), 
            data_bits: (serialport::DataBits::Eight), 
            parity: (serialport::Parity::None), 
            stop_bits: (serialport::StopBits::One) },
            // path: "COM1".to_string(),
            // baud_rate: 115200,
            // data_bits: serialport::DataBits::Eight,
            // parity: serialport::Parity::None,
            // stop_bits:serialport::StopBits::One,
            available_ports: Vec::new(),
        }
        
    }
    fn data_bits_enum_to_str(db: &serialport::DataBits) -> &'static str{
        match db{
            serialport::DataBits::Five => "5",
            serialport::DataBits::Six => "6",
            serialport::DataBits::Seven => "7",
            serialport::DataBits::Eight => "8",
        }
    }
    fn stop_bits_enum_to_str(sb: &serialport::StopBits) -> &'static str {
        match sb {
            serialport::StopBits::One => "1",
            serialport::StopBits::Two => "2",
        }
    }
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_top(|ui|{
            ui.label("Port");
            if egui::ComboBox::from_id_salt("Port_ComboBox")
            .selected_text(&self.portparameter.path)
            .show_ui(ui, |ui|{
                for port in &self.available_ports {
                    ui.selectable_value(&mut self.portparameter.path, port.clone(), port);
                }
            }).response.clicked(){
                match serialport::available_ports() {
                Ok(ports) => {
                    self.available_ports = ports.into_iter().map(|p| p.port_name).collect();
                    self.available_ports.sort_by_key(|name| {
                        let dig: String = name.chars().filter(|c| c.is_ascii_digit()).collect();
                        dig.parse::<u32>().unwrap_or(u32::MAX)
                    });
                }
                Err(e) => eprintln!("er {:?}",e),
            }
            };
            ui.label("baudrate");
            let mut buad_rate_str = self.portparameter.baud_rate.to_string();
            ui.add_sized([50.0, 20.0],
                    TextEdit::singleline(&mut buad_rate_str));
            if let Ok(val) = buad_rate_str.parse::<u32>() {
                self.portparameter.baud_rate = val;
            }

            ui.label("databits");
            egui::ComboBox::from_id_salt("databits_ComboBox")
                .selected_text(Self::data_bits_enum_to_str(&self.portparameter.data_bits))
                .width(30.0)
                .show_ui(ui, |ui|{
                        ui.selectable_value(&mut self.portparameter.data_bits, serialport::DataBits::Five, "5");
                        ui.selectable_value(&mut self.portparameter.data_bits, serialport::DataBits::Six, "6");
                        ui.selectable_value(&mut self.portparameter.data_bits, serialport::DataBits::Seven, "7");
                        ui.selectable_value(&mut self.portparameter.data_bits, serialport::DataBits::Eight, "8");
                });

            ui.label("parity");
            egui::ComboBox::from_id_salt("parity_ComboBox")
            .selected_text(&self.portparameter.parity.to_string())
            .width(60.0)
            .show_ui(ui, |ui|{
                ui.selectable_value(&mut self.portparameter.parity, serialport::Parity::None,"None");
                ui.selectable_value(&mut self.portparameter.parity, serialport::Parity::Odd,"Odd");
                ui.selectable_value(&mut self.portparameter.parity, serialport::Parity::Even,"Even");
            });

            ui.label("stopbits");
            egui::ComboBox::from_id_salt("stopbits_ComboBox")
            .selected_text(Self::stop_bits_enum_to_str(&self.portparameter.stop_bits))
            .width(30.0)
            .show_ui(ui, |ui|{
                ui.selectable_value(&mut self.portparameter.stop_bits, serialport::StopBits::One, "1");
                ui.selectable_value(&mut self.portparameter.stop_bits, serialport::StopBits::Two, "2");
            });
            match self.connection_state{
                ConnectionState::Disconnecting => {

                }
                ConnectionState::Disconnected => {
                   if ui.button("Connect").clicked(){
                    self.connection_state = ConnectionState::Connecting;
                   } 
                }
                ConnectionState::Connecting => {
                    ui.add_enabled(false, egui::Button::new("Connect"));
                }
                ConnectionState::Connected => {
                    if ui.button("Disconnect").clicked(){
                        self.connection_state = ConnectionState::Disconnecting;
                    }
                }
            }
        });
    }
}
