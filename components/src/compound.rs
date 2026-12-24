//! Compound PascalCase namespaces for styled `dioxus_components` wrappers.
//!
//! Allows ergonomic compound JSX-like usage (e.g. `Accordion::Root`,
//! `Resizable::Group`, `Tabs::Trigger`) alongside the existing flat snake_case
//! module exports (`dioxus_components::accordion::Accordion`).

#[allow(non_snake_case)]
pub mod Accordion {
    pub use crate::components::accordion::Accordion as Root;
    pub use crate::components::accordion::AccordionContent as Content;
    pub use crate::components::accordion::AccordionItem as Item;
    pub use crate::components::accordion::AccordionTrigger as Trigger;
    pub use crate::components::accordion::*;
}

#[allow(non_snake_case)]
pub mod Alert {
    pub use crate::components::alert::Alert as Root;
    pub use crate::components::alert::AlertDescription as Description;
    pub use crate::components::alert::AlertTitle as Title;
    pub use crate::components::alert::*;
}

#[allow(non_snake_case)]
pub mod AlertDialog {
    pub use crate::components::alert_dialog::AlertDialog as Root;
    pub use crate::components::alert_dialog::AlertDialogAction as Action;
    pub use crate::components::alert_dialog::AlertDialogActions as Actions;
    pub use crate::components::alert_dialog::AlertDialogCancel as Cancel;
    pub use crate::components::alert_dialog::AlertDialogConfirmInput as ConfirmInput;
    pub use crate::components::alert_dialog::AlertDialogDescription as Description;
    pub use crate::components::alert_dialog::AlertDialogFooter as Footer;
    pub use crate::components::alert_dialog::AlertDialogHeader as Header;
    pub use crate::components::alert_dialog::AlertDialogTitle as Title;
    pub use crate::components::alert_dialog::*;
}

#[allow(non_snake_case)]
pub mod AspectRatio {
    pub use crate::components::aspect_ratio::AspectRatio as Root;
    pub use crate::components::aspect_ratio::*;
}

#[allow(non_snake_case)]
pub mod Attachment {
    pub use crate::components::attachment::AttachmentItem as Item;
    pub use crate::components::attachment::AttachmentList as List;
    pub use crate::components::attachment::AttachmentMeta as Meta;
    pub use crate::components::attachment::AttachmentName as Name;
    pub use crate::components::attachment::AttachmentPreview as Preview;
    pub use crate::components::attachment::AttachmentProgress as Progress;
    pub use crate::components::attachment::AttachmentRemove as Remove;
    pub use crate::components::attachment::*;
}

#[allow(non_snake_case)]
pub mod Avatar {
    pub use crate::components::avatar::Avatar as Root;
    pub use crate::components::avatar::AvatarFallback as Fallback;
    pub use crate::components::avatar::AvatarImage as Image;
    pub use crate::components::avatar::*;
}

#[allow(non_snake_case)]
pub mod Badge {
    pub use crate::components::badge::Badge as Root;
    pub use crate::components::badge::*;
}

#[allow(non_snake_case)]
pub mod Breadcrumb {
    pub use crate::components::breadcrumb::Breadcrumb as Root;
    pub use crate::components::breadcrumb::BreadcrumbEllipsis as Ellipsis;
    pub use crate::components::breadcrumb::BreadcrumbItem as Item;
    pub use crate::components::breadcrumb::BreadcrumbLink as Link;
    pub use crate::components::breadcrumb::BreadcrumbList as List;
    pub use crate::components::breadcrumb::BreadcrumbPage as Page;
    pub use crate::components::breadcrumb::BreadcrumbSeparator as Separator;
    pub use crate::components::breadcrumb::*;
}

#[allow(non_snake_case)]
pub mod Bubble {
    pub use crate::components::bubble::Bubble as Root;
    pub use crate::components::bubble::BubbleAvatar as Avatar;
    pub use crate::components::bubble::BubbleContent as Content;
    pub use crate::components::bubble::BubbleFooter as Footer;
    pub use crate::components::bubble::BubbleHeader as Header;
    pub use crate::components::bubble::BubbleTyping as Typing;
    pub use crate::components::bubble::*;
}

#[allow(non_snake_case)]
pub mod Button {
    pub use crate::components::button::Button as Root;
    pub use crate::components::button::ButtonGroup as Group;
    pub use crate::components::button::SplitButton as Split;
    pub use crate::components::button::*;
}

