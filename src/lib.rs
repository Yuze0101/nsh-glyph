//! Glyph-drawn, dot-pixel and ASCII-art components for [NSH](https://nsh.dev).
//!
//! The crate is one Rust `nshm`: Rust apps call its constructors and TSX
//! apps import the same components after installing the package.
//!
//! ```ignore
//! use nsh_glyph as ui;
//!
//! #[component]
//! fn Toolbar() -> impl IntoElement {
//!     view()
//!         .flex_row()
//!         .gap_3()
//!         .child(ui::button("Run").on_press(|| run()))
//!         .child(ui::button("Stop").outline().destructive())
//! }
//! ```

mod cn;
pub mod theme;
mod ui;

pub use nsh_base::plot::Curve;
pub use nsh_base::{SelectItem, SliderValue};
pub use ui::actions::*;
pub use ui::agent::*;
pub use ui::alert::{
    Alert, AlertAction, AlertActionElement, AlertActionProps, AlertDescription,
    AlertDescriptionElement, AlertDescriptionProps, AlertElement, AlertProps, AlertTitle,
    AlertTitleElement, AlertTitleProps, AlertTone,
};
pub use ui::badge::{Badge, BadgeElement, BadgeProps, BadgeVariant};
pub use ui::button::{Button, ButtonElement, ButtonEvent, ButtonProps, ButtonSize, ButtonVariant};
pub use ui::calendar::*;
pub use ui::chat::core::*;
pub use ui::chat::thread::*;
pub use ui::checkbox::{Checkbox, CheckboxElement, CheckboxEvent, CheckboxProps};
pub use ui::data_viz::*;
pub use ui::display::*;
pub use ui::document::*;
pub use ui::drag_drop::*;
pub use ui::emoji_picker::*;
pub use ui::forms_ext::*;
pub use ui::foundation::*;
pub use ui::frame::{
    AsciiFrame, AsciiFrameElement, AsciiFrameProps, AsciiFrameStyle, AsciiFrameTone,
};
pub use ui::input::{Input, InputAutoFill, InputElement, InputEvent, InputProps};
pub use ui::kbd::{Kbd, KbdElement, KbdGroup, KbdGroupElement, KbdGroupProps, KbdProps};
pub use ui::layout_adv::*;
pub use ui::menus::context_menu::ContextMenuEvent;
pub use ui::menus::*;
pub use ui::navigation::*;
pub use ui::overlays::modal::*;
pub use ui::overlays::popup::*;
pub use ui::progress::{
    AsciiMeter, AsciiMeterElement, AsciiMeterProps, BudgetState, MeterStyle, Progress,
    ProgressElement, ProgressProps,
};
pub use ui::recipes::*;
pub use ui::separator::{Separator, SeparatorElement, SeparatorOrientation, SeparatorProps};
pub use ui::status::{StatusLine, StatusLineElement, StatusLineProps, StatusTone};
pub use ui::workspace::*;

use nsh_core::prelude::*;

/// A button with a visible label.
pub fn button(label: impl Into<SharedString>) -> ButtonElement {
    ui::button::button().label(Some(label.into()))
}

/// A button showing only an icon, 36 points square.
pub fn icon_button(icon: impl Into<SharedString>, label: impl Into<SharedString>) -> ButtonElement {
    ui::button::button()
        .icon(Some(icon.into()))
        .size(ButtonSize::Icon)
        .accessibility_label(Some(label.into()))
}

/// A compact status label.
pub fn badge(label: impl Into<SharedString>) -> BadgeElement {
    ui::badge::badge().label(Some(label.into()))
}

/// A frame with a terminal-style header.
pub fn ascii_frame(title: impl Into<SharedString>) -> AsciiFrameElement {
    ui::frame::ascii_frame().title(Some(title.into()))
}

/// An alert with a title.
pub fn alert(title: impl Into<SharedString>) -> AlertElement {
    ui::alert::alert().title(Some(title.into()))
}

/// The title row inside an [`Alert`].
pub fn alert_title() -> AlertTitleElement {
    ui::alert::alert_title()
}

/// Supporting text inside an [`Alert`].
pub fn alert_description() -> AlertDescriptionElement {
    ui::alert::alert_description()
}

/// The structured action area at the bottom of an [`Alert`].
pub fn alert_action() -> AlertActionElement {
    ui::alert::alert_action()
}

/// A key cap.
pub fn kbd(label: impl Into<SharedString>) -> KbdElement {
    ui::kbd::kbd().label(Some(label.into()))
}

/// A progress bar.
pub fn progress(value: f32) -> ProgressElement {
    ui::progress::progress().value(value)
}

/// A text progress meter.
pub fn ascii_meter(value: f32) -> AsciiMeterElement {
    ui::progress::ascii_meter().value(value)
}

/// A status row.
pub fn status_line(
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
) -> StatusLineElement {
    ui::status::status_line()
        .label(Some(label.into()))
        .value(Some(value.into()))
}

