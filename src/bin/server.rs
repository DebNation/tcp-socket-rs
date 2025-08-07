
use std::io::{Read, Write, stdin};
use std::net::{TcpListener, TcpStream};

fn handle_client(mut stream: TcpStream) {
    let mut buffer = [0; 512];
    while match stream.read(&mut buffer) {
        Ok(bytes_read) => {
            let received_text = String::from_utf8_lossy(&buffer[..bytes_read]);
            if !received_text.is_empty() {
                println!("{}: {}", stream.peer_addr().unwrap(), received_text);
            }

            if bytes_read == 0 {
                // Connection closed by client
                return;
            }

            println!("Enter a message: ");

            let mut input: String = String::new();
            stdin().read_line(&mut input).unwrap();
            // Echo the data back
            if let Err(e) = stream.write(input.trim().as_bytes()) {
                println!("Error writing: {}", e);
                return;
            }
            true
        }
        Err(ref e) if e.kind() != std::io::ErrorKind::WouldBlock => {
            println!("Error reading: {}", e);
            false
        }
        _ => {
            // Temporary error, try again
            false
        }
    } {}
}

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").unwrap();
    println!("Server listening on 127.0.0.1:8080");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                handle_client(stream);
            }
            Err(e) => {
                println!("Error accepting connection: {}", e);
            }
        }
    }
}