#[allow(non_snake_case)]
pub mod Calendar {
    pub use crate::components::calendar::Calendar as Root;
    pub use crate::components::calendar::RangeCalendar as Range;
    pub use crate::components::calendar::*;
}

#[allow(non_snake_case)]
pub mod Card {
    pub use crate::components::card::Card as Root;
    pub use crate::components::card::CardAction as Action;
    pub use crate::components::card::CardContent as Content;
    pub use crate::components::card::CardDescription as Description;
    pub use crate::components::card::CardFooter as Footer;
    pub use crate::components::card::CardHeader as Header;
    pub use crate::components::card::CardTitle as Title;
    pub use crate::components::card::*;
}

#[allow(non_snake_case)]
pub mod Carousel {
    pub use crate::components::carousel::Carousel as Root;
    pub use crate::components::carousel::CarouselIndicator as Indicator;
    pub use crate::components::carousel::CarouselIndicators as Indicators;
    pub use crate::components::carousel::CarouselNext as Next;
    pub use crate::components::carousel::CarouselPrevious as Previous;
    pub use crate::components::carousel::CarouselSlide as Slide;
    pub use crate::components::carousel::CarouselTrack as Track;
    pub use crate::components::carousel::CarouselViewport as Viewport;
    pub use crate::components::carousel::*;
}

#[allow(non_snake_case)]
pub mod Chart {
    pub use crate::components::chart::Chart as Root;
    pub use crate::components::chart::ChartCanvas as Canvas;
    pub use crate::components::chart::ChartHeader as Header;
    pub use crate::components::chart::ChartLegend as Legend;
    pub use crate::components::chart::ChartTitle as Title;
    pub use crate::components::chart::ChartTooltip as Tooltip;
    pub use crate::components::chart::*;
}

#[allow(non_snake_case)]
pub mod Checkbox {
    pub use crate::components::checkbox::Checkbox as Root;
    pub use crate::components::checkbox::*;
}

#[allow(non_snake_case)]
pub mod Collapsible {
    pub use crate::components::collapsible::Collapsible as Root;
    pub use crate::components::collapsible::CollapsibleContent as Content;
    pub use crate::components::collapsible::CollapsibleItem as Item;
    pub use crate::components::collapsible::CollapsibleList as List;
    pub use crate::components::collapsible::CollapsibleTrigger as Trigger;
    pub use crate::components::collapsible::*;
}

#[allow(non_snake_case)]
pub mod ColorPicker {
    pub use crate::components::color_picker::ColorPicker as Picker;
    pub use crate::components::color_picker::ColorPickerPopover as Popover;
    pub use crate::components::color_picker::ColorPickerRoot as Root;
    pub use crate::components::color_picker::ColorPickerSelect as Select;
    pub use crate::components::color_picker::ColorPickerTrigger as Trigger;
    pub use crate::components::color_picker::*;
}

#[allow(non_snake_case)]
pub mod Combobox {
    pub use crate::components::combobox::Combobox as Root;
    pub use crate::components::combobox::ComboboxEmpty as Empty;
    pub use crate::components::combobox::ComboboxOption as Option;
    pub use crate::components::combobox::*;
}

#[allow(non_snake_case)]
pub mod Command {
    pub use crate::components::command::Command as Root;
    pub use crate::components::command::CommandEmpty as Empty;
    pub use crate::components::command::CommandGroup as Group;
    pub use crate::components::command::CommandGroupLabel as GroupLabel;
    pub use crate::components::command::CommandInput as Input;
    pub use crate::components::command::CommandItem as Item;
    pub use crate::components::command::CommandList as List;
    pub use crate::components::command::CommandSeparator as Separator;
    pub use crate::components::command::*;
}

#[allow(non_snake_case)]
pub mod ContextMenu {
    pub use crate::components::context_menu::ContextMenu as Root;
    pub use crate::components::context_menu::ContextMenuContent as Content;
    pub use crate::components::context_menu::ContextMenuItem as Item;
    pub use crate::components::context_menu::ContextMenuTrigger as Trigger;
    pub use crate::components::context_menu::*;
}

#[allow(non_snake_case)]
pub mod DataGrid {
    pub use crate::components::data_grid::DataGrid as Root;
    pub use crate::components::data_grid::*;
}

#[allow(non_snake_case)]
pub mod DatePicker {
    pub use crate::components::date_picker::DatePicker as Root;
    pub use crate::components::date_picker::DateRangePicker as Range;
    pub use crate::components::date_picker::*;
}

