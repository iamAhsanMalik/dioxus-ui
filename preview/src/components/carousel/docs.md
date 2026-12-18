Carousels cycle through slides with keyboard navigation, previous/next controls, and indicator tabs.

## Component Structure

```rust
Carousel {
    count: 3usize,
    CarouselViewport {
        CarouselTrack {
            CarouselSlide { index: 0, "Slide 1" }
            CarouselSlide { index: 1, "Slide 2" }
            CarouselSlide { index: 2, "Slide 3" }
        }
    }
    CarouselPrevious {}
    CarouselNext {}
}
```
