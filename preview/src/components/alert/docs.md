Alerts display concise status messages with semantic ARIA roles (`status` or `alert`).

## Component Structure

```rust
Alert {
    variant: AlertVariant::Success,
    AlertTitle { "Deployment complete" }
    AlertDescription { "Your changes are live in production." }
}
```
