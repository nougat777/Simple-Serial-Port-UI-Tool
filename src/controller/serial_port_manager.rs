use std::sync::mpsc::{Receiver, Sender};

use eframe::egui::mutex::Mutex;
use serialport::{self, DataBits, Parity, SerialPort, StopBits};
enum Status {
    Idle,
    Connecting,
    Connected,
    Disconnecting,
}

enum Operation {
    Connect,
    Disconnect,
    Read,
    Write,
}
struct Serial_Msg{
    op: Operation,
    data: Vec<u8>,
}
pub struct SerialPortManager{
    port: Option<std::sync::Arc<Mutex<Box<dyn SerialPort>>>>,
    stop_flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
    tx: Sender<Vec<u8>>,
    rx: Receiver<Vec<u8>>
}

impl SerialPortManager{
    pub fn new() -> Self{
        let (tx, rx) = std::sync::mpsc::channel::<Vec<u8>>();
        SerialPortManager { 
            port: None,
            stop_flag: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
            tx,rx,

        }
    }
    pub fn write(&self,data: &[u8]){
        if let Some(port) = &self.port {
            let mut p = port.lock();
            p.write_all(data).unwrap();
        }
    }
    pub fn read(&self) -> Option<String>{
        self.rx.try_recv().ok().map(|bytes|{
            String::from_utf8_lossy(&bytes).to_string()
        })
    }
    pub fn connect(&mut self,path:String,baud_rate:u32,data_bits:DataBits,parity:Parity,stop_bits:StopBits) -> bool{
        match serialport::new(path, baud_rate)
        .timeout(std::time::Duration::from_millis(1000))
        .data_bits(data_bits)
        .parity(parity)
        .stop_bits(stop_bits)
        .flow_control(serialport::FlowControl::None)
        .open()
        {
            Ok(port) => {
                let port = std::sync::Arc::new(Mutex::new(port));
                self.port = Some(port.clone());
                self.stop_flag.store(false, std::sync::atomic::Ordering::SeqCst);
                let tx = self.tx.clone();
                let stop_flag = self.stop_flag.clone();
                std::thread::spawn(move || {
                    let mut buf = [0u8; 1024];
                    loop {
                        if stop_flag.load(std::sync::atomic::Ordering::SeqCst){
                            break ;
                        }
                        let mut p = port.lock();
                        match p.read(&mut buf) {
                            Ok(n) if n > 0 => {
                                tx.send(buf[..n].to_vec()).ok();
                            }
                            _ => {}
                        }
                    }
                });
                true
            }
            Err(e)=> {
                eprintln!("FAIL{}",e);
                self.port = None;
                false
            }
        }

    }
    pub fn disconnect(&mut self){
        if self.port.is_some(){
            self.stop_flag.store(true, std::sync::atomic::Ordering::SeqCst);
            self.port = None;
        }
        else{
        }
        
    }
}