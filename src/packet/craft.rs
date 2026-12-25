use crate::packet::{FullAddress, error::PacketError};
use etherparse::{PacketBuilder, TcpHeader};

pub fn craft_tcp_syn_packet(src: FullAddress, dst: FullAddress) -> Result<Vec<u8>, PacketError> {
    // Create Ethernet header
    let ethernet = PacketBuilder::ethernet2(
        src.mac,  // source MAC
        dst.mac   // destination MAC
    );
    
    // Create IPv4 header
    let ipv4 = ethernet.ipv4(
        src.ip.octets(),  // source IP
        dst.ip.octets(),  // destination IP
        64                // TTL (Time To Live)
    );
    
    // Create TCP header with SYN flag
    let tcp = ipv4.tcp(
        src.port,         // source port
        dst.port,         // destination port
        1000,             // sequence number
        1000              // acknowledgment number
    );
    
    // Build the packet - this will create a TCP SYN packet
    let mut result = Vec::new();
    tcp.write(&mut result).map_err(|_| PacketError::CreateError)?;
    
    Ok(result)
}

#[cfg(test)]
mod tests {

    use super::*;
    use etherparse::{Ipv4Header, PacketBuilder};
    use std::net::Ipv4Addr;

    #[test]
    fn test_craft_basic_syn_packet() {
        let src = FullAddress::new(
            [0x00, 0x11, 0x22, 0x33, 0x44, 0x55],
            Ipv4Addr::new(192, 168, 1, 10),
            12345,
        );
        let dst = FullAddress::new(
            [0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb],
            Ipv4Addr::new(1, 1, 1, 1),
            80,
        );

        let packet = craft_tcp_syn_packet(src, dst).unwrap();
        assert!(!packet.is_empty());
    }
}