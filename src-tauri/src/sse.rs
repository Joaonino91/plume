//! Lecture d'un flux « Server-Sent Events » : la réponse de l'IA arrive en petits morceaux,
//! chacun sous la forme `event: …` / `data: …` suivi d'une ligne vide.
//! Les octets reçus peuvent couper un événement (ou un caractère accentué) n'importe où :
//! on garde le reste en attente jusqu'à la ligne vide suivante.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SseEvent {
    pub event: Option<String>,
    pub data: String,
}

#[derive(Debug, Default)]
pub struct SseParser {
    buffer: Vec<u8>,
}

impl SseParser {
    /// Ajoute des octets reçus et renvoie les événements complets.
    pub fn push(&mut self, bytes: &[u8]) -> Vec<SseEvent> {
        self.buffer.extend(bytes.iter().copied().filter(|b| *b != b'\r'));
        let mut events = Vec::new();
        while let Some(end) = find_blank_line(&self.buffer) {
            let block: Vec<u8> = self.buffer.drain(..end + 2).collect();
            if let Some(event) = parse_block(&block[..end]) {
                events.push(event);
            }
        }
        events
    }
}

fn find_blank_line(buffer: &[u8]) -> Option<usize> {
    buffer.windows(2).position(|w| w == b"\n\n")
}

fn parse_block(block: &[u8]) -> Option<SseEvent> {
    let text = String::from_utf8_lossy(block);
    let mut event = None;
    let mut data: Vec<&str> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() || line.starts_with(':') {
            continue;
        }
        let (field, value) = match line.split_once(':') {
            Some((field, value)) => (field, value.strip_prefix(' ').unwrap_or(value)),
            None => (line, ""),
        };
        match field {
            "event" => event = Some(value.to_string()),
            "data" => data.push(value),
            _ => {}
        }
    }
    if event.is_none() && data.is_empty() {
        None
    } else {
        Some(SseEvent { event, data: data.join("\n") })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evenements_complets() {
        let mut p = SseParser::default();
        let events = p.push(b"event: ping\ndata: {\"a\":1}\n\nevent: stop\ndata: {}\n\n");
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].event.as_deref(), Some("ping"));
        assert_eq!(events[0].data, "{\"a\":1}");
    }

    #[test]
    fn evenement_coupe_en_plusieurs_morceaux() {
        let mut p = SseParser::default();
        assert!(p.push(b"data: {\"text\":\"Bon").is_empty());
        assert!(p.push(b"jour\"}\n").is_empty());
        let events = p.push(b"\ndata: [DONE]\n\n");
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].data, "{\"text\":\"Bonjour\"}");
        assert_eq!(events[1].data, "[DONE]");
    }

    #[test]
    fn caractere_accentue_coupe_au_milieu() {
        let bytes = "data: café\n\n".as_bytes();
        let cut = bytes.iter().position(|b| *b == 0xC3).unwrap() + 1;
        let mut p = SseParser::default();
        assert!(p.push(&bytes[..cut]).is_empty());
        assert_eq!(p.push(&bytes[cut..])[0].data, "café");
    }

    #[test]
    fn fins_de_ligne_windows_et_commentaires() {
        let mut p = SseParser::default();
        let events = p.push(b": keep-alive\r\n\r\nevent: x\r\ndata: 1\r\n\r\n");
        assert_eq!(events, vec![SseEvent { event: Some("x".into()), data: "1".into() }]);
    }
}
