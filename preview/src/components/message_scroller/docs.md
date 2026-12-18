MessageScroller provides a tail-following `role="log"` conversation viewport with unread tracking and a JumpToBottom action.

## Component Structure

```rust
MessageScroller {
    item_count: messages.len(),
    unread_count: unread(),
    MessageScrollerViewport {
        MessageScrollerList { /* messages */ }
    }
    MessageScrollerJumpToBottom {}
}
```
