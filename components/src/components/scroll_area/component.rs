use dioxus::prelude::*;
use dioxus_primitives::ScrollArea;

#[component]
pub fn ScrollArea(props: ScrollArea::RootProps) -> Element {
    rsx! {
        document::Link { rel: "stylesheet", href: asset!("./style.css") }
        ScrollArea::Root { ..props }
    }
}
