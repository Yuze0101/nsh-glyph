//! Agent-run interaction pieces: references, queues, decisions and run feedback.

use nsh_core::prelude::*;

pub mod anchor_rail;
pub mod annotated_screenshot;
pub mod attachment_strip;
pub mod browser_bar;
pub mod change_summary;
pub mod checklist;
pub mod checks_list;
pub mod command_meta;
pub mod comment_thread;
pub mod decision_card;
pub mod density_switch;
pub mod draft_chip;
pub mod elapsed_timer;
pub mod error_state;
pub mod filter_bar;
pub mod find_bar;
pub mod hint_note;
pub mod history_search_popover;
pub mod image_attachment_card;
pub mod key_value_list;
pub mod layout_switcher;
pub mod list_picker;
pub mod notice_banner;
pub mod paste_chip;
pub mod permission_card;
pub mod question_form;
pub mod queue_list;
pub mod reconnect_bar;
pub mod ref_chip;
pub mod review_file_list;
pub mod secret_field;
pub mod settings_list;
pub mod shimmer_label;
pub mod shortcut_recorder;
pub mod step_group;
pub mod theme_swatches;
pub mod view_toolbar;
pub mod voice_button;

pub use anchor_rail::{
    AnchorItem, AnchorRail, AnchorRailElement, AnchorRailEvent, AnchorRailPosition,
    AnchorRailProps, AnchorStatus,
};
pub use annotated_screenshot::{
    AnnotatedScreenshot, AnnotatedScreenshotElement, AnnotatedScreenshotEvent,
    AnnotatedScreenshotProps, ScreenshotAnnotation,
};
pub use attachment_strip::{
    AttachmentItem, AttachmentItemState, AttachmentKind, AttachmentStrip, AttachmentStripElement,
    AttachmentStripEvent, AttachmentStripProps, format_attachment_bytes,
};
pub use browser_bar::{
    BrowserBar, BrowserBarElement, BrowserBarEvent, BrowserBarProps, PreviewWidth,
};
pub use change_summary::{
    ChangeSummary, ChangeSummaryElement, ChangeSummaryEvent, ChangeSummaryProps,
};
pub use checklist::{
    Checklist, ChecklistElement, ChecklistEvent, ChecklistItem, ChecklistProps, ChecklistStatus,
};
pub use checks_list::{
    CheckItem, CheckStatus, ChecksList, ChecksListElement, ChecksListEvent, ChecksListProps,
};
pub use command_meta::{
    CommandMeta, CommandMetaElement, CommandMetaEvent, CommandMetaProps, CommandMetaStatus,
};
pub use comment_thread::{
    CommentItem, CommentThread, CommentThreadElement, CommentThreadEvent, CommentThreadProps,
};
pub use decision_card::{
    DecisionCard, DecisionCardElement, DecisionCardEvent, DecisionCardProps, DecisionOption,
    DecisionOptionKind, DecisionStatus, DecisionTone,
};
pub use density_switch::{
    DensityLevel, DensitySwitch, DensitySwitchElement, DensitySwitchEvent, DensitySwitchProps,
};
pub use draft_chip::{DraftChip, DraftChipElement, DraftChipEvent, DraftChipProps};
pub use elapsed_timer::{ElapsedTimer, ElapsedTimerElement, ElapsedTimerProps};
pub use error_state::{
    ErrorState, ErrorStateElement, ErrorStateEvent, ErrorStateProps, ErrorTone, redact_secrets,
};
pub use filter_bar::{
    FilterBar, FilterBarElement, FilterBarEvent, FilterBarLabels, FilterBarOptions, FilterBarProps,
    FilterOption,
};
pub use find_bar::{FindBar, FindBarElement, FindBarEvent, FindBarProps};
pub use hint_note::{
    HintNote, HintNoteElement, HintNoteEvent, HintNoteProps, HintOption, HintOptionKind,
};
pub use history_search_popover::{
    HistoryEntry, HistorySearchPopover, HistorySearchPopoverElement, HistorySearchPopoverEvent,
    HistorySearchPopoverProps,
};
pub use image_attachment_card::{
    ImageAttachmentCard, ImageAttachmentCardElement, ImageAttachmentCardEvent,
    ImageAttachmentCardProps, ImageAttachmentStatus,
};
pub use key_value_list::{
    KeyValueGroup, KeyValueItem, KeyValueList, KeyValueListElement, KeyValueListEvent,
    KeyValueListProps,
};
pub use layout_switcher::{
    LayoutMode, LayoutSwitcher, LayoutSwitcherElement, LayoutSwitcherEvent, LayoutSwitcherProps,
};
pub use list_picker::{
    ListPicker, ListPickerElement, ListPickerEvent, ListPickerItem, ListPickerProps,
};
pub use notice_banner::{
    NoticeAction, NoticeBanner, NoticeBannerElement, NoticeBannerEvent, NoticeBannerProps,
    NoticeTone,
};
pub use paste_chip::{PasteChip, PasteChipElement, PasteChipEvent, PasteChipProps};
pub use permission_card::{
    PermissionCard, PermissionCardElement, PermissionCardEvent, PermissionCardProps,
    PermissionEvent, PermissionLabels, PermissionStatus,
};
pub use question_form::{
    QuestionAnswer, QuestionChoice, QuestionForm, QuestionFormElement, QuestionFormEvent,
    QuestionFormProps, QuestionItem, QuestionKind,
};
pub use queue_list::{QueueItem, QueueList, QueueListElement, QueueListEvent, QueueListProps};
pub use reconnect_bar::{
    ReconnectBar, ReconnectBarElement, ReconnectBarEvent, ReconnectBarProps, ReconnectState,
};
pub use ref_chip::{RefChip, RefChipElement, RefChipEvent, RefChipKind, RefChipProps};
pub use review_file_list::{
    ReviewFile, ReviewFileFilter, ReviewFileList, ReviewFileListElement, ReviewFileListEvent,
    ReviewFileListProps, ReviewFileStatus,
};
pub use secret_field::{
    SecretField, SecretFieldElement, SecretFieldEvent, SecretFieldProps, SecretFieldStatus,
};
pub use settings_list::{
    SettingsControl, SettingsControlKind, SettingsGroup, SettingsList, SettingsListElement,
    SettingsListEvent, SettingsListProps, SettingsOption, SettingsRow,
};
pub use shimmer_label::{ShimmerLabel, ShimmerLabelElement, ShimmerLabelProps, ShimmerState};
pub use shortcut_recorder::{
    ShortcutBinding, ShortcutPlatform, ShortcutRecorder, ShortcutRecorderElement,
    ShortcutRecorderEvent, ShortcutRecorderProps,
};
pub use step_group::{
    StepGroup, StepGroupElement, StepGroupEvent, StepGroupProps, StepItem, StepStatus,
};
pub use theme_swatches::{
    ThemeOption, ThemePalette, ThemeSwatches, ThemeSwatchesElement, ThemeSwatchesEvent,
    ThemeSwatchesLabels, ThemeSwatchesProps,
};
pub use view_toolbar::{
    ViewFilter, ViewToolbar, ViewToolbarElement, ViewToolbarEvent, ViewToolbarProps,
};
pub use voice_button::{
    VoiceActivation, VoiceButton, VoiceButtonElement, VoiceButtonEvent, VoiceButtonProps,
    VoiceStatus,
};

