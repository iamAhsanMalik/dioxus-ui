use dioxus::prelude::*;
use dioxus_primitives::ScrollArea;

#[component]
pub fn ScrollArea(props: ScrollArea::RootProps) -> Element {
    ScrollArea::Root(props)
}
