Attachment displays uploaded or queued files with previews, metadata, progress bars, and removal actions.

## Component Structure

```rust
AttachmentList {
    AttachmentItem {
        status: AttachmentStatus::Ready,
        AttachmentName { "report.pdf" }
        AttachmentMeta { "1.2 MB" }
        AttachmentRemove {}
    }
}
```
