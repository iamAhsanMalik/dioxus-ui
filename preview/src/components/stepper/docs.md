Stepper tracks multi-step workflows with `completed`, `active`, and `inactive` states and `aria-current="step"`.

## Component Structure

```rust
Stepper {
    default_step: 0,
    StepperItem {
        index: 0,
        StepperTrigger {
            StepperIndicator {}
            StepperTitle { "Account" }
        }
    }
}
```