/// A plain-text reference such as `@src/main.ts#20-45`.
pub fn ref_chip(label: impl Into<SharedString>) -> RefChipElement {
    ref_chip::ref_chip().label(Some(label.into()))
}

/// A compact inline status banner.
pub fn notice_banner(title: impl Into<SharedString>) -> NoticeBannerElement {
    notice_banner::notice_banner().title(Some(title.into()))
}

/// An elapsed-time readout.
pub fn elapsed_timer() -> ElapsedTimerElement {
    elapsed_timer::elapsed_timer()
}

/// A stepped activity label.
pub fn shimmer_label(label: impl Into<SharedString>) -> ShimmerLabelElement {
    shimmer_label::shimmer_label().label(label.into())
}

/// A connection recovery bar.
pub fn reconnect_bar() -> ReconnectBarElement {
    reconnect_bar::reconnect_bar()
}

/// A staged attachment strip.
pub fn attachment_strip() -> AttachmentStripElement {
    attachment_strip::attachment_strip()
}

/// A task checklist.
pub fn checklist() -> ChecklistElement {
    checklist::checklist()
}

/// A safe-default decision card.
pub fn decision_card() -> DecisionCardElement {
    decision_card::decision_card()
}

/// An error state with a retry and sanitized details.
pub fn error_state() -> ErrorStateElement {
    error_state::error_state()
}

/// A searchable list picker.
pub fn list_picker() -> ListPickerElement {
    list_picker::list_picker()
}

/// A multi-step question form.
pub fn question_form() -> QuestionFormElement {
    question_form::question_form()
}

/// A queued follow-up list.
pub fn queue_list() -> QueueListElement {
    queue_list::queue_list()
}

/// A changed-file review list.
pub fn review_file_list() -> ReviewFileListElement {
    review_file_list::review_file_list()
}

/// A masked credential field.
pub fn secret_field() -> SecretFieldElement {
    secret_field::secret_field()
}

