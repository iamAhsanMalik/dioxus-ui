Field wires accessible label, description, and validation error IDs to a form control automatically.

## Component Structure

```rust
Field {
    invalid: true,
    FieldLabel { "Email" }
    FieldControl { placeholder: "you@example.com" }
    FieldDescription { "We never share your email." }
    FieldError { "Please enter a valid email address." }
}
```
