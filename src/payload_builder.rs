//! # Webhook Payload Builder
//!
//! Traits and implementations for constructing channel-specific JSON payloads
//! for Slack, Discord, Telegram, and generic webhooks.

use pulldown_cmark::{Parser, html};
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
///   "parse_mode": "html",
///   "disable_web_page_preview": true
/// }
/// ```
pub struct TelegramPayloadBuilder {
    /// The chat ID to send the message to.
    pub chat_id: String,
    /// Whether to disable web page previews in the message.
    pub disable_web_preview: bool,
}

impl WebhookPayloadBuilder for TelegramPayloadBuilder {
    fn build_payload(&self, title: &str, body: &str) -> serde_json::Value {
        let mut title_html = String::new();
        html::push_html(&mut title_html, Parser::new(title));

        let mut body_html = String::new();
        html::push_html(&mut body_html, Parser::new(body));

        // Telegram HTML doesn't support <p> tags, so we strip them.
        let clean_title = title_html
            .replace("<p>", "")
            .replace("</p>", "")
            .trim()
            .to_string();
        let clean_body = body_html
            .replace("<p>", "")
            .replace("</p>", "\n")
            .trim()
            .to_string();

        let text = format!("<b>{clean_title}</b>\n\n{clean_body}");

        json!({
            "chat_id": self.chat_id,
            "text": text,
            "parse_mode": "html",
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
                "parse_mode": "html",
                "disable_web_page_preview": true
            })
        );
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
