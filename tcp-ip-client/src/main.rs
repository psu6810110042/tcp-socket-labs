// FOR TESTING USE THIS IP TO CONNECT TO WINDOWS HOST
// 192.168.65.1 for vmware nat

use std::io::{self, Write};
use std::net::TcpStream;

fn main() {
    print!("Enter the server IP address and port to connect to (e.g., 192.168.65.1:8080): ");
    io::stdout().flush().unwrap();
    let mut server_address = String::new();
    io::stdin()
        .read_line(&mut server_address)
        .expect("Failed to read input");
    let server_address = server_address.trim();

    println!("Connecting to Server {} ...", server_address);

    let mut stream = match TcpStream::connect(server_address) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to connect to the server: {}", e);
            return;
        }
    };

    println!("Connected successfully!\n");

    loop {
        print!("Enter message: ");
        io::stdout().flush().expect("Failed to flush stdout");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read from keyboard");

        let trimmed_input = input.trim();

        if trimmed_input.is_empty() {
            println!("Empty message detected. Disconnecting...");
            break;
        }

        let msg_to_send = format!("{}\n", trimmed_input);
        if let Err(e) = stream.write_all(msg_to_send.as_bytes()) {
            eprintln!("Failed to send data: {}", e);
            break;
        }
    }
}
