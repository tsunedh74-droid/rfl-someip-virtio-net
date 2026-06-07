//! Minimal SOME/IP UDP receiver for benchmark comparison
use std::net::UdpSocket;

fn main() {
    let sock = UdpSocket::bind("0.0.0.0:30490").expect("bind failed");
    let mut buf = [0u8; 1500];
    let mut count = 0u64;
    println!("SOME/IP dummy receiver listening on :30490");
    loop {
        let (n, _src) = sock.recv_from(&mut buf).unwrap();
        count += 1;
        if count % 10000 == 0 {
            println!("Received {} packets (last {} bytes)", count, n);
        }
    }
}
