//! # Webhook Payload Builder
//!
//! Traits and implementations for constructing channel-specific JSON payloads
//! for Slack, Discord, Telegram, and generic webhooks.

use pulldown_cmark::{Event, Parser, Tag, TagEnd};
use serde_json::json;

/// A trait for building channel-specific webhook payloads.
pub trait WebhookPayloadBuilder: Send + Sync {
    /// Builds a webhook payload from a title and rendered body string.
    fn build_payload(&self, title: &str, body: &str) -> serde_json::Value;
}

/// A payload builder for Slack notifications.
///
/// Creates a `blocks`-based section with mrkdwn-formatted text.
///
/// ### JSON Output
/// ```json
/// {
///   "blocks": [
///     {
///       "type": "section",
///       "text": {
///         "type": "mrkdwn",
///         "text": "*Title*\n\nBody message"
///       }
///     }
///   ]
/// }
/// ```
#[derive(Default)]
pub struct SlackPayloadBuilder;

impl WebhookPayloadBuilder for SlackPayloadBuilder {
    fn build_payload(&self, title: &str, body: &str) -> serde_json::Value {
        let full_message = format!("*{title}*\n\n{body}");
        json!({
            "blocks": [
                {
                    "type": "section",
                    "text": {
                        "type": "mrkdwn",
                        "text": full_message
                    }
                }
            ]
        })
    }
}

/// A payload builder for Discord notifications.
///
/// Creates a simple `content` field with markdown-formatted text.
///
/// ### JSON Output
/// ```json
/// {
///   "content": "*Title*\n\nBody message"
/// }
/// ```
#[derive(Default)]
pub struct DiscordPayloadBuilder;

impl WebhookPayloadBuilder for DiscordPayloadBuilder {
    fn build_payload(&self, title: &str, body: &str) -> serde_json::Value {
        let full_message = format!("**{title}**\n\n{body}");
        json!({
            "content": full_message
        })
    }
}

/// A payload builder for Telegram notifications using HTML.
///
/// Converts markdown input to Telegram-compatible HTML using `pulldown-cmark`.
/// Requires a `chat_id` and optionally allows disabling web page previews.
///
/// ### JSON Output
/// ```json
/// {
///   "chat_id": "12345678",
///   "text": "<b>Title</b>\n\nBody message",
///   "parse_mode": "HTML",
///   "disable_web_page_preview": true
/// }
/// ```
pub struct TelegramPayloadBuilder {
    /// The chat ID to send the message to.
    pub chat_id: String,
    /// Whether to disable web page previews in the message.
    pub disable_web_preview: bool,
}

impl TelegramPayloadBuilder {
    /// Escapes HTML special characters: `<`, `>`, and `&`.
    fn escape_html(s: &str) -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    }

    /// Converts markdown to Telegram-compatible HTML.
    fn markdown_to_html(markdown: &str) -> String {
        let mut html = String::new();
        let parser = Parser::new(markdown);

        for event in parser {
            match event {
                Event::Text(text) => html.push_str(&Self::escape_html(&text)),
                Event::Code(code) => {
                    html.push_str("<code>");
                    html.push_str(&Self::escape_html(&code));
                    html.push_str("</code>");
                }
                Event::Start(Tag::Strong) => html.push_str("<b>"),
                Event::End(TagEnd::Strong) => html.push_str("</b>"),
                Event::Start(Tag::Emphasis) => html.push_str("<i>"),
                Event::End(TagEnd::Emphasis) => html.push_str("</i>"),
                Event::Start(Tag::Strikethrough) => html.push_str("<s>"),
                Event::End(TagEnd::Strikethrough) => html.push_str("</s>"),
                Event::Start(Tag::BlockQuote(_)) => html.push_str("<blockquote>"),
                Event::End(TagEnd::BlockQuote(_)) => html.push_str("</blockquote>"),
                Event::Start(Tag::Link { dest_url, .. }) => {
                    // Escape the URL and wrap it in an <a> tag
                    let href = Self::escape_html(dest_url.as_ref()).replace('"', "&quot;");
                    html.push_str(&format!(r#"<a href=\"{}\">"#, href));
                }
                Event::End(TagEnd::Link) => html.push_str("</a>"),
                Event::Start(Tag::CodeBlock(_)) => html.push_str("<pre>"),
                Event::End(TagEnd::CodeBlock) => html.push_str("</pre>"),
                Event::Start(Tag::Heading { .. }) => html.push_str("<b>"),
                Event::End(TagEnd::Heading(_)) => html.push_str("</b>\n"),
                Event::SoftBreak | Event::HardBreak => html.push('\n'),
                Event::End(TagEnd::Paragraph) => html.push_str("\n\n"),
                Event::Html(content) | Event::InlineHtml(content) => {
                    html.push_str(&Self::escape_html(&content))
                }
                    html.push_str(&Self::escape_html(&content))
                }
                _ => {}
            }
        }
        html.trim().to_string()
    }
}

