#[derive(Clone, Debug)]
pub struct Config {
    pub name: String,
    pub url: String,
    pub ping_duration: u64,
    pub ping_message: String,
    pub ping_timeout: u64,
    pub reconnect_timeout: u64,
    pub use_text_ping: Option<bool>,
    /// tungstenite's read buffer; `None` keeps its default (128 KiB). tungstenite zero-fills the spare part of
    /// this buffer on every socket read, so a large value costs CPU per message: 32 MB pinned two cores at a
    /// few hundred Binance trades a second. It is not a limit on message size (`max_message_size` is).
    pub read_buffer_size: Option<usize>,
    pub write_buffer_size: Option<usize>,
    pub max_message_size: Option<usize>,
    pub max_frame_size: Option<usize>,
    pub tcp_recv_buffer_size: Option<usize>,
    pub tcp_send_buffer_size: Option<usize>,
    pub tcp_nodelay: Option<bool>,
    pub broadcast_channel_size: Option<usize>,
    /// Extra HTTP headers sent with the websocket upgrade request (e.g. `User-Agent`).
    pub headers: Vec<(String, String)>,
}
