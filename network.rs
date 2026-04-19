use godot::prelude::*;
use enet::*;
use std::sync::mpsc::{Sender, channel};
use std::thread;
use std::time::Duration;

pub struct NetworkManager {
    sender: Sender<NetworkCommand>,
}

enum NetworkCommand {
    Connect(String, u16),
    SendPacket(Vec<u8>),
}

impl NetworkManager {
    pub fn new() -> Self {
    godot_print!("[MAIN] Инициализация ENet...");
    // ВЫЗЫВАЕМ В ГЛАВНОМ ПОТОКЕ ДЛЯ ТЕСТА
    let _temp_enet = Enet::new().expect("ENET CRITICAL FAILURE"); 
    godot_print!("[MAIN] ENet ОК, запускаем поток...");

    let (tx, rx) = channel::<NetworkCommand>();
        
        thread::spawn(move || {
            // ЭТИ ПРИНТЫ ВЫЛЕТЯТ В ЧЕРНОЕ СИСТЕМНОЕ ОКНО (Thread)
            println!("========================================");
            println!("[STDOUT 1] Сетевой поток официально запущен!");
            println!("========================================");

            let enet = match Enet::new() {
                Ok(e) => { println!("[STDOUT 2] ENet Init Success"); e },
                Err(e) => { println!("[STDOUT ERR] ENet Init Failed: {:?}", e); return; }
            };

            let mut host = match enet.create_host::<()>(
                None, 1, ChannelLimit::Maximum, 
                BandwidthLimit::Unlimited, BandwidthLimit::Unlimited
            ) {
                Ok(h) => { println!("[STDOUT 3] Host created on client side"); h },
                Err(e) => { println!("[STDOUT ERR] Host creation failed: {:?}", e); return; }
            };

            loop {
                while let Ok(cmd) = rx.try_recv() {
                    match cmd {
                        NetworkCommand::Connect(ip, port) => {
                            println!("[STDOUT] Попытка коннекта к {}:{}", ip, port);
                            let addr = Address::new(ip.parse().unwrap(), port);
                            host.connect(&addr, 2, 0).ok();
                            host.flush(); // Выталкиваем пакет немедленно
                        },
                        NetworkCommand::SendPacket(data) => {
                            let needs_flush = if let Some(mut peer) = host.peers().next() {
                                let packet = Packet::new(&data, PacketMode::ReliableSequenced).unwrap();
                                peer.send_packet(packet, 0).ok();
                                true
                            } else {
                                false
                            };
                            if needs_flush {
                                host.flush();
                            }
                        }
                    }
                }

                if let Ok(Some(event)) = host.service(1) {
                    match event {
                        Event::Connect(_) => println!("[STDOUT !!!] СЕРВЕР ОТВЕТИЛ! МЫ В СЕТИ!"),
                        Event::Receive { ref packet, .. } => println!("[STDOUT] Пришел пакет: {} байт", packet.data().len()),
                        _ => {}
                    }
                }
                thread::sleep(Duration::from_millis(1));
            }
        });

        Self { sender: tx }
    }

    pub fn connect(&self, ip: &str, port: u16) {
        let _ = self.sender.send(NetworkCommand::Connect(ip.to_string(), port));
    }

    pub fn send_packet(&self, data: Vec<u8>) {
        let _ = self.sender.send(NetworkCommand::SendPacket(data));
    }
}