#[allow(non_snake_case)]
pub mod DescriptionList {
    pub use crate::components::description_list::DescriptionDetails as Details;
    pub use crate::components::description_list::DescriptionItem as Item;
    pub use crate::components::description_list::DescriptionList as Root;
    pub use crate::components::description_list::DescriptionTerm as Term;
    pub use crate::components::description_list::*;
}

#[allow(non_snake_case)]
pub mod Dialog {
    pub use crate::components::dialog::Dialog as Root;
    pub use crate::components::dialog::DialogBody as Body;
    pub use crate::components::dialog::DialogClose as Close;
    pub use crate::components::dialog::DialogDescription as Description;
    pub use crate::components::dialog::DialogFooter as Footer;
    pub use crate::components::dialog::DialogHeader as Header;
    pub use crate::components::dialog::DialogTitle as Title;
    pub use crate::components::dialog::*;
}

#[allow(non_snake_case)]
pub mod Diff {
    pub use crate::components::diff::Diff as Root;
    pub use crate::components::diff::DiffBody as Body;
    pub use crate::components::diff::DiffHeader as Header;
    pub use crate::components::diff::DiffModeToggle as ModeToggle;
    pub use crate::components::diff::DiffStats as Stats;
    pub use crate::components::diff::DiffTitle as Title;
    pub use crate::components::diff::*;
}

#[allow(non_snake_case)]
pub mod Dock {
    pub use crate::components::dock::Dock as Root;
    pub use crate::components::dock::DockCloseButton as CloseButton;
    pub use crate::components::dock::DockHeader as Header;
    pub use crate::components::dock::DockPane as Pane;
    pub use crate::components::dock::DockPanel as Panel;
    pub use crate::components::dock::DockSplit as Split;
    pub use crate::components::dock::DockTab as Tab;
    pub use crate::components::dock::DockTabList as TabList;
    pub use crate::components::dock::DockZoomButton as ZoomButton;
    pub use crate::components::dock::*;
}

#[allow(non_snake_case)]
pub mod DragAndDropList {
    pub use crate::components::drag_and_drop_list::DragAndDropDropIndicator as DropIndicator;
    pub use crate::components::drag_and_drop_list::DragAndDropList as Root;
    pub use crate::components::drag_and_drop_list::DragAndDropListItem as Item;
    pub use crate::components::drag_and_drop_list::DragAndDropListItems as Items;
    pub use crate::components::drag_and_drop_list::*;
}

#[allow(non_snake_case)]
pub mod Drawer {
    pub use crate::components::drawer::Drawer as Root;
    pub use crate::components::drawer::DrawerBackdrop as Backdrop;
    pub use crate::components::drawer::DrawerBody as Body;
    pub use crate::components::drawer::DrawerClose as Close;
    pub use crate::components::drawer::DrawerContent as Content;
    pub use crate::components::drawer::DrawerDescription as Description;
    pub use crate::components::drawer::DrawerFooter as Footer;
    pub use crate::components::drawer::DrawerHandle as Handle;
    pub use crate::components::drawer::DrawerHeader as Header;
    pub use crate::components::drawer::DrawerTitle as Title;
    pub use crate::components::drawer::DrawerTrigger as Trigger;
    pub use crate::components::drawer::*;
}

#[allow(non_snake_case)]
pub mod DropdownMenu {
    pub use crate::components::dropdown_menu::DropdownMenu as Root;
    pub use crate::components::dropdown_menu::DropdownMenuContent as Content;
    pub use crate::components::dropdown_menu::DropdownMenuItem as Item;
    pub use crate::components::dropdown_menu::DropdownMenuTrigger as Trigger;
    pub use crate::components::dropdown_menu::*;
}

#[allow(non_snake_case)]
pub mod Editor {
    pub use crate::components::editor::Editor as Root;
    pub use crate::components::editor::EditorBody as Body;
    pub use crate::components::editor::EditorGutter as Gutter;
    pub use crate::components::editor::EditorInput as Input;
    pub use crate::components::editor::EditorStatus as Status;
    pub use crate::components::editor::EditorToolbar as Toolbar;
    pub use crate::components::editor::*;
}

#[allow(non_snake_case)]
pub mod Field {
    pub use crate::components::field::Field as Root;
    pub use crate::components::field::FieldControl as Control;
    pub use crate::components::field::FieldDescription as Description;
    pub use crate::components::field::FieldError as Error;
    pub use crate::components::field::FieldLabel as Label;
    pub use crate::components::field::*;
}

#[allow(non_snake_case)]
pub mod Fieldset {
    pub use crate::components::fieldset::Fieldset as Root;
    pub use crate::components::fieldset::FieldsetLegend as Legend;
    pub use crate::components::fieldset::*;
}

