use dioxus::prelude::*;
use dioxus_primitives::Breadcrumb as BreadcrumbPrimitive;

#[css_module("/src/components/breadcrumb/style.css")]
pub struct Styles;

#[component]
pub fn Breadcrumb(props: BreadcrumbPrimitive::RootProps) -> Element {
    rsx! {
        BreadcrumbPrimitive::Root {
            class: Styles::dx_breadcrumb,
            aria_label: props.aria_label,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn BreadcrumbList(props: BreadcrumbPrimitive::ListProps) -> Element {
    rsx! {
        BreadcrumbPrimitive::List {
            class: Styles::dx_breadcrumb_list,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn BreadcrumbItem(props: BreadcrumbPrimitive::ItemProps) -> Element {
    rsx! {
        BreadcrumbPrimitive::Item {
            class: Styles::dx_breadcrumb_item,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn BreadcrumbLink(props: BreadcrumbPrimitive::LinkProps) -> Element {
    rsx! {
        BreadcrumbPrimitive::Link {
            class: Styles::dx_breadcrumb_link,
            href: props.href,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn BreadcrumbPage(props: BreadcrumbPrimitive::PageProps) -> Element {
    rsx! {
        BreadcrumbPrimitive::Page {
            class: Styles::dx_breadcrumb_page,
            attributes: props.attributes,
            {props.children}
        }
    }
}

#[component]
pub fn BreadcrumbSeparator(props: BreadcrumbPrimitive::SeparatorProps) -> Element {
    rsx! {
        BreadcrumbPrimitive::Separator {
            class: Styles::dx_breadcrumb_separator,
            attributes: props.attributes,
            children: props.children,
        }
    }
}

#[component]
pub fn BreadcrumbEllipsis(props: BreadcrumbPrimitive::EllipsisProps) -> Element {
    rsx! {
        BreadcrumbPrimitive::Ellipsis {
            class: Styles::dx_breadcrumb_ellipsis,
            label: props.label,
            attributes: props.attributes,
            children: props.children,
        }
    }
}
