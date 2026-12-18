Bubble renders incoming and outgoing chat bubbles with avatars, headers, footers, variants, and typing indicators.

## Component Structure

```rust
Bubble {
    placement: BubblePlacement::Start,
    BubbleHeader { "Assistant" }
    BubbleContent { "Hello! How can I help?" }
    BubbleFooter { "Just now" }
}
```
