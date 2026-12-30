
///
/// TestSession::freeTcpPort() to get any free available TCP port
pub struct TestSession {}
///
/// 
impl TestSession {
    ///
    /// Returns any free available TCP port as usize
    pub fn free_tcp_port_int(ip: impl AsRef<str>) -> usize {
        std::net::TcpListener::bind(format!("{}:0", ip.as_ref())).unwrap().local_addr().unwrap().port() as usize
    }
    ///
    /// Returns any free available TCP port as &str
    pub fn free_tcp_port_str(ip: impl AsRef<str>) -> String {
        std::net::TcpListener::bind(format!("{}:0", ip.as_ref())).unwrap().local_addr().unwrap().port().to_string()
    }
}
