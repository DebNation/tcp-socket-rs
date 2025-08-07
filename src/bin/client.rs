use std::io::{Read, Write, stdin};
use std::net::TcpStream;

fn main() {
    loop {
        match TcpStream::connect("127.0.0.1:8080") {
            Ok(mut stream) => {
                println!(
                    "My IP {}, Connected to {}!",
                    stream.local_addr().unwrap(),
                    stream.peer_addr().unwrap()
                );

                println!("Enter a message: ");
                let mut input: String = String::new();
                stdin().read_line(&mut input).unwrap();
                stream.write(input.trim().as_bytes()).unwrap();

                let mut buffer = [0; 512];

                println!("Waiting for server response");
                loop {
                    if let Err(_) = TcpStream::connect("127.0.0.1:8080") {
                        break;
                    }
                    match stream.read(&mut buffer) {
                        Ok(bytes_read) => {
                            let received_text = String::from_utf8_lossy(&buffer[..bytes_read]);

                            if !received_text.is_empty() {
                                println!("Server said: {}", received_text);
                                break;
                            }
                        }
                        Err(e) => {
                            eprintln!("Error reading response: {}", e);
                            break;
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("Failed to connect to server: {}", e);
                break;
            }
        }
    }
}