#[allow(non_snake_case)]
pub mod Form {
    pub use crate::components::form::Form as Root;
    pub use crate::components::form::FormActions as Actions;
    pub use crate::components::form::FormField as Field;
    pub use crate::components::form::FormMessage as Message;
    pub use crate::components::form::*;
}

#[allow(non_snake_case)]
pub mod GridLayout {
    pub use crate::components::grid_layout::GridLayout as Root;
    pub use crate::components::grid_layout::GridLayoutHandle as Handle;
    pub use crate::components::grid_layout::GridLayoutItem as Item;
    pub use crate::components::grid_layout::GridLayoutResizeHandle as ResizeHandle;
    pub use crate::components::grid_layout::*;
}

#[allow(non_snake_case)]
pub mod HoverCard {
    pub use crate::components::hover_card::HoverCard as Root;
    pub use crate::components::hover_card::HoverCardContent as Content;
    pub use crate::components::hover_card::HoverCardTrigger as Trigger;
    pub use crate::components::hover_card::*;
}

#[allow(non_snake_case)]
pub mod Image {
    pub use crate::components::image::Image as Root;
    pub use crate::components::image::ImageFallback as Fallback;
    pub use crate::components::image::ImageImg as Img;
    pub use crate::components::image::ImageLoading as Loading;
    pub use crate::components::image::*;
}

#[allow(non_snake_case)]
pub mod Input {
    pub use crate::components::input::Input as Root;
    pub use crate::components::input::*;
}

#[allow(non_snake_case)]
pub mod Item {
    pub use crate::components::item::Item as Root;
    pub use crate::components::item::ItemActions as Actions;
    pub use crate::components::item::ItemContent as Content;
    pub use crate::components::item::ItemDescription as Description;
    pub use crate::components::item::ItemFooter as Footer;
    pub use crate::components::item::ItemGroup as Group;
    pub use crate::components::item::ItemHeader as Header;
    pub use crate::components::item::ItemMedia as Media;
    pub use crate::components::item::ItemSeparator as Separator;
    pub use crate::components::item::ItemTitle as Title;
    pub use crate::components::item::*;
}

#[allow(non_snake_case)]
pub mod Kbd {
    pub use crate::components::kbd::Kbd as Root;
    pub use crate::components::kbd::KbdGroup as Group;
    pub use crate::components::kbd::*;
}

#[allow(non_snake_case)]
pub mod Label {
    pub use crate::components::label::Label as Root;
    pub use crate::components::label::*;
}

#[allow(non_snake_case)]
pub mod List {
    pub use crate::components::list::List as Root;
    pub use crate::components::list::ListContent as Content;
    pub use crate::components::list::ListEmpty as Empty;
    pub use crate::components::list::ListItem as Item;
    pub use crate::components::list::ListSearch as Search;
    pub use crate::components::list::ListSection as Section;
    pub use crate::components::list::ListSectionFooter as SectionFooter;
    pub use crate::components::list::ListSectionHeader as SectionHeader;
    pub use crate::components::list::*;
}

#[allow(non_snake_case)]
pub mod Marker {
    pub use crate::components::marker::Marker as Root;
    pub use crate::components::marker::MarkerBadge as Badge;
    pub use crate::components::marker::MarkerIcon as Icon;
    pub use crate::components::marker::MarkerLabel as Label;
    pub use crate::components::marker::*;
}

#[allow(non_snake_case)]
pub mod Menubar {
    pub use crate::components::menubar::Menubar as Root;
    pub use crate::components::menubar::MenubarContent as Content;
    pub use crate::components::menubar::MenubarItem as Item;
    pub use crate::components::menubar::MenubarMenu as Menu;
    pub use crate::components::menubar::MenubarTrigger as Trigger;
    pub use crate::components::menubar::*;
}

#[allow(non_snake_case)]
pub mod Message {
    pub use crate::components::message::Message as Root;
    pub use crate::components::message::MessageAction as Action;
    pub use crate::components::message::MessageActions as Actions;
    pub use crate::components::message::MessageAuthor as Author;
    pub use crate::components::message::MessageContent as Content;
    pub use crate::components::message::MessageHeader as Header;
    pub use crate::components::message::MessageTimestamp as Timestamp;
    pub use crate::components::message::*;
}

