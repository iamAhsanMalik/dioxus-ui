use dioxus::prelude::*;
use dioxus_primitives::Command as CommandPrimitive;

#[css_module("/src/components/command/style.css")]
pub struct Styles;

#[component]
pub fn Command(props: CommandPrimitive::RootProps) -> Element {
    rsx! {
        CommandPrimitive::Root {
            class: Styles::dx_command,
            list_id: props.list_id,
            default_query: props.default_query,
            loop_navigation: props.loop_navigation,
            on_select: props.on_select,
            on_query_change: props.on_query_change,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CommandInput(props: CommandPrimitive::InputProps) -> Element {
    rsx! {
        CommandPrimitive::Input {
            class: Styles::dx_command_input,
            placeholder: props.placeholder,
            on_value_change: props.on_value_change,
            attributes: props.attributes,
        }
    }
}

#[component]
pub fn CommandList(props: CommandPrimitive::ListProps) -> Element {
    rsx! {
        CommandPrimitive::List {
            class: Styles::dx_command_list,
            aria_label: props.aria_label,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CommandEmpty(props: CommandPrimitive::EmptyProps) -> Element {
    rsx! {
        CommandPrimitive::Empty {
            class: Styles::dx_command_empty,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CommandGroup(props: CommandPrimitive::GroupProps) -> Element {
    rsx! {
        CommandPrimitive::Group {
            class: Styles::dx_command_group,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CommandGroupLabel(props: CommandPrimitive::GroupLabelProps) -> Element {
    rsx! {
        CommandPrimitive::GroupLabel {
            class: Styles::dx_command_group_label,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CommandItem(props: CommandPrimitive::ItemProps) -> Element {
    rsx! {
        CommandPrimitive::Item {
            class: Styles::dx_command_item,
            value: props.value,
            keywords: props.keywords,
            disabled: props.disabled,
            on_select: props.on_select,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn CommandSeparator(props: CommandPrimitive::SeparatorProps) -> Element {
    rsx! {
        CommandPrimitive::Separator {
            class: Styles::dx_command_separator,
            attributes: props.attributes,
        }
    }
}