/// Registers the components exported to TSX as `nsh-glyph`.
///
/// Each component is a statement of its own, so `#[native_module]` splits the
/// set into parts and a web build links only the components the app imports.
#[native_module("nsh-glyph")]
#[allow(
    clippy::too_many_lines,
    reason = "the set, one statement per component"
)]
fn native(registry: &mut Registry) {
    registry.register::<crate::ui::button::Button>();
    registry.register::<crate::ui::agent::attachment_strip::AttachmentStrip>();
    registry.register::<crate::ui::agent::hint_note::HintNote>();
    registry.register::<crate::ui::agent::history_search_popover::HistorySearchPopover>();
    registry.register::<crate::ui::agent::voice_button::VoiceButton>();
    registry.register::<crate::ui::agent::checks_list::ChecksList>();
    registry.register::<crate::ui::agent::layout_switcher::LayoutSwitcher>();
    registry.register::<crate::ui::agent::shortcut_recorder::ShortcutRecorder>();
    registry.register::<crate::ui::agent::density_switch::DensitySwitch>();
    registry.register::<crate::ui::agent::browser_bar::BrowserBar>();
    registry.register::<crate::ui::agent::annotated_screenshot::AnnotatedScreenshot>();
    registry.register::<crate::ui::agent::paste_chip::PasteChip>();
    registry.register::<crate::ui::agent::image_attachment_card::ImageAttachmentCard>();
    registry.register::<crate::ui::agent::draft_chip::DraftChip>();
    registry.register::<crate::ui::agent::step_group::StepGroup>();
    registry.register::<crate::ui::agent::key_value_list::KeyValueList>();
    registry.register::<crate::ui::agent::comment_thread::CommentThread>();
    registry.register::<crate::ui::agent::change_summary::ChangeSummary>();
    registry.register::<crate::ui::agent::filter_bar::FilterBar>();
    registry.register::<crate::ui::agent::view_toolbar::ViewToolbar>();
    registry.register::<crate::ui::agent::find_bar::FindBar>();
    registry.register::<crate::ui::agent::anchor_rail::AnchorRail>();
    registry.register::<crate::ui::agent::settings_list::SettingsList>();
    registry.register::<crate::ui::agent::theme_swatches::ThemeSwatches>();
    registry.register::<crate::ui::agent::permission_card::PermissionCard>();
    registry.register::<crate::ui::agent::command_meta::CommandMeta>();
    registry.register::<crate::ui::agent::checklist::Checklist>();
    registry.register::<crate::ui::agent::decision_card::DecisionCard>();
    registry.register::<crate::ui::agent::elapsed_timer::ElapsedTimer>();
    registry.register::<crate::ui::agent::error_state::ErrorState>();
    registry.register::<crate::ui::agent::list_picker::ListPicker>();
    registry.register::<crate::ui::agent::notice_banner::NoticeBanner>();
    registry.register::<crate::ui::agent::question_form::QuestionForm>();
    registry.register::<crate::ui::agent::queue_list::QueueList>();
    registry.register::<crate::ui::agent::reconnect_bar::ReconnectBar>();
    registry.register::<crate::ui::agent::ref_chip::RefChip>();
    registry.register::<crate::ui::agent::review_file_list::ReviewFileList>();
    registry.register::<crate::ui::agent::secret_field::SecretField>();
    registry.register::<crate::ui::agent::shimmer_label::ShimmerLabel>();
    registry.register::<crate::ui::actions::button_group::ButtonGroup>();
    registry.register::<crate::ui::actions::button_group::ButtonGroupText>();
    registry.register::<crate::ui::actions::button_group::ButtonGroupSeparator>();
    registry.register::<crate::ui::actions::toggle_group::ToggleGroup>();
    registry.register::<crate::ui::actions::toggle_group::ToggleGroupItem>();
    registry.register::<crate::ui::calendar::date_picker::DatePicker>();
    registry.register::<crate::ui::calendar::view::Calendar>();
    registry.register::<crate::ui::chat::core::attachment::Attachment>();
    registry.register::<crate::ui::chat::core::attachment::AttachmentMedia>();
    registry.register::<crate::ui::chat::core::attachment::AttachmentContent>();
    registry.register::<crate::ui::chat::core::attachment::AttachmentTitle>();
    registry.register::<crate::ui::chat::core::attachment::AttachmentDescription>();
    registry.register::<crate::ui::chat::core::attachment::AttachmentActions>();
    registry.register::<crate::ui::chat::core::attachment::AttachmentAction>();
    registry.register::<crate::ui::chat::core::attachment::AttachmentTrigger>();
    registry.register::<crate::ui::chat::core::attachment::AttachmentGroup>();
    registry.register::<crate::ui::chat::core::direction::Direction>();
    registry.register::<crate::ui::chat::core::direction::DirectionProvider>();
    registry.register::<crate::ui::chat::core::marker::Marker>();
    registry.register::<crate::ui::chat::core::marker::MarkerContent>();
    registry.register::<crate::ui::chat::core::marker::MarkerIcon>();
    registry.register::<crate::ui::chat::core::trace::Trace>();
    registry.register::<crate::ui::chat::core::trace::TraceLine>();
    registry.register::<crate::ui::chat::core::trace::TraceIcon>();
    registry.register::<crate::ui::chat::core::trace::TraceTitle>();
    registry.register::<crate::ui::chat::core::trace::TraceDescription>();
    registry.register::<crate::ui::chat::core::trace::TraceCollapsible>();
    registry.register::<crate::ui::chat::core::trace::TraceCollapsibleTrigger>();
    registry.register::<crate::ui::chat::core::trace::TraceCollapsibleContent>();
    registry.register::<crate::ui::chat::core::tool_call::ToolCall>();
    registry.register::<crate::ui::chat::core::tool_call::ToolCallHeader>();
    registry.register::<crate::ui::chat::core::tool_call::ToolCallCommand>();
    registry.register::<crate::ui::chat::core::tool_call::ToolCallChanges>();
    registry.register::<crate::ui::chat::core::tool_call::ToolCallFile>();
    registry.register::<crate::ui::chat::core::tool_call::ToolCallOutput>();
    registry.register::<crate::ui::chat::thread::bubble::Bubble>();
    registry.register::<crate::ui::chat::thread::bubble::BubbleContent>();
    registry.register::<crate::ui::chat::thread::bubble::BubbleGroup>();
    registry.register::<crate::ui::chat::thread::bubble::BubbleReactions>();
    registry.register::<crate::ui::chat::thread::message::Message>();
    registry.register::<crate::ui::chat::thread::message::MessageAvatar>();
    registry.register::<crate::ui::chat::thread::message::MessageContent>();
    registry.register::<crate::ui::chat::thread::message::MessageHeader>();
    registry.register::<crate::ui::chat::thread::message::MessageFooter>();
    registry.register::<crate::ui::chat::thread::message::MessageGroup>();
    registry.register::<crate::ui::chat::thread::message_scroller::MessageScroller>();
    registry.register::<crate::ui::chat::thread::message_scroller::MessageScrollerProvider>();
    registry.register::<crate::ui::chat::thread::message_scroller::MessageScrollerViewport>();
    registry.register::<crate::ui::chat::thread::message_scroller::MessageScrollerContent>();
    registry.register::<crate::ui::chat::thread::message_scroller::MessageScrollerItem>();
    registry.register::<crate::ui::chat::thread::message_scroller::MessageScrollerButton>();
    registry.register::<crate::ui::data_viz::chart::Chart>();
    registry.register::<crate::ui::data_viz::chart::ChartContainer>();
    registry.register::<crate::ui::data_viz::chart::ChartArea>();
    registry.register::<crate::ui::data_viz::chart::ChartBar>();
    registry.register::<crate::ui::data_viz::chart::ChartLegend>();
    registry.register::<crate::ui::data_viz::chart::ChartLegendContent>();
    registry.register::<crate::ui::data_viz::chart::ChartLine>();
    registry.register::<crate::ui::data_viz::chart::ChartTooltip>();
    registry.register::<crate::ui::data_viz::chart::ChartTooltipContent>();
    registry.register::<crate::ui::data_viz::chart::Sparkline>();
    registry.register::<crate::ui::data_viz::data_table::DataTable>();
    registry.register::<crate::ui::data_viz::plot::native::Plot>();
    registry.register::<crate::ui::data_viz::plot::native::PlotAppearScope>();
    registry.register::<crate::ui::data_viz::plot::native::Line>();
    registry.register::<crate::ui::data_viz::plot::native::Area>();
    registry.register::<crate::ui::data_viz::plot::native::Bar>();
    registry.register::<crate::ui::data_viz::plot::native::Rule>();
    registry.register::<crate::ui::data_viz::plot::native::Dot>();
    registry.register::<crate::ui::data_viz::plot::native::Cell>();
    registry.register::<crate::ui::data_viz::plot::native::Grid>();
    registry.register::<crate::ui::data_viz::plot::native::PlotAxis>();
    registry.register::<crate::ui::data_viz::plot::native::PlotLabel>();
    registry.register::<crate::ui::data_viz::plot::native::Pie>();
    registry.register::<crate::ui::data_viz::plot::native::Arc>();
    registry.register::<crate::ui::data_viz::plot::native::RadialLine>();
    registry.register::<crate::ui::data_viz::plot::native::RadialGrid>();
    registry.register::<crate::ui::data_viz::plot::native::Sankey>();
    registry.register::<crate::ui::data_viz::plot::native::Treemap>();
    registry.register::<crate::ui::data_viz::recipes::WaterfallChart>();
    registry.register::<crate::ui::data_viz::recipes::FunnelChart>();
    registry.register::<crate::ui::data_viz::recipes::CandlestickChart>();
    registry.register::<crate::ui::data_viz::recipes::HeatmapChart>();
    registry.register::<crate::ui::data_viz::recipes::RadarChart>();
    registry.register::<crate::ui::data_viz::tree::Tree>();
    registry.register::<crate::ui::display::aspect_ratio::AspectRatio>();
    registry.register::<crate::ui::display::avatar::Avatar>();
    registry.register::<crate::ui::display::avatar::AvatarBadge>();
    registry.register::<crate::ui::display::avatar::AvatarGroup>();
    registry.register::<crate::ui::display::avatar::AvatarGroupCount>();
    registry.register::<crate::ui::drag_drop::surface::DragDrop>();
    registry.register::<crate::ui::drag_drop::sortable_list::SortableList>();
    registry.register::<crate::ui::display::card::Card>();
    registry.register::<crate::ui::display::card::CardHeader>();
    registry.register::<crate::ui::display::card::CardTitle>();
    registry.register::<crate::ui::display::card::CardDescription>();
    registry.register::<crate::ui::display::card::CardAction>();
    registry.register::<crate::ui::display::card::CardContent>();
    registry.register::<crate::ui::display::card::CardFooter>();
    registry.register::<crate::ui::display::empty::Empty>();
    registry.register::<crate::ui::display::empty::EmptyHeader>();
    registry.register::<crate::ui::display::empty::EmptyMedia>();
    registry.register::<crate::ui::display::empty::EmptyTitle>();
    registry.register::<crate::ui::display::empty::EmptyDescription>();
    registry.register::<crate::ui::display::empty::EmptyContent>();
    registry.register::<crate::ui::display::item::ItemGroup>();
    registry.register::<crate::ui::display::item::Item>();
    registry.register::<crate::ui::display::item::ItemMedia>();
    registry.register::<crate::ui::display::item::ItemContent>();
    registry.register::<crate::ui::display::item::ItemTitle>();
    registry.register::<crate::ui::display::item::ItemDescription>();
    registry.register::<crate::ui::display::item::ItemActions>();
    registry.register::<crate::ui::display::item::ItemSeparator>();
    registry.register::<crate::ui::display::item::ItemHeader>();
    registry.register::<crate::ui::display::item::ItemFooter>();
    registry.register::<crate::ui::display::label::Label>();
    registry.register::<crate::ui::display::pagination::Pagination>();
    registry.register::<crate::ui::display::pagination::PaginationContent>();
    registry.register::<crate::ui::display::pagination::PaginationItem>();
    registry.register::<crate::ui::display::pagination::PaginationLink>();
    registry.register::<crate::ui::display::pagination::PaginationPrevious>();
    registry.register::<crate::ui::display::pagination::PaginationNext>();
    registry.register::<crate::ui::display::pagination::PaginationEllipsis>();
    registry.register::<crate::ui::display::refresh_indicator::RefreshIndicator>();
    registry.register::<crate::ui::display::skeleton::Skeleton>();
    registry.register::<crate::ui::display::spinner::Spinner>();
    registry.register::<crate::ui::display::stat::Stat>();
    registry.register::<crate::ui::display::stat::StatGroup>();
    registry.register::<crate::ui::display::table::Table>();
    registry.register::<crate::ui::display::table::TableHeader>();
    registry.register::<crate::ui::display::table::TableBody>();
    registry.register::<crate::ui::display::table::TableFooter>();
    registry.register::<crate::ui::display::table::TableRow>();
    registry.register::<crate::ui::display::table::TableHead>();
    registry.register::<crate::ui::display::table::TableCell>();
    registry.register::<crate::ui::display::table::TableCaption>();
    registry.register::<crate::ui::document::code_block::CodeBlockView>();
    registry.register::<crate::ui::document::code_block::CodeBlockHeader>();
    registry.register::<crate::ui::document::code_block::CodeBlockTitle>();
    registry.register::<crate::ui::document::code_block::CodeBlockActions>();
    registry.register::<crate::ui::document::code_block::CodeBlockCopyButton>();
    registry.register::<crate::ui::document::code_block::CodeBlockContent>();
    registry.register::<crate::ui::document::code_block::CodeBlockLine>();
    registry.register::<crate::ui::document::code_block::CodeBlockFooter>();
    registry.register::<crate::ui::document::code_text::CodeText>();
    registry.register::<crate::ui::document::diff_view::DiffView>();
    registry.register::<crate::ui::document::editor::native::Editor>();
    registry.register::<crate::ui::document::rich_editor::native::RichEditor>();
    registry.register::<crate::ui::document::text_view::native::TextView>();
    registry.register::<crate::ui::emoji_picker::native::EmojiPicker>();
    registry.register::<crate::ui::forms_ext::color_picker::ColorPicker>();
    registry.register::<crate::ui::forms_ext::color_picker::native::ColorArea>();
    registry.register::<crate::ui::forms_ext::color_picker::native::ColorSlider>();
    registry.register::<crate::ui::forms_ext::color_picker::native::ColorField>();
    registry.register::<crate::ui::forms_ext::color_picker::native::ColorSwatch>();
    registry.register::<crate::ui::forms_ext::color_picker::native::ColorEyeDropper>();
    registry.register::<crate::ui::forms_ext::composer::Composer>();
    registry.register::<crate::ui::forms_ext::field::Field>();
    registry.register::<crate::ui::forms_ext::field::FieldSet>();
    registry.register::<crate::ui::forms_ext::field::FieldLegend>();
    registry.register::<crate::ui::forms_ext::field::FieldGroup>();
    registry.register::<crate::ui::forms_ext::field::FieldContent>();
    registry.register::<crate::ui::forms_ext::field::FieldLabel>();
    registry.register::<crate::ui::forms_ext::field::FieldTitle>();
    registry.register::<crate::ui::forms_ext::field::FieldDescription>();
    registry.register::<crate::ui::forms_ext::field::FieldError>();
    registry.register::<crate::ui::forms_ext::field::FieldSeparator>();
    registry.register::<crate::ui::forms_ext::input_group::InputGroup>();
    registry.register::<crate::ui::forms_ext::input_group::InputGroupAddon>();
    registry.register::<crate::ui::forms_ext::input_group::InputGroupText>();
    registry.register::<crate::ui::forms_ext::input_group::InputGroupButton>();
    registry.register::<crate::ui::forms_ext::input_group::InputGroupInput>();
    registry.register::<crate::ui::forms_ext::input_group::InputGroupTextarea>();
    registry.register::<crate::ui::forms_ext::input_otp::InputOtp>();
    registry.register::<crate::ui::forms_ext::native_select::NativeSelect>();
    registry.register::<crate::ui::forms_ext::number_input::NumberInput>();
    registry.register::<crate::ui::forms_ext::radio::RadioGroup>();
    registry.register::<crate::ui::forms_ext::radio::Radio>();
    registry.register::<crate::ui::forms_ext::radio::RadioGroupItem>();
    registry.register::<crate::ui::forms_ext::slider::Slider>();
    registry.register::<crate::ui::forms_ext::switch::Switch>();
    registry.register::<crate::ui::forms_ext::textarea::Textarea>();
    registry.register::<crate::ui::forms_ext::time_field::TimeField>();
    registry.register::<crate::ui::forms_ext::toggle::Toggle>();
    registry.register::<crate::ui::badge::Badge>();
    registry.register::<crate::ui::checkbox::Checkbox>();
    registry.register::<crate::ui::alert::Alert>();
    registry.register::<crate::ui::alert::AlertTitle>();
    registry.register::<crate::ui::alert::AlertDescription>();
    registry.register::<crate::ui::alert::AlertAction>();
    registry.register::<crate::ui::frame::AsciiFrame>();
    registry.register::<crate::ui::foundation::ascii_rule::AsciiRule>();
    registry.register::<crate::ui::foundation::cursor::Cursor>();
    registry.register::<crate::ui::foundation::dither_surface::DitherSurface>();
    registry.register::<crate::ui::foundation::dot_digits::DotDigits>();
    registry.register::<crate::ui::foundation::dot_matrix::DotMatrix>();
    registry.register::<crate::ui::foundation::file_icon::FileIcon>();
    registry.register::<crate::ui::foundation::pixel_grid::PixelGrid>();
    registry.register::<crate::ui::foundation::pixel_icon::PixelIcon>();
    registry.register::<crate::ui::foundation::pixel_motion::PixelMotion>();
    registry.register::<crate::ui::input::Input>();
    registry.register::<crate::ui::kbd::Kbd>();
    registry.register::<crate::ui::kbd::KbdGroup>();
    registry.register::<crate::ui::layout_adv::carousel::Carousel>();
    registry.register::<crate::ui::layout_adv::carousel::CarouselContent>();
    registry.register::<crate::ui::layout_adv::carousel::CarouselItem>();
    registry.register::<crate::ui::layout_adv::carousel::CarouselPrevious>();
    registry.register::<crate::ui::layout_adv::carousel::CarouselNext>();
    registry.register::<crate::ui::layout_adv::carousel::CarouselPagination>();
    registry.register::<crate::ui::layout_adv::carousel::CarouselPaginationItem>();
    registry.register::<crate::ui::layout_adv::resizable::ResizablePanelGroup>();
    registry.register::<crate::ui::layout_adv::resizable::ResizablePanel>();
    registry.register::<crate::ui::layout_adv::resizable::ResizableHandle>();
    registry.register::<crate::ui::layout_adv::scroll_area::ScrollArea>();
    registry.register::<crate::ui::layout_adv::scrollbar::Scrollbar>();
    registry.register::<crate::ui::layout_adv::scrollbar::ScrollBar>();
    registry.register::<crate::ui::layout_adv::sidebar::Sidebar>();
    registry.register::<crate::ui::layout_adv::sidebar::SidebarHeader>();
    registry.register::<crate::ui::layout_adv::sidebar::SidebarContent>();
    registry.register::<crate::ui::layout_adv::sidebar::SidebarGroup>();
    registry.register::<crate::ui::layout_adv::sidebar::SidebarGroupLabel>();
    registry.register::<crate::ui::layout_adv::sidebar::SidebarMenu>();
    registry.register::<crate::ui::layout_adv::sidebar::SidebarMenuItem>();
    registry.register::<crate::ui::layout_adv::sidebar::SidebarMenuButton>();
    registry.register::<crate::ui::layout_adv::sidebar::SidebarFooter>();
    registry.register::<crate::ui::layout_adv::sidebar::SidebarGroupContent>();
    registry.register::<crate::ui::layout_adv::sidebar::SidebarSeparator>();
    registry.register::<crate::ui::layout_adv::sidebar::SidebarInset>();
    registry.register::<crate::ui::layout_adv::sidebar::SidebarProvider>();
    registry.register::<crate::ui::layout_adv::sidebar::SidebarTrigger>();
    registry.register::<crate::ui::layout_adv::split_view::SplitView>();
    registry.register::<crate::ui::menus::application_menu_bar::ApplicationMenuBar>();
    registry.register::<crate::ui::menus::combobox::Combobox>();
    registry.register::<crate::ui::menus::combobox::ComboboxTrigger>();
    registry.register::<crate::ui::menus::combobox::ComboboxChips>();
    registry.register::<crate::ui::menus::combobox::ComboboxChip>();
    registry.register::<crate::ui::menus::combobox::ComboboxContent>();
    registry.register::<crate::ui::menus::combobox::ComboboxItem>();
    registry.register::<crate::ui::menus::combobox::ComboboxGroup>();
    registry.register::<crate::ui::menus::combobox::ComboboxLabel>();
    registry.register::<crate::ui::menus::combobox::ComboboxEmpty>();
    registry.register::<crate::ui::menus::combobox::ComboboxOption>();
    registry.register::<crate::ui::menus::combobox::ComboboxGroupLabel>();
    registry.register::<crate::ui::menus::command::Command>();
    registry.register::<crate::ui::menus::command::CommandRow>();
    registry.register::<crate::ui::menus::command::CommandHeading>();
    registry.register::<crate::ui::menus::command::CommandEmpty>();
    registry.register::<crate::ui::menus::command::CommandShortcut>();
    registry.register::<crate::ui::menus::command::CommandSeparator>();
    registry.register::<crate::ui::menus::context_menu::ContextMenu>();
    registry.register::<crate::ui::menus::context_menu::ContextMenuSub>();
    registry.register::<crate::ui::menus::context_menu::ContextMenuTrigger>();
    registry.register::<crate::ui::menus::context_menu::ContextMenuItem>();
    registry.register::<crate::ui::menus::context_menu::ContextMenuCheckboxItem>();
    registry.register::<crate::ui::menus::context_menu::ContextMenuRadioItem>();
    registry.register::<crate::ui::menus::context_menu::ContextMenuLabel>();
    registry.register::<crate::ui::menus::context_menu::ContextMenuSeparator>();
    registry.register::<crate::ui::menus::context_menu::ContextMenuShortcut>();
    registry.register::<crate::ui::menus::dropdown_menu::DropdownMenu>();
    registry.register::<crate::ui::menus::dropdown_menu::DropdownMenuSub>();
    registry.register::<crate::ui::menus::dropdown_menu::DropdownMenuTrigger>();
    registry.register::<crate::ui::menus::dropdown_menu::DropdownMenuItem>();
    registry.register::<crate::ui::menus::dropdown_menu::DropdownMenuCheckboxItem>();
    registry.register::<crate::ui::menus::dropdown_menu::DropdownMenuRadioItem>();
    registry.register::<crate::ui::menus::dropdown_menu::DropdownMenuLabel>();
    registry.register::<crate::ui::menus::dropdown_menu::DropdownMenuSeparator>();
    registry.register::<crate::ui::menus::dropdown_menu::DropdownMenuShortcut>();
    registry.register::<crate::ui::menus::dropdown_menu::DropdownMenuGroup>();
    registry.register::<crate::ui::menus::dropdown_menu::DropdownMenuContent>();
    registry.register::<crate::ui::menus::menu_button::MenuButton>();
    registry.register::<crate::ui::menus::menubar::Menubar>();
    registry.register::<crate::ui::menus::menubar::MenubarSub>();
    registry.register::<crate::ui::menus::menubar::MenubarMenu>();
    registry.register::<crate::ui::menus::menubar::MenubarItem>();
    registry.register::<crate::ui::menus::menubar::MenubarCheckboxItem>();
    registry.register::<crate::ui::menus::menubar::MenubarRadioItem>();
    registry.register::<crate::ui::menus::menubar::MenubarLabel>();
    registry.register::<crate::ui::menus::menubar::MenubarSeparator>();
    registry.register::<crate::ui::menus::menubar::MenubarShortcut>();
    registry.register::<crate::ui::menus::navigation_menu::NavigationMenu>();
    registry.register::<crate::ui::menus::navigation_menu::NavigationMenuList>();
    registry.register::<crate::ui::menus::navigation_menu::NavigationMenuItem>();
    registry.register::<crate::ui::menus::navigation_menu::NavigationMenuTrigger>();
    registry.register::<crate::ui::menus::navigation_menu::NavigationMenuContent>();
    registry.register::<crate::ui::menus::navigation_menu::NavigationMenuLink>();
    registry.register::<crate::ui::menus::select::Select>();
    registry.register::<crate::ui::menus::select::SelectValue>();
    registry.register::<crate::ui::menus::select::SelectTrigger>();
    registry.register::<crate::ui::menus::select::SelectContent>();
    registry.register::<crate::ui::menus::select::SelectItem>();
    registry.register::<crate::ui::menus::select::SelectGroup>();
    registry.register::<crate::ui::menus::select::SelectLabel>();
    registry.register::<crate::ui::menus::submenu::Submenu>();
    registry.register::<crate::ui::navigation::collapsible::Collapsible>();
    registry.register::<crate::ui::navigation::collapsible::CollapsibleTrigger>();
    registry.register::<crate::ui::navigation::collapsible::CollapsibleContent>();
    registry.register::<crate::ui::navigation::collapsing_header::CollapsingHeader>();
    registry.register::<crate::ui::navigation::collapsing_header::CollapsingHeaderBackdrop>();
    registry.register::<crate::ui::navigation::collapsing_header::CollapsingHeaderBar>();
    registry.register::<crate::ui::navigation::collapsing_header::CollapsingHeaderTitle>();
    registry.register::<crate::ui::navigation::collapsing_header::CollapsingHeaderDescription>();
    registry.register::<crate::ui::navigation::title_bar::TitleBar>();
    registry.register::<crate::ui::navigation::Tabs>();
    registry.register::<crate::ui::navigation::TabsList>();
    registry.register::<crate::ui::navigation::TabsTrigger>();
    registry.register::<crate::ui::navigation::TabsContent>();
    registry.register::<crate::ui::navigation::Accordion>();
    registry.register::<crate::ui::navigation::AccordionItem>();
    registry.register::<crate::ui::navigation::AccordionTrigger>();
    registry.register::<crate::ui::navigation::AccordionContent>();
    registry.register::<crate::ui::navigation::Breadcrumb>();
    registry.register::<crate::ui::navigation::BreadcrumbList>();
    registry.register::<crate::ui::navigation::BreadcrumbItem>();
    registry.register::<crate::ui::navigation::BreadcrumbLink>();
    registry.register::<crate::ui::navigation::BreadcrumbPage>();
    registry.register::<crate::ui::navigation::BreadcrumbSeparator>();
    registry.register::<crate::ui::navigation::BreadcrumbEllipsis>();
    registry.register::<crate::ui::navigation::Stepper>();
    registry.register::<crate::ui::navigation::Toolbar>();
    registry.register::<crate::ui::navigation::ToolbarGroup>();
    registry.register::<crate::ui::navigation::ToolbarSeparator>();
    registry.register::<crate::ui::overlays::modal::Dialog>();
    registry.register::<crate::ui::overlays::modal::DialogTrigger>();
    registry.register::<crate::ui::overlays::modal::DialogContent>();
    registry.register::<crate::ui::overlays::modal::DialogHeader>();
    registry.register::<crate::ui::overlays::modal::DialogFooter>();
    registry.register::<crate::ui::overlays::modal::DialogBody>();
    registry.register::<crate::ui::overlays::modal::DialogTitle>();
    registry.register::<crate::ui::overlays::modal::DialogDescription>();
    registry.register::<crate::ui::overlays::modal::DialogClose>();
    registry.register::<crate::ui::overlays::modal::AlertDialog>();
    registry.register::<crate::ui::overlays::modal::AlertDialogTrigger>();
    registry.register::<crate::ui::overlays::modal::AlertDialogContent>();
    registry.register::<crate::ui::overlays::modal::AlertDialogHeader>();
    registry.register::<crate::ui::overlays::modal::AlertDialogFooter>();
    registry.register::<crate::ui::overlays::modal::AlertDialogTitle>();
    registry.register::<crate::ui::overlays::modal::AlertDialogMedia>();
    registry.register::<crate::ui::overlays::modal::AlertDialogDescription>();
    registry.register::<crate::ui::overlays::modal::AlertDialogAction>();
    registry.register::<crate::ui::overlays::modal::AlertDialogCancel>();
    registry.register::<crate::ui::overlays::modal::Sheet>();
    registry.register::<crate::ui::overlays::modal::SheetTrigger>();
    registry.register::<crate::ui::overlays::modal::SheetContent>();
    registry.register::<crate::ui::overlays::modal::SheetHeader>();
    registry.register::<crate::ui::overlays::modal::SheetFooter>();
    registry.register::<crate::ui::overlays::modal::SheetTitle>();
    registry.register::<crate::ui::overlays::modal::SheetDescription>();
    registry.register::<crate::ui::overlays::modal::SheetClose>();
    registry.register::<crate::ui::overlays::modal::Drawer>();
    registry.register::<crate::ui::overlays::modal::DrawerTrigger>();
    registry.register::<crate::ui::overlays::modal::DrawerContent>();
    registry.register::<crate::ui::overlays::modal::DrawerHeader>();
    registry.register::<crate::ui::overlays::modal::DrawerFooter>();
    registry.register::<crate::ui::overlays::modal::DrawerTitle>();
    registry.register::<crate::ui::overlays::modal::DrawerDescription>();
    registry.register::<crate::ui::overlays::modal::DrawerClose>();
    registry.register::<crate::ui::overlays::popup::hover_card::HoverCard>();
    registry.register::<crate::ui::overlays::popup::hover_card::HoverCardContent>();
    registry.register::<crate::ui::overlays::popup::hover_card::HoverCardHeader>();
    registry.register::<crate::ui::overlays::popup::hover_card::HoverCardTitle>();
    registry.register::<crate::ui::overlays::popup::hover_card::HoverCardDescription>();
    registry.register::<crate::ui::overlays::popup::hover_card::HoverCardFooter>();
    registry.register::<crate::ui::overlays::popup::image_viewer::ImageViewer>();
    registry.register::<crate::ui::overlays::popup::popover::Popover>();
    registry.register::<crate::ui::overlays::popup::popover::PopoverTrigger>();
    registry.register::<crate::ui::overlays::popup::popover::PopoverContent>();
    registry.register::<crate::ui::overlays::popup::popover::PopoverHeader>();
    registry.register::<crate::ui::overlays::popup::popover::PopoverTitle>();
    registry.register::<crate::ui::overlays::popup::popover::PopoverDescription>();
    registry.register::<crate::ui::overlays::popup::popover::PopoverFooter>();
    registry.register::<crate::ui::overlays::popup::toast::Toast>();
    registry.register::<crate::ui::overlays::popup::toast::ToastHost>();
    registry.register::<crate::ui::overlays::popup::toaster::Toaster>();
    registry.module::<crate::ui::overlays::popup::toaster::ToastApi>();
    registry.register::<crate::ui::overlays::popup::tooltip::Tooltip>();
    registry.register::<crate::ui::overlays::popup::tooltip::TooltipContent>();
    registry.register::<crate::ui::progress::Progress>();
    registry.register::<crate::ui::progress::AsciiMeter>();
    registry.register::<crate::ui::recipes::boot_sequence::BootSequence>();
    registry.register::<crate::ui::recipes::log_viewer::LogViewer>();
    registry.register::<crate::ui::recipes::process_table::ProcessTable>();
    registry.register::<crate::ui::recipes::status_dashboard::StatusDashboard>();
    registry.register::<crate::ui::recipes::terminal_window::TerminalWindow>();
    registry.register::<crate::ui::separator::Separator>();
    registry.register::<crate::ui::status::StatusLine>();
    registry.register::<crate::ui::workspace::dock_area::native::DockArea>();
    registry.register::<crate::ui::workspace::terminal::Terminal>();
    registry.module::<crate::theme::Theme>();
    registry.assets(assets!());
}

