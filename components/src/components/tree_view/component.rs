use dioxus::prelude::*;
use dioxus_primitives::TreeView as TreeViewPrimitive;

#[css_module("/src/components/tree_view/style.css")]
pub struct Styles;

#[component]
pub fn TreeView(props: TreeViewPrimitive::RootProps) -> Element {
    rsx! {
        TreeViewPrimitive::Root {
            class: Styles::dx_tree_view,
            aria_label: props.aria_label,
            expanded: props.expanded,
            default_expanded: props.default_expanded,
            on_expanded_change: props.on_expanded_change,
            selected: props.selected,
            default_selected: props.default_selected,
            on_selected_change: props.on_selected_change,
            multi_select: props.multi_select,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn TreeViewItem(props: TreeViewPrimitive::ItemProps) -> Element {
    rsx! {
        TreeViewPrimitive::Item {
            class: Styles::dx_tree_item,
            value: props.value,
            disabled: props.disabled,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn TreeViewTrigger(props: TreeViewPrimitive::TriggerProps) -> Element {
    rsx! {
        TreeViewPrimitive::Trigger {
            class: Styles::dx_tree_trigger,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn TreeViewContent(props: TreeViewPrimitive::ContentProps) -> Element {
    rsx! {
        TreeViewPrimitive::Content {
            class: Styles::dx_tree_content,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn TreeViewIndicator(props: TreeViewPrimitive::IndicatorProps) -> Element {
    rsx! {
        TreeViewPrimitive::Indicator {
            class: Styles::dx_tree_indicator,
            attributes: props.attributes,
            {props.children}
        }
    }
}
