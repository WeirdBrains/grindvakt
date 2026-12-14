//! How errors are shown to people: a plain sentence for what could not be done, then the
//! reason, each as its own paragraph. No "Caused by" chain and no internal wording.

/// Renders an error chain for the terminal.
///
/// The outermost message says what Grindvakt was doing ("Grindvakt could not update the A record
/// for www.example.com."); the following paragraphs say why and what to do. A cause whose text
/// is already part of the message before it (an I/O error repeated by its parent) is left out.
pub fn render(err: &anyhow::Error) -> String {
    let mut parts: Vec<String> = Vec::new();
    for cause in err.chain() {
        let text = cause.to_string();
        let text = text.trim();
        if text.is_empty() || parts.iter().any(|p| p.contains(text)) {
            continue;
        }
        parts.push(text.to_string());
    }
    let mut out = String::new();
    for (i, p) in parts.iter().enumerate() {
        if i == 0 {
            out.push_str("Error: ");
        } else {
            out.push_str("\n\n");
        }
        out.push_str(p);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::render;
    use anyhow::{Context, anyhow};

    #[test]
    fn context_then_reason_as_paragraphs() {
        let e = anyhow!("DigitalOcean has 2 A records for www.example.com.\n  - id 1\n  - id 2")
            .context("Grindvakt could not update the A record for www.example.com.");
        let text = render(&e);
        assert_eq!(
            text,
            "Error: Grindvakt could not update the A record for www.example.com.\n\nDigitalOcean has 2 A records for www.example.com.\n  - id 1\n  - id 2"
        );
        assert!(!text.contains("Caused by"));
    }

    #[test]
    fn repeated_causes_are_dropped() {
        let io = std::io::Error::other("disk full");
        let e = anyhow::Error::new(io)
            .context("Could not save the vault: disk full")
            .context("Grindvakt could not finish setup.");
        let text = render(&e);
        assert_eq!(text.matches("disk full").count(), 1, "{text}");
    }

    #[test]
    fn a_single_message_is_one_line() {
        let r: Result<(), _> = Err(anyhow!("There is no settings file."));
        let text = render(&r.context("").unwrap_err());
        assert_eq!(text, "Error: There is no settings file.");
    }
}
