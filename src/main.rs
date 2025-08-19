use rdev::{listen, Event, EventType};
use tungstenite::{accept, protocol::Message};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    println!("Starting key listener and WebSocket server...");

    // Shared list of connected WebSocket clients
    let clients = Arc::new(Mutex::new(Vec::new()));

    // Start WebSocket server in a separate thread
    let ws_clients = clients.clone();
    thread::spawn(move || {
        let server = TcpListener::bind("127.0.0.1:9001").expect("Failed to bind to address");
        println!("WebSocket server running on ws://127.0.0.1:9001");

        for stream in server.incoming() {
            if let Ok(stream) = stream {
                // Accept WebSocket connection
                let websocket = accept(stream).expect("Failed to accept WebSocket connection");
                ws_clients.lock().unwrap().push(websocket);
            }
        }
    });

    // Start key listener in a separate thread
    let key_clients = clients.clone();
    thread::spawn(move || {
        let callback = move |event: Event| {
            let msg = match event.event_type {
                EventType::KeyPress(key) => format!("Key pressed: {:?}", key),
                EventType::KeyRelease(key) => format!("Key released: {:?}", key),
                _ => return,
            };

            // Send message to all connected clients
            let mut guard = key_clients.lock().unwrap();
            guard.retain_mut(|client| client.send(Message::Text(msg.clone())).is_ok());
        };

        if let Err(err) = listen(callback) {
            eprintln!("Key listener error: {:?}", err);
        }
    });

    // Keep main thread alive
    loop {
        thread::park();
    }
}
