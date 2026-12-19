A styled, accessible form container for collecting and validating user input with native `<form>` semantics.

## Component Structure

```rust
rsx! {
    Form {
        onsubmit: move |evt| {
            // Handle form submission
        },
        FormField {
            label { r#for: "email", "Email" }
            input { id: "email", r#type: "email" }
            FormMessage { "We'll never share your email." }
        }
        FormActions {
            button { r#type: "submit", "Submit" }
        }
    }
}
```
