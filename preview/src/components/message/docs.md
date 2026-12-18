Message structures AI and human conversation turns with semantic roles, delivery/streaming states, and action toolbars.

## Component Structure

```rust
Message {
    role: MessageRole::Assistant,
    status: MessageStatus::Sent,
    MessageHeader {
        MessageAuthor { "Gemini" }
        MessageTimestamp { "10:42 AM" }
    }
    MessageContent { "Ready to ship." }
    MessageActions {
        MessageAction { "Copy" }
    }
}
```
