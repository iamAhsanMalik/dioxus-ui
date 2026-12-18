TimeField provides accessible Hour, Minute, Second, and AM/PM spinbutton segments with keyboard arrow controls.

## Component Structure

```rust
TimeField {
    TimeFieldSegment { kind: TimeSegmentKind::Hour }
    TimeFieldSeparator {}
    TimeFieldSegment { kind: TimeSegmentKind::Minute }
    TimeFieldPeriod {}
}
```