#[allow(non_snake_case)]
pub mod MessageScroller {
    pub use crate::components::message_scroller::MessageScroller as Root;
    pub use crate::components::message_scroller::MessageScrollerJumpToBottom as JumpToBottom;
    pub use crate::components::message_scroller::MessageScrollerList as List;
    pub use crate::components::message_scroller::MessageScrollerViewport as Viewport;
    pub use crate::components::message_scroller::*;
}

#[allow(non_snake_case)]
pub mod Meter {
    pub use crate::components::meter::Meter as Root;
    pub use crate::components::meter::MeterIndicator as Indicator;
    pub use crate::components::meter::MeterLabel as Label;
    pub use crate::components::meter::MeterTrack as Track;
    pub use crate::components::meter::MeterValue as Value;
    pub use crate::components::meter::*;
}

#[allow(non_snake_case)]
pub mod Navbar {
    pub use crate::components::navbar::Navbar as Root;
    pub use crate::components::navbar::NavbarContent as Content;
    pub use crate::components::navbar::NavbarItem as Item;
    pub use crate::components::navbar::NavbarNav as Nav;
    pub use crate::components::navbar::NavbarTrigger as Trigger;
    pub use crate::components::navbar::*;
}

#[allow(non_snake_case)]
pub mod NumberField {
    pub use crate::components::number_field::NumberField as Root;
    pub use crate::components::number_field::NumberFieldDecrement as Decrement;
    pub use crate::components::number_field::NumberFieldGroup as Group;
    pub use crate::components::number_field::NumberFieldIncrement as Increment;
    pub use crate::components::number_field::NumberFieldInput as Input;
    pub use crate::components::number_field::*;
}

#[allow(non_snake_case)]
pub mod OtpInput {
    pub use crate::components::otp_input::OtpInput as Root;
    pub use crate::components::otp_input::OtpInputGroup as Group;
    pub use crate::components::otp_input::OtpInputSeparator as Separator;
    pub use crate::components::otp_input::OtpInputSlot as Slot;
    pub use crate::components::otp_input::*;
}

#[allow(non_snake_case)]
pub mod Pagination {
    pub use crate::components::pagination::Pagination as Root;
    pub use crate::components::pagination::PaginationContent as Content;
    pub use crate::components::pagination::PaginationEllipsis as Ellipsis;
    pub use crate::components::pagination::PaginationFirst as First;
    pub use crate::components::pagination::PaginationItem as Item;
    pub use crate::components::pagination::PaginationJumpTo as JumpTo;
    pub use crate::components::pagination::PaginationLast as Last;
    pub use crate::components::pagination::PaginationLink as Link;
    pub use crate::components::pagination::PaginationNext as Next;
    pub use crate::components::pagination::PaginationPageSize as PageSize;
    pub use crate::components::pagination::PaginationPrevious as Previous;
    pub use crate::components::pagination::PaginationSummary as Summary;
    pub use crate::components::pagination::*;
}

#[allow(non_snake_case)]
pub mod Popover {
    pub use crate::components::popover::PopoverBody as Body;
    pub use crate::components::popover::PopoverClose as Close;
    pub use crate::components::popover::PopoverContent as Content;
    pub use crate::components::popover::PopoverDescription as Description;
    pub use crate::components::popover::PopoverFooter as Footer;
    pub use crate::components::popover::PopoverHeader as Header;
    pub use crate::components::popover::PopoverRoot as Root;
    pub use crate::components::popover::PopoverTitle as Title;
    pub use crate::components::popover::PopoverTrigger as Trigger;
    pub use crate::components::popover::*;
}

#[allow(non_snake_case)]
pub mod Progress {
    pub use crate::components::progress::CircularProgress as Circular;
    pub use crate::components::progress::Progress as Root;
    pub use crate::components::progress::*;
}

#[allow(non_snake_case)]
pub mod Questionnaire {
    pub use crate::components::questionnaire::Questionnaire as Root;
    pub use crate::components::questionnaire::QuestionnaireDescription as Description;
    pub use crate::components::questionnaire::QuestionnaireHeader as Header;
    pub use crate::components::questionnaire::QuestionnaireNavigation as Navigation;
    pub use crate::components::questionnaire::QuestionnaireNext as Next;
    pub use crate::components::questionnaire::QuestionnaireOption as Option;
    pub use crate::components::questionnaire::QuestionnairePrev as Prev;
    pub use crate::components::questionnaire::QuestionnaireProgress as Progress;
    pub use crate::components::questionnaire::QuestionnaireQuestion as Question;
    pub use crate::components::questionnaire::QuestionnaireStep as Step;
    pub use crate::components::questionnaire::QuestionnaireSubmit as Submit;
    pub use crate::components::questionnaire::QuestionnaireTitle as Title;
    pub use crate::components::questionnaire::*;
}

