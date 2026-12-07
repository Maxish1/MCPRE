// MCPRE - Network
// Initial multiplayer networking foundation.

use std::net::SocketAddr;

/// Network connection state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Disconnecting,
}

/// Server connection information.
#[derive(Debug, Clone)]
pub struct ServerAddress {
    pub host: String,
    pub port: u16,
}

impl ServerAddress {
    pub fn new(host: impl Into<String>, port: u16) -> Self {
        Self {
            host: host.into(),
            port,
        }
    }

    pub fn socket_address(&self) -> Option<SocketAddr> {
        format!("{}:{}", self.host, self.port)
            .parse()
            .ok()
    }
}

/// Basic packet representation.
/// Actual Bedrock packet encoding is not implemented yet.
#[derive(Debug, Clone)]
pub struct NetworkPacket {
    pub packet_id: u32,
    pub payload: Vec<u8>,
}

impl NetworkPacket {
    pub fn new(packet_id: u32, payload: Vec<u8>) -> Self {
        Self { packet_id, payload }
    }

    pub fn payload_size(&self) -> usize {
        self.payload.len()
    }
}

/// Multiplayer network session.
#[derive(Debug)]
pub struct NetworkSession {
    pub server: ServerAddress,
    pub state: ConnectionState,
    pub packets_sent: u64,
    pub packets_received: u64,
}

impl NetworkSession {
    pub fn new(server: ServerAddress) -> Self {
        Self {
            server,
            state: ConnectionState::Disconnected,
            packets_sent: 0,
            packets_received: 0,
        }
    }

    pub fn begin_connect(&mut self) {
        if self.state == ConnectionState::Disconnected {
            self.state = ConnectionState::Connecting;
        }
    }

    pub fn mark_connected(&mut self) {
        if self.state == ConnectionState::Connecting {
            self.state = ConnectionState::Connected;
        }
    }

    pub fn record_sent(&mut self) {
        if self.state == ConnectionState::Connected {
            self.packets_sent += 1;
        }
    }

    pub fn record_received(&mut self) {
        if self.state == ConnectionState::Connected {
            self.packets_received += 1;
        }
    }

    pub fn disconnect(&mut self) {
        self.state = ConnectionState::Disconnected;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_connects() {
        let server = ServerAddress::new("127.0.0.1", 19132);
        let mut session = NetworkSession::new(server);

        session.begin_connect();
        assert_eq!(session.state, ConnectionState::Connecting);

        session.mark_connected();
        assert_eq!(session.state, ConnectionState::Connected);
    }

    #[test]
    fn packet_stores_payload() {
        let packet = NetworkPacket::new(1, vec![1, 2, 3]);

        assert_eq!(packet.packet_id, 1);
        assert_eq!(packet.payload_size(), 3);
    }

    #[test]
    fn disconnected_session_does_not_count_packets() {
        let server = ServerAddress::new("localhost", 19132);
        let mut session = NetworkSession::new(server);

        session.record_sent();
        assert_eq!(session.packets_sent, 0);
    }
}
