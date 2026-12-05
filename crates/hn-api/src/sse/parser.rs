//! Incremental Server-Sent Events parser (WHATWG "event stream" format).

/// One dispatched SSE message.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SseMessage {
    pub event: String,
    pub data: String,
}

/// Feeds arbitrary byte chunks and yields complete messages.
#[derive(Debug, Default)]
pub struct SseParser {
    buffer: Vec<u8>,
    event: String,
    data: Vec<String>,
}

impl SseParser {
    pub fn new() -> Self {
        Self::default()
    }

    /// Push a chunk; returns every message completed by it.
    pub fn push(&mut self, chunk: &[u8]) -> Vec<SseMessage> {
        self.buffer.extend_from_slice(chunk);
        let mut out = Vec::new();
        while let Some(pos) = self.buffer.iter().position(|b| *b == b'\n') {
            let mut line: Vec<u8> = self.buffer.drain(..=pos).collect();
            line.pop();
            if line.last() == Some(&b'\r') {
                line.pop();
            }
            let line = String::from_utf8_lossy(&line).into_owned();
            if let Some(msg) = self.line(&line) {
                out.push(msg);
            }
        }
        out
    }

    fn line(&mut self, line: &str) -> Option<SseMessage> {
        if line.is_empty() {
            return self.dispatch();
        }
        if line.starts_with(':') {
            return None; // comment
        }
        let (field, value) = match line.split_once(':') {
            Some((f, v)) => (f, v.strip_prefix(' ').unwrap_or(v)),
            None => (line, ""),
        };
        match field {
            "event" => self.event = value.to_string(),
            "data" => self.data.push(value.to_string()),
            _ => {} // `id` and `retry` are unused by Firebase
        }
        None
    }

    fn dispatch(&mut self) -> Option<SseMessage> {
        if self.data.is_empty() && self.event.is_empty() {
            return None;
        }
        let msg = SseMessage { event: std::mem::take(&mut self.event), data: std::mem::take(&mut self.data).join("\n") };
        Some(msg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_split_frames() {
        let mut p = SseParser::new();
        assert!(p.push(b"event: put\nda").is_empty());
        let msgs = p.push(b"ta: {\"a\":1}\r\n\r\n: comment\nevent: keep-alive\ndata: null\n\n");
        assert_eq!(msgs.len(), 2);
        assert_eq!(msgs[0].event, "put");
        assert_eq!(msgs[0].data, "{\"a\":1}");
        assert_eq!(msgs[1].event, "keep-alive");
    }
}
