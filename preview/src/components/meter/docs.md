Meter visualizes a scalar measurement within a known range using `role="meter"`.

## Component Structure

```rust
Meter {
    value: 72.0,
    min: 0.0,
    max: 100.0,
    MeterLabel { "Storage" }
    MeterValue {}
    MeterTrack { MeterIndicator {} }
}
```