#[cfg(test)]
mod tests {
    #[allow(dead_code)]
    fn crate_root_exports_component_constructors() {
        let _ = crate::textarea();
        let _ = crate::composer();
        let _ = crate::message_scroller();
        let _ = crate::tool_call();
        let _ = crate::tool_call_header();
        let _ = crate::tool_call_command();
        let _ = crate::tool_call_changes();
        let _ = crate::tool_call_file();
        let _ = crate::tool_call_output();
        let _ = crate::code_text();
        let _ = crate::code_block();
        let _ = crate::code_block_header();
        let _ = crate::code_block_title();
        let _ = crate::code_block_content();
        let _ = crate::item();
        let _ = crate::item_content();
        let _ = crate::item_title();
        let _ = crate::item_description();
        let _ = crate::item_actions();
        let _ = crate::dialog();
        let _ = crate::dialog_content();
        let _ = crate::dialog_header();
        let _ = crate::dialog_title();
        let _ = crate::dialog_description();
        let _ = crate::dialog_body();
        let _ = crate::dialog_footer();
        let _ = crate::dialog_close();
        let _ = crate::ascii_rule();
        let _ = crate::alert("Credential required");
        let _ = crate::alert_title();
        let _ = crate::alert_description();
        let _ = crate::alert_action();
    }

    fn font_tables(data: &[u8]) -> Vec<[u8; 4]> {
        let count = u16::from_be_bytes([data[4], data[5]]) as usize;
        (0..count)
            .map(|index| {
                let start = 12 + index * 16;
                [
                    data[start],
                    data[start + 1],
                    data[start + 2],
                    data[start + 3],
                ]
            })
            .collect()
    }

    #[test]
    fn bundled_display_font_keeps_its_small_size_hints() {
        let font = include_bytes!("../assets/Doto.ttf");
        let tables = font_tables(font);
        assert!(tables.iter().any(|tag| tag == b"fpgm"));
        assert!(tables.iter().any(|tag| tag == b"prep"));
        assert!(tables.iter().any(|tag| tag == b"cvt "));
    }
}
