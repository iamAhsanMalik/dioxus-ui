OtpInput renders segmented one-time passcode slots backed by a single `autocomplete="one-time-code"` input with auto-advance, Backspace, and multi-digit paste support.

## Component Structure

```rust
OtpInput {
    length: 6,
    OtpInputGroup {
        OtpInputSlot { index: 0 }
        OtpInputSlot { index: 1 }
        OtpInputSlot { index: 2 }
    }
    OtpInputSeparator {}
    OtpInputGroup {
        OtpInputSlot { index: 3 }
        OtpInputSlot { index: 4 }
        OtpInputSlot { index: 5 }
    }
}
```