#[allow(non_snake_case)]
pub mod RadioGroup {
    pub use crate::components::radio_group::RadioGroup as Root;
    pub use crate::components::radio_group::RadioItem as Item;
    pub use crate::components::radio_group::*;
}

#[allow(non_snake_case)]
pub mod Rating {
    pub use crate::components::rating::Rating as Root;
    pub use crate::components::rating::RatingItem as Item;
    pub use crate::components::rating::*;
}

#[allow(non_snake_case)]
pub mod Resizable {
    pub use crate::components::resizable::ResizableGroup as Group;
    pub use crate::components::resizable::ResizableHandle as Handle;
    pub use crate::components::resizable::ResizablePanel as Panel;
    pub use crate::components::resizable::*;
}

#[allow(non_snake_case)]
pub mod Select {
    pub use crate::components::select::Select as Root;
    pub use crate::components::select::SelectGroup as Group;
    pub use crate::components::select::SelectGroupLabel as GroupLabel;
    pub use crate::components::select::SelectMulti as Multi;
    pub use crate::components::select::SelectOption as Option;
    pub use crate::components::select::*;
}

#[allow(non_snake_case)]
pub mod Settings {
    pub use crate::components::settings::Settings as Root;
    pub use crate::components::settings::SettingsContent as Content;
    pub use crate::components::settings::SettingsGroup as Group;
    pub use crate::components::settings::SettingsItem as Item;
    pub use crate::components::settings::SettingsItemControl as ItemControl;
    pub use crate::components::settings::SettingsItemDescription as ItemDescription;
    pub use crate::components::settings::SettingsItemTitle as ItemTitle;
    pub use crate::components::settings::SettingsNavItem as NavItem;
    pub use crate::components::settings::SettingsSearch as Search;
    pub use crate::components::settings::SettingsSection as Section;
    pub use crate::components::settings::SettingsSidebar as Sidebar;
    pub use crate::components::settings::*;
}

#[allow(non_snake_case)]
pub mod Sheet {
    pub use crate::components::sheet::Sheet as Root;
    pub use crate::components::sheet::SheetClose as Close;
    pub use crate::components::sheet::SheetContentClose as ContentClose;
    pub use crate::components::sheet::SheetDescription as Description;
    pub use crate::components::sheet::SheetFooter as Footer;
    pub use crate::components::sheet::SheetHeader as Header;
    pub use crate::components::sheet::SheetTitle as Title;
    pub use crate::components::sheet::*;
}

#[allow(non_snake_case)]
pub mod Sidebar {
    pub use crate::components::sidebar::Sidebar as Root;
    pub use crate::components::sidebar::SidebarContent as Content;
    pub use crate::components::sidebar::SidebarFooter as Footer;
    pub use crate::components::sidebar::SidebarGroup as Group;
    pub use crate::components::sidebar::SidebarGroupAction as GroupAction;
    pub use crate::components::sidebar::SidebarGroupContent as GroupContent;
    pub use crate::components::sidebar::SidebarGroupLabel as GroupLabel;
    pub use crate::components::sidebar::SidebarHeader as Header;
    pub use crate::components::sidebar::SidebarInset as Inset;
    pub use crate::components::sidebar::SidebarMenu as Menu;
    pub use crate::components::sidebar::SidebarMenuAction as MenuAction;
    pub use crate::components::sidebar::SidebarMenuBadge as MenuBadge;
    pub use crate::components::sidebar::SidebarMenuButton as MenuButton;
    pub use crate::components::sidebar::SidebarMenuItem as MenuItem;
    pub use crate::components::sidebar::SidebarMenuSkeleton as MenuSkeleton;
    pub use crate::components::sidebar::SidebarMenuSub as MenuSub;
    pub use crate::components::sidebar::SidebarMenuSubButton as MenuSubButton;
    pub use crate::components::sidebar::SidebarMenuSubItem as MenuSubItem;
    pub use crate::components::sidebar::SidebarProvider as Provider;
    pub use crate::components::sidebar::SidebarRail as Rail;
    pub use crate::components::sidebar::SidebarSeparator as Separator;
    pub use crate::components::sidebar::SidebarTrigger as Trigger;
    pub use crate::components::sidebar::*;
}

#[allow(non_snake_case)]
pub mod Slider {
    pub use crate::components::slider::RangeSlider as Range;
    pub use crate::components::slider::Slider as Root;
    pub use crate::components::slider::*;
}

