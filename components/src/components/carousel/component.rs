use dioxus::prelude::*;
use dioxus_primitives::Carousel as CarouselPrimitive;
pub use dioxus_primitives::Carousel::CarouselOrientation;

#[css_module("/src/components/carousel/style.css")]
pub struct Styles;

#[component]
pub fn Carousel(props: CarouselPrimitive::RootProps) -> Element {
    rsx! {
        CarouselPrimitive::Root {
            class: Styles::dx_carousel,
            count: props.count,
            index: props.index,
            default_index: props.default_index,
            on_index_change: props.on_index_change,
            loop_slides: props.loop_slides,
            orientation: props.orientation,
            aria_label: props.aria_label,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CarouselViewport(props: CarouselPrimitive::ViewportProps) -> Element {
    rsx! {
        CarouselPrimitive::Viewport {
            class: Styles::dx_carousel_viewport,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CarouselTrack(props: CarouselPrimitive::TrackProps) -> Element {
    rsx! {
        CarouselPrimitive::Track {
            class: Styles::dx_carousel_track,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CarouselSlide(props: CarouselPrimitive::SlideProps) -> Element {
    rsx! {
        CarouselPrimitive::Slide {
            class: Styles::dx_carousel_slide,
            index: props.index,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CarouselPrevious(props: CarouselPrimitive::PreviousProps) -> Element {
    rsx! {
        CarouselPrimitive::Previous {
            class: Styles::dx_carousel_nav,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CarouselNext(props: CarouselPrimitive::NextProps) -> Element {
    rsx! {
        CarouselPrimitive::Next {
            class: Styles::dx_carousel_nav,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CarouselIndicators(props: CarouselPrimitive::IndicatorsProps) -> Element {
    rsx! {
        CarouselPrimitive::Indicators {
            class: Styles::dx_carousel_indicators,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CarouselIndicator(props: CarouselPrimitive::IndicatorProps) -> Element {
    rsx! {
        CarouselPrimitive::Indicator {
            class: Styles::dx_carousel_indicator,
            index: props.index,
            attributes: props.attributes,
        }
    }
}
