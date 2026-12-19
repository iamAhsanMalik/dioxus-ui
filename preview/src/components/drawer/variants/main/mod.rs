use dioxus_components::drawer::{
    Drawer, DrawerBackdrop, DrawerClose, DrawerContent, DrawerDescription, DrawerHandle,
    DrawerSide, DrawerTitle, DrawerTrigger,
};
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    rsx! {
        Drawer {
            side: DrawerSide::Right,
            DrawerTrigger { "Open Drawer" }
            DrawerBackdrop {}
            DrawerContent {
                DrawerHandle {}
                DrawerTitle { "Workspace Settings" }
                DrawerDescription { "Configure notifications and display preferences." }
                DrawerClose { "Close Drawer" }
            }
        }
    }
}