/// A non-blocking hint note with numbered choices.
pub fn hint_note(title: impl Into<SharedString>) -> HintNoteElement {
    hint_note::hint_note().title(Some(title.into()))
}

/// A reverse-search popover over composer input history.
pub fn history_search_popover() -> HistorySearchPopoverElement {
    history_search_popover::history_search_popover()
}

/// An inline pasted-text chip.
pub fn paste_chip(id: impl Into<SharedString>) -> PasteChipElement {
    paste_chip::paste_chip().id(id.into())
}

/// A square image attachment card.
pub fn image_attachment_card(name: impl Into<SharedString>) -> ImageAttachmentCardElement {
    image_attachment_card::image_attachment_card().name(name.into())
}

/// A saved-draft chip.
pub fn draft_chip(saved_at: impl Into<SharedString>) -> DraftChipElement {
    draft_chip::draft_chip().saved_at(Some(saved_at.into()))
}

/// A collapsible group of steps.
pub fn step_group() -> StepGroupElement {
    step_group::step_group()
}

/// A left-label, right-value list.
pub fn key_value_list() -> KeyValueListElement {
    key_value_list::key_value_list()
}

/// A workspace layout switcher.
pub fn layout_switcher() -> LayoutSwitcherElement {
    layout_switcher::layout_switcher()
}

/// A screenshot annotation block.
pub fn annotated_screenshot() -> AnnotatedScreenshotElement {
    annotated_screenshot::annotated_screenshot()
}

/// A preview browser address bar.
pub fn browser_bar() -> BrowserBarElement {
    browser_bar::browser_bar()
}

/// Density and font-size controls.
pub fn density_switch() -> DensitySwitchElement {
    density_switch::density_switch()
}

/// A shortcut recorder row.
pub fn shortcut_recorder() -> ShortcutRecorderElement {
    shortcut_recorder::shortcut_recorder()
}

/// A list of checks with summary, failure logs and actions.
pub fn checks_list() -> ChecksListElement {
    checks_list::checks_list()
}

/// An anchored inline comment thread.
pub fn comment_thread() -> CommentThreadElement {
    comment_thread::comment_thread()
}

/// A changed-file summary strip.
pub fn change_summary() -> ChangeSummaryElement {
    change_summary::change_summary()
}

/// A session filter bar.
pub fn filter_bar() -> FilterBarElement {
    filter_bar::filter_bar()
}

/// A transcript view toolbar.
pub fn view_toolbar() -> ViewToolbarElement {
    view_toolbar::view_toolbar()
}

/// A transcript find bar.
pub fn find_bar() -> FindBarElement {
    find_bar::find_bar()
}

/// A transcript anchor rail.
pub fn anchor_rail() -> AnchorRailElement {
    anchor_rail::anchor_rail()
}

/// A settings list primitive.
pub fn settings_list() -> SettingsListElement {
    settings_list::settings_list()
}

/// A theme picker of mini-workbench previews.
pub fn theme_swatches() -> ThemeSwatchesElement {
    theme_swatches::theme_swatches()
}

/// A notification permission card.
pub fn permission_card() -> PermissionCardElement {
    permission_card::permission_card()
}

/// A command metadata row.
pub fn command_meta(command: impl Into<SharedString>) -> CommandMetaElement {
    command_meta::command_meta().command(command.into())
}

/// A square voice-input button.
pub fn voice_button() -> VoiceButtonElement {
    voice_button::voice_button()
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    anchor_rail::register(registry);
    annotated_screenshot::register(registry);
    attachment_strip::register(registry);
    browser_bar::register(registry);
    change_summary::register(registry);
    checks_list::register(registry);
    checklist::register(registry);
    command_meta::register(registry);
    comment_thread::register(registry);
    decision_card::register(registry);
    density_switch::register(registry);
    draft_chip::register(registry);
    elapsed_timer::register(registry);
    error_state::register(registry);
    filter_bar::register(registry);
    find_bar::register(registry);
    hint_note::register(registry);
    history_search_popover::register(registry);
    image_attachment_card::register(registry);
    key_value_list::register(registry);
    layout_switcher::register(registry);
    list_picker::register(registry);
    notice_banner::register(registry);
    paste_chip::register(registry);
    permission_card::register(registry);
    question_form::register(registry);
    queue_list::register(registry);
    reconnect_bar::register(registry);
    ref_chip::register(registry);
    review_file_list::register(registry);
    secret_field::register(registry);
    settings_list::register(registry);
    shortcut_recorder::register(registry);
    shimmer_label::register(registry);
    step_group::register(registry);
    theme_swatches::register(registry);
    view_toolbar::register(registry);
    voice_button::register(registry);
}
