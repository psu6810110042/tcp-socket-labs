// FOR TESTING USE THIS IP 192.168.65.1:8080

use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpListener;

fn main() {
    print!("server IP to bind ex. 192.168.65.1:8080 : ");
    io::stdout().flush().unwrap();
    let mut bind_address = String::new();
    io::stdin()
        .read_line(&mut bind_address)
        .expect("Failed to read input");
    let bind_address = bind_address.trim();

    let listener =
        TcpListener::bind(bind_address).expect("Failed to bind to the specified address");

    println!("Server is running and listening on {}", bind_address);
    println!("(Waiting to accept 1 client at a time)\n");

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let peer_addr = stream.peer_addr().expect("Failed to get client IP address");
                println!(">> Connection from client IP address: {}", peer_addr);

                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut line = String::new();

                loop {
                    line.clear();
                    match reader.read_line(&mut line) {
                        Ok(0) => {
                            println!(">> Client {} disconnected", peer_addr);
                            println!(">> Ready to accept the next connection\n");
                            break;
                        }
                        Ok(_) => {
                            let msg = line.trim_end();
                            println!("Received message: {}", msg);
                            let reply = "Message received\n";
                            if let Err(e) = stream.write_all(reply.as_bytes()) {
                                eprintln!("Failed to send reply to client: {}", e);
                                break;
                            }
                        }
                        Err(e) => {
                            eprintln!("Error reading data: {}", e);
                            break;
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("Connection failed: {}", e);
            }
        }
    }
}