impl WebhookPayloadBuilder for TelegramPayloadBuilder {
    fn build_payload(&self, title: &str, body: &str) -> serde_json::Value {
        let clean_title = Self::markdown_to_html(title);
        let clean_body = Self::markdown_to_html(body);

        let text = format!("<b>{clean_title}</b>\n\n{clean_body}");

        json!({
            "chat_id": self.chat_id,
            "text": text,
            "parse_mode": "HTML",
            "disable_web_page_preview": self.disable_web_preview
        })
    }
}

/// A payload builder for generic webhooks. Produces a simple `{title, body}`
/// JSON object.
///
/// ### JSON Output
/// ```json
/// {
///   "title": "Title",
///   "body": "Body message"
/// }
/// ```
#[derive(Default)]
pub struct GenericWebhookPayloadBuilder;

impl WebhookPayloadBuilder for GenericWebhookPayloadBuilder {
    fn build_payload(&self, title: &str, body: &str) -> serde_json::Value {
        json!({
            "title": title,
            "body": body
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn test_slack_payload_builder() {
        let payload = SlackPayloadBuilder.build_payload("Test Title", "Test Message");
        assert_eq!(
            payload,
            json!({
                "blocks": [
                    {
                        "type": "section",
                        "text": {
                            "type": "mrkdwn",
                            "text": "*Test Title*\n\nTest Message"
                        }
                    }
                ]
            })
        );
    }

    #[test]
    fn test_discord_payload_builder() {
        let payload = DiscordPayloadBuilder.build_payload("Test Title", "Test Message");
        assert_eq!(
            payload,
            json!({ "content": "**Test Title**\n\nTest Message" })
        );
    }

    #[test]
    fn test_telegram_payload_builder() {
        let builder = TelegramPayloadBuilder {
            chat_id: "12345".to_string(),
            disable_web_preview: true,
        };
        let payload = builder.build_payload("Test Title", "Test Message");
        assert_eq!(
            payload,
            json!({
                "chat_id": "12345",
                "text": "<b>Test Title</b>\n\nTest Message",
                "parse_mode": "HTML",
                "disable_web_page_preview": true
            })
        );
    }

    #[test]
    fn test_telegram_html_escaping() {
        let builder = TelegramPayloadBuilder {
            chat_id: "12345".to_string(),
            disable_web_preview: true,
        };
        let payload = builder.build_payload(
            "A < B & C > D",
            "Check: <script>alert(1)</script> & <b>bold</b>",
        );
        let text = payload["text"].as_str().unwrap();

        // Title should be escaped and bolded
        assert!(text.contains("<b>A &lt; B &amp; C &gt; D</b>"));
        // Body should be escaped but not bolded
        assert!(text.contains(
            "Check: &lt;script&gt;alert(1)&lt;/script&gt; &amp; &lt;b&gt;bold&lt;/b&gt;"
        ));
    }

    #[test]
    fn test_generic_webhook_payload_builder() {
        let payload = GenericWebhookPayloadBuilder.build_payload("Test Title", "Test Message");
        assert_eq!(
            payload,
            json!({ "title": "Test Title", "body": "Test Message" })
        );
    }
}
