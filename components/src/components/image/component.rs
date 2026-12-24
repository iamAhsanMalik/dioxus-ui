use dioxus::prelude::*;
use dioxus_primitives::Image as ImagePrimitive;
pub use dioxus_primitives::Image::ImageStatus;

#[css_module("/src/components/image/style.css")]
pub struct Styles;

#[component]
pub fn Image(props: ImagePrimitive::RootProps) -> Element {
    rsx! {
        ImagePrimitive::Root {
            class: Styles::dx_image,
            on_status_change: props.on_status_change,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn ImageImg(props: ImagePrimitive::ImgProps) -> Element {
    rsx! {
        ImagePrimitive::Img {
            class: Styles::dx_image_img,
            src: props.src,
            alt: props.alt,
            lazy: props.lazy,
            attributes: props.attributes,
        }
    }
}

#[component]
pub fn ImageLoading(props: ImagePrimitive::LoadingProps) -> Element {
    rsx! {
        ImagePrimitive::Loading {
            class: Styles::dx_image_slot,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn ImageFallback(props: ImagePrimitive::FallbackProps) -> Element {
    rsx! {
        ImagePrimitive::Fallback {
            class: Styles::dx_image_slot,
            attributes: props.attributes,
            {props.children}
        }
    }
}