#[allow(non_snake_case)]
pub mod StatusBar {
    pub use crate::components::status_bar::StatusBar as Root;
    pub use crate::components::status_bar::StatusBarItem as Item;
    pub use crate::components::status_bar::StatusBarSection as Section;
    pub use crate::components::status_bar::StatusBarSeparator as Separator;
    pub use crate::components::status_bar::*;
}

#[allow(non_snake_case)]
pub mod Stepper {
    pub use crate::components::stepper::Stepper as Root;
    pub use crate::components::stepper::StepperDescription as Description;
    pub use crate::components::stepper::StepperIndicator as Indicator;
    pub use crate::components::stepper::StepperItem as Item;
    pub use crate::components::stepper::StepperSeparator as Separator;
    pub use crate::components::stepper::StepperTitle as Title;
    pub use crate::components::stepper::StepperTrigger as Trigger;
    pub use crate::components::stepper::*;
}

#[allow(non_snake_case)]
pub mod Tabs {
    pub use crate::components::tabs::TabActions as Actions;
    pub use crate::components::tabs::TabContent as Content;
    pub use crate::components::tabs::TabGroup as Group;
    pub use crate::components::tabs::TabList as List;
    pub use crate::components::tabs::TabTrigger as Trigger;
    pub use crate::components::tabs::Tabs as Root;
    pub use crate::components::tabs::*;
}

#[allow(non_snake_case)]
pub mod TagGroup {
    pub use crate::components::tag_group::Tag as Item;
    pub use crate::components::tag_group::TagGroup as Root;
    pub use crate::components::tag_group::TagGroupEmpty as Empty;
    pub use crate::components::tag_group::TagGroupLabel as Label;
    pub use crate::components::tag_group::TagGroupMulti as Multi;
    pub use crate::components::tag_group::TagList as List;
    pub use crate::components::tag_group::*;
}

#[allow(non_snake_case)]
pub mod TextView {
    pub use crate::components::text_view::TextView as Root;
    pub use crate::components::text_view::TextViewCodeBlock as CodeBlock;
    pub use crate::components::text_view::TextViewContent as Content;
    pub use crate::components::text_view::*;
}

#[allow(non_snake_case)]
pub mod Theme {
    pub use crate::components::theme::ThemeProvider as Provider;
    pub use crate::components::theme::ThemeToggle as Toggle;
    pub use crate::components::theme::*;
}

#[allow(non_snake_case)]
pub mod TimeField {
    pub use crate::components::time_field::TimeField as Root;
    pub use crate::components::time_field::TimeFieldPeriod as Period;
    pub use crate::components::time_field::TimeFieldSegment as Segment;
    pub use crate::components::time_field::TimeFieldSeparator as Separator;
    pub use crate::components::time_field::*;
}

#[allow(non_snake_case)]
pub mod ToggleGroup {
    pub use crate::components::toggle_group::ToggleGroup as Root;
    pub use crate::components::toggle_group::ToggleItem as Item;
    pub use crate::components::toggle_group::*;
}

#[allow(non_snake_case)]
pub mod Toolbar {
    pub use crate::components::toolbar::Toolbar as Root;
    pub use crate::components::toolbar::ToolbarButton as Button;
    pub use crate::components::toolbar::ToolbarGroup as Group;
    pub use crate::components::toolbar::ToolbarSeparator as Separator;
    pub use crate::components::toolbar::*;
}

#[allow(non_snake_case)]
pub mod Tooltip {
    pub use crate::components::tooltip::Tooltip as Root;
    pub use crate::components::tooltip::TooltipContent as Content;
    pub use crate::components::tooltip::TooltipTrigger as Trigger;
    pub use crate::components::tooltip::*;
}

#[allow(non_snake_case)]
pub mod WorldMap {
    pub use crate::components::world_map::WorldMap as Root;
    pub use crate::components::world_map::WorldMapCanvas as Canvas;
    pub use crate::components::world_map::WorldMapHeader as Header;
    pub use crate::components::world_map::WorldMapLegend as Legend;
    pub use crate::components::world_map::WorldMapTitle as Title;
    pub use crate::components::world_map::WorldMapTooltip as Tooltip;
    pub use crate::components::world_map::*;
}

#[allow(non_snake_case)]
pub mod TreeView {
    pub use crate::components::tree_view::TreeView as Root;
    pub use crate::components::tree_view::TreeViewContent as Content;
    pub use crate::components::tree_view::TreeViewIndicator as Indicator;
    pub use crate::components::tree_view::TreeViewItem as Item;
    pub use crate::components::tree_view::TreeViewTrigger as Trigger;
    pub use crate::components::tree_view::*;
}

