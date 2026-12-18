NumberField provides an accessible numeric spinbutton with increment/decrement steppers, min/max clamping, and keyboard arrow controls.

## Component Structure

```rust
NumberField {
    default_value: Some(5.0),
    min: Some(0.0),
    max: Some(10.0),
    step: 1.0,
    NumberFieldGroup {
        NumberFieldDecrement { "-" }
        NumberFieldInput {}
        NumberFieldIncrement { "+" }
    }
}
```
