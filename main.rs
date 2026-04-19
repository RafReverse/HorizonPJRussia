use enet::*;
use std::net::UdpSocket;
fn main() {
    let enet = Enet::new().expect("Could not initialize ENet");
    
    // Используем массив байтов напрямую - это самый надежный способ в Rust
    let address = Address::new([127, 0, 0, 1].into(), 7778);

    let mut host = enet.create_host::<()>(
        Some(&address),
        3000, 
        ChannelLimit::Maximum,
        BandwidthLimit::Unlimited,
        BandwidthLimit::Unlimited,
    ).expect("Could not create host");

    println!("========================================");
    println!("   HORIZON BRIDGE: SYSTEMS ONLINE");
    println!("   Listening Godot on port: 7778");
    println!("========================================");

    loop {
        match host.service(10).expect("Service failed") {
            Some(Event::Receive {ref packet, .. }) => {
                let msg = String::from_utf8_lossy(packet.data());
                println!("[Godot -> Bridge] Received: {}", msg);
            },
            Some(Event::Connect(_)) => {
                println!("[Network] New connection from Godot client!");
            },
            Some(Event::Disconnect(..)) => {
                println!("[Network] Client disconnected.");
            },
            _ => {}
        }
    }
}
fn send_rcon_raw(command: &str) {
    let socket = UdpSocket::bind("0.0.0.0:0").expect("Failed to bind UDP");
    let server_addr = "127.0.0.1:7777";
    let password = "123123"; // ЗАМЕНИ НА СВОЙ!

    let mut packet = Vec::new();
    packet.extend_from_slice(b"SAMP"); // Заголовок
    
    // IP и Порт (127.0.0.1:7777) в байтах
    packet.extend_from_slice(&[127, 0, 0, 1]);
    packet.extend_from_slice(&7777u16.to_le_bytes());
    
    packet.push(b'x'); // Тип пакета (RCON)
    
    // Пароль
    packet.extend_from_slice(&(password.len() as u16).to_le_bytes());
    packet.extend_from_slice(password.as_bytes());
    
    // Команда
    packet.extend_from_slice(&(command.len() as u16).to_le_bytes());
    packet.extend_from_slice(command.as_bytes());

    socket.send_to(&packet, server_addr).ok();
    println!("[Bridge -> Server] RCON Packet Sent: {}", command);
}