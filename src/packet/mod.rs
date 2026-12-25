mod craft;
pub mod error;
use std::net::Ipv4Addr;

pub struct FullAddress {
    pub mac: [u8; 6],
    pub ip: Ipv4Addr,
    pub port: u16,
}

impl FullAddress {
    pub fn new(mac: [u8; 6], ip: Ipv4Addr, port: u16) -> Self {
        Self { mac, ip, port }
    }
}
