pub const TARGET_PROTOCOL_VERSION: u32 = 0; // Set to verified Bedrock 1.16 protocol value.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProtocolVersion {
    pub major: u16,
    pub minor: u16,
    pub patch: u16,
}

impl ProtocolVersion {
    pub const BEDROCK_1_16: Self = Self {
        major: 1,
        minor: 16,
        patch: 0,
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketHeader {
    pub packet_id: u32,
}

#[derive(Debug, Clone)]
pub struct Packet {
    pub header: PacketHeader,
    pub payload: Vec<u8>,
}

impl Packet {
    pub fn new(packet_id: u32, payload: Vec<u8>) -> Self {
        Self {
            header: PacketHeader { packet_id },
            payload,
        }
    }

    pub fn payload_size(&self) -> usize {
        self.payload.len()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ProtocolError {
    EmptyPacket,
    PacketTooLarge,
}

pub fn decode_packet(data: &[u8]) -> Result<Packet, ProtocolError> {
    if data.is_empty() {
        return Err(ProtocolError::EmptyPacket);
    }

    if data.len() > 2 * 1024 * 1024 {
        return Err(ProtocolError::PacketTooLarge);
    }

    // Placeholder framing: real Bedrock uses its own
    // packet ID and varint serialization rules.
    let packet_id = data[0] as u32;

    Ok(Packet::new(packet_id, data[1..].to_vec()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_packet() {
        let packet = Packet::new(5, vec![1, 2, 3]);

        assert_eq!(packet.header.packet_id, 5);
        assert_eq!(packet.payload_size(), 3);
    }

    #[test]
    fn rejects_empty_packet() {
        assert_eq!(
            decode_packet(&[]),
            Err(ProtocolError::EmptyPacket)
        );
    }
}