#[allow(non_snake_case)]
pub mod SearchField {
    pub use crate::components::search_field::SearchField as Root;
    pub use crate::components::search_field::SearchFieldClear as Clear;
    pub use crate::components::search_field::SearchFieldControl as Control;
    pub use crate::components::search_field::SearchFieldDropdown as Dropdown;
    pub use crate::components::search_field::SearchFieldEmpty as Empty;
    pub use crate::components::search_field::SearchFieldGroup as Group;
    pub use crate::components::search_field::SearchFieldGroupLabel as GroupLabel;
    pub use crate::components::search_field::SearchFieldInput as Input;
    pub use crate::components::search_field::SearchFieldOption as Option;
    pub use crate::components::search_field::SearchFieldScope as Scope;
    pub use crate::components::search_field::SearchFieldScopeCombobox as ScopeCombobox;
    pub use crate::components::search_field::SearchFieldSpinner as Spinner;
    pub use crate::components::search_field::*;
}

#[allow(non_snake_case)]
pub mod QrCode {
    pub use crate::components::qr_code::QrCode as Root;
    pub use crate::components::qr_code::QrCodeActions as Actions;
    pub use crate::components::qr_code::QrCodeBarcode as Barcode;
    pub use crate::components::qr_code::QrCodeCaption as Caption;
    pub use crate::components::qr_code::QrCodeFrame as Frame;
    pub use crate::components::qr_code::QrCodeOverlay as Overlay;
    pub use crate::components::qr_code::QrCodeSecretKey as SecretKey;
    pub use crate::components::qr_code::QrCodeStatusOverlay as StatusOverlay;
    pub use crate::components::qr_code::QrCodeTimer as Timer;
    pub use crate::components::qr_code::*;
}

#[allow(non_snake_case)]
pub mod AudioPlayer {
    pub use crate::components::audio_player::AudioPlayer as Root;
    pub use crate::components::audio_player::*;
}

#[allow(non_snake_case)]
pub mod Markdown {
    pub use crate::components::markdown::Markdown as Root;
    pub use crate::components::markdown::*;
}

#[allow(non_snake_case)]
pub mod PdfViewer {
    pub use crate::components::pdf_viewer::PdfViewer as Root;
    pub use crate::components::pdf_viewer::*;
}

#[allow(non_snake_case)]
pub mod Sound {
    pub use crate::components::sound::SoundProfilePicker as ProfilePicker;
    pub use crate::components::sound::SoundProvider as Provider;
    pub use crate::components::sound::SoundRegion as Region;
    pub use crate::components::sound::SoundToggle as Toggle;
    pub use crate::components::sound::*;
}

#[allow(non_snake_case)]
pub mod VideoPlayer {
    pub use crate::components::video_player::VideoPlayer as Root;
    pub use crate::components::video_player::*;
}

#[allow(non_snake_case)]
pub mod VirtualList {
    pub use crate::components::virtual_list::VirtualList as Root;
    pub use crate::components::virtual_list::*;
}

#[allow(non_snake_case)]
pub mod ScrollArea {
    pub use crate::components::scroll_area::ScrollArea as Root;
    pub use crate::components::scroll_area::*;
}

#[allow(non_snake_case)]
pub mod Separator {
    pub use crate::components::separator::Separator as Root;
    pub use crate::components::separator::*;
}

#[allow(non_snake_case)]
pub mod Skeleton {
    pub use crate::components::skeleton::Skeleton as Root;
    pub use crate::components::skeleton::SkeletonCard as Card;
    pub use crate::components::skeleton::SkeletonText as Text;
    pub use crate::components::skeleton::*;
}

#[allow(non_snake_case)]
pub mod Spinner {
    pub use crate::components::spinner::Spinner as Root;
    pub use crate::components::spinner::*;
}

#[allow(non_snake_case)]
pub mod Switch {
    pub use crate::components::switch::Switch as Root;
    pub use crate::components::switch::*;
}

#[allow(non_snake_case)]
pub mod Textarea {
    pub use crate::components::textarea::Textarea as Root;
    pub use crate::components::textarea::*;
}

#[allow(non_snake_case)]
pub mod Toast {
    pub use crate::components::toast::ToastProvider as Provider;
    pub use crate::components::toast::*;
}

#[allow(non_snake_case)]
pub mod Toggle {
    pub use crate::components::toggle::Toggle as Root;
    pub use crate::components::toggle::*;
}
