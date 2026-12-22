export const families = [
  "Actions",
  "Basics",
  "Drag & Drop",
  "Forms",
  "Overlays",
  "Menus",
  "Layout",
  "Chat",
  "Data",
  "Documents",
  "Workspace",
  "ASCII",
  "Motion",
] as const;

export type Family = (typeof families)[number];
export type DemoPage = "overview" | "controls" | "forms" | "data" | "navigation" | "terminal";

export interface CatalogEntry {
  id: string;
  name: string;
  title: string;
  family: Family;
  description: string;
  demo: DemoPage;
  sections: string[];
  parent?: string;
  partial?: string;
}

const entry = (
  name: string,
  family: string,
  description: string,
  demo: DemoPage,
  sections: string[],
  partial?: string,
): Omit<CatalogEntry, "family"> & { family: string } => ({
  id: name
    .replace(/([a-z0-9])([A-Z])/g, "$1-$2")
    .replace(/([A-Z])([A-Z][a-z])/g, "$1-$2")
    .toLowerCase(),
  name,
  title: name.replace(/([a-z0-9])([A-Z])/g, "$1 $2"),
  family,
  description,
  demo,
  sections,
  parent: name
    .replace(/([a-z0-9])([A-Z])/g, "$1-$2")
    .replace(/([A-Z])([A-Z][a-z])/g, "$1-$2")
    .toLowerCase(),
  partial,
});

const sourceCatalog: (Omit<CatalogEntry, "family"> & { family: string })[] = [
  entry("AsciiRule", "Foundation", "Labeled rules and repeated printable-ASCII dividers.", "controls", ["06"]),
  entry("PixelGrid", "Foundation", "A fixed-cell grid for dot-pixel texture and spacing.", "controls", ["06"]),
  entry("DitherSurface", "Foundation", "An optional dithered or scanline surface for callouts.", "controls", ["06"]),
  entry(
    "DotMatrix",
    "Foundation",
    "Unicode shade, 2x4 Braille and physical LED dot-matrix renderer.",
    "controls",
    ["06"],
  ),
  entry(
    "DotDigits",
    "Foundation",
    "5x7 matrix-dot numerals and telemetry readouts in LED, Braille or Unicode.",
    "controls",
    ["06"],
  ),
  entry("Cursor", "Foundation", "A block, underscore or bar terminal cursor.", "controls", ["06"]),
  entry(
    "PixelIcon",
    "Foundation",
    "704 open-source 24x24 pixel icons from Pixelarticons (MIT) with currentColor theme tinting.",
    "controls",
    ["06"],
  ),
  entry(
    "FileIcon",
    "Foundation",
    "A file-type icon derived from a path or file name, with directory mode and terminal glyph fallbacks.",
    "controls",
    ["06"],
  ),

  entry("Button", "Actions", "Seven treatments, eight sizes, truncating labels and visible press feedback.", "controls", ["01"]),
  entry("ButtonGroup", "Actions", "Joined actions with collapsed interior borders and shared seams.", "controls", ["07"]),
  entry("Toggle", "Actions", "A two-state action with icon, label, variants and four sizes.", "controls", ["07"]),
  entry("ToggleGroup", "Actions", "Single or multiple pressed options sharing icon, variant and size.", "controls", ["07"]),

  entry(
    "DragDrop",
    "Drag & Drop",
    "One surface for both ends of a drag: a source with a JSON value and preview chip, a drop zone filtered by kind, or both.",
    "controls",
    ["06"],
  ),
  entry(
    "SortableList",
    "Drag & Drop",
    "A vertical rack list that reorders rows by native drag or by keyboard move buttons.",
    "controls",
    ["06"],
  ),
  entry("Alert", "Display", "A callout for attention, with semantic tone, ASCII state and a structured action area.", "controls", ["05"]),
  entry("AlertAction", "Display", "The structured action row inside an alert.", "controls", ["05"]),
  entry("AspectRatio", "Display", "A fixed-ratio surface for media and diagrams.", "data", ["04"]),
  entry("Avatar", "Display", "Images, initials, badges and overlapping groups in one avatar family.", "data", ["06"]),
  entry("Badge", "Display", "Compact labels for state, provenance and counts.", "controls", ["02"]),
  entry("Breadcrumb", "Display", "A compact path with printable-ASCII separators.", "navigation", ["01"]),
  entry("Card", "Display", "A terminal-header surface for grouped content.", "data", ["06"]),
  entry(
    "Empty",
    "Display",
    "A composable empty view with media, title, description and actions.",
    "data",
    ["06"],
  ),
  entry("Item", "Display", "Structured rows and selectable two-line cards with media, badges and keyboard access.", "data", ["04"]),
  entry("Kbd", "Display", "A hard-edged key cap for shortcuts and sequences.", "controls", ["02"]),
  entry("Label", "Display", "A standalone label with native association support.", "forms", ["06"]),
  entry("Pagination", "Display", "One-based page navigation with current and ellipsis states.", "data", ["05"]),
  entry("Progress", "Display", "A solid native progress indicator on the pixel grid.", "controls", ["04"]),
  entry("AsciiMeter", "Display", "A selectable, copyable text meter for logs and screenshots.", "controls", ["04"]),
  entry("Separator", "Display", "A quiet semantic division between groups.", "controls", ["07"]),
  entry("Skeleton", "Display", "A stepped placeholder for loading content.", "data", ["06"]),
  entry("Spinner", "Display", "A stepped dot-matrix activity indicator with five frame families.", "data", ["06"]),
  entry("RefreshIndicator", "Display", "The ASCII chip a pull-to-refresh shows.", "data", ["06"]),
  entry("Stat", "Display", "A muted label over a figure, with a unit and a note.", "overview", ["01"]),
  entry("Table", "Display", "A dense table family with stable rows and headers.", "data", ["01"]),
  entry("StatusLine", "Display", "A single-line health and runtime status row.", "overview", ["01"]),

  entry("Checkbox", "Forms", "ASCII checked, empty and indeterminate states.", "controls", ["03"]),
  entry("Field", "Forms", "Label, control, help and error in one accessible field.", "forms", ["06"]),
  entry("Input", "Forms", "A native text field with a terminal finish.", "forms", ["01"]),
  entry("InputGroup", "Forms", "Addons, actions and text composed around one field.", "forms", ["07"]),
  entry("InputOtp", "Forms", "Fixed cells for one-time codes and pasted values.", "forms", ["07"]),
  entry("NativeSelect", "Forms", "A native selector styled as part of the system.", "forms", ["02"]),
  entry("RadioGroup", "Forms", "One choice from a visible, keyboard-native group.", "forms", ["05"]),
  entry("Slider", "Forms", "A native range control with a readable value.", "forms", ["07"]),
  entry("Switch", "Forms", "A binary setting with a 3×7 dot-matrix track and 3×3 pixel thumb that steps through two detents.", "forms", ["05"]),
  entry("Textarea", "Forms", "A multiline field that keeps the terminal cadence.", "forms", ["06"]),
  entry(
    "Composer",
    "Forms",
    "A prompt composer with an ASCII prompt, native multiline input and submit or stop controls.",
    "forms",
    ["06"],
  ),
  entry("NumberInput", "Forms", "A numeric field with ASCII step controls and clamped values.", "forms", ["07"]),
  entry("DatePicker", "Forms", "A calendar picker for dates, ranges and optional time.", "forms", ["08"]),
  entry("TimeField", "Forms", "Segment-based time editing with 12/24-hour cycles.", "forms", ["07"]),
  entry("ColorPicker", "Forms", "A color editor with explicit ASCII labels and values.", "forms", ["07"]),
  entry(
    "SecretField",
    "Forms",
    "Masked secret field with reveal, validation, env-var source and copy-safe states.",
    "forms",
    ["06"],
  ),

  entry("Accordion", "Navigation", "Stacked disclosure headings with native expanded state.", "navigation", ["03"]),
  entry("Calendar", "Navigation", "Month and date selection with dense day cells.", "forms", ["08"]),
  entry("Carousel", "Navigation", "Previous, next and direct page selection.", "navigation", ["08"]),
  entry("Collapsible", "Navigation", "A single inline disclosure for details and settings.", "navigation", ["04"]),
  entry("NavStack", "Navigation", "A native route stack with preserved page state.", "navigation", ["08"]),
  entry("NavPage", "Navigation", "A route page with terminal header and dismissal hooks.", "navigation", ["08"]),
  entry("Tabs", "Navigation", "Layered sections with boxed and underlined selected states.", "navigation", ["02"]),
  entry("Stepper", "Navigation", "Completed, active and pending process steps.", "navigation", ["05"]),
  entry("Toolbar", "Navigation", "A dense row of related document actions.", "navigation", ["06"]),
  entry("TitleBar", "Navigation", "Square window chrome with title, status and actions.", "navigation", ["06"]),
  entry("Resizable", "Navigation", "Keyboard-accessible split panes with a native handle.", "navigation", ["08"]),
  entry("ScrollArea", "Navigation", "A bounded region with native scroll behavior.", "navigation", ["08"]),
  entry("Sidebar", "Navigation", "A composable workspace rail with groups and footer.", "navigation", ["08"]),
  entry("Scrollbar", "Navigation", "A square overlay scrollbar for native scroll views.", "navigation", ["08"]),
  entry("SplitView", "Navigation", "A native three-column navigation workspace.", "navigation", ["08"]),
  entry("CollapsingHeader", "Navigation", "A header that shrinks into a bar as the page scrolls.", "navigation", ["08"]),
  entry(
    "NavigationMenu",
    "Navigation",
    "Hover- and focus-open navigation with one shared, animated viewport.",
    "navigation",
    ["07"],
  ),

  entry(
    "Dialog",
    "Overlays",
    "A centered modal surface with focus containment and native dismissal.",
    "controls",
    ["08"],
  ),
  entry(
    "DialogBody",
    "Overlays",
    "A bounded, scrollable dialog body that keeps the header and footer visible.",
    "controls",
    ["08"],
  ),
  entry("AlertDialog", "Overlays", "A confirmation layer that interrupts with one clear choice.", "controls", ["08"]),
  entry("Sheet", "Overlays", "An edge surface for inspectors and contextual detail.", "controls", ["08"]),
  entry("Drawer", "Overlays", "A bottom or edge drawer for dense secondary work.", "controls", ["08"]),
  entry("Popover", "Overlays", "A non-modal anchored surface for compact content.", "controls", ["08"]),
  entry("Tooltip", "Overlays", "A short hint on hover or keyboard focus.", "controls", ["08"]),
  entry("HoverCard", "Overlays", "A richer preview that stays out of the main flow.", "controls", ["08"]),
  entry("ImageViewer", "Overlays", "A full-screen image over the page ground.", "controls", ["08"]),
  entry(
    "Toast",
    "Overlays",
    "Global and controlled toasts with timers, actions, expansion pause and imperative TSX APIs.",
    "controls",
    ["08"],
  ),

  entry("DropdownMenu", "Menus", "An anchored action menu with keyboard navigation.", "navigation", ["07"]),
  entry("ContextMenu", "Menus", "Actions invoked from a right click or long press.", "navigation", ["07"]),
  entry(
    "Menubar",
    "Menus",
    "A persistent row of application-style menus.",
    "navigation",
    ["07"],
  ),
  entry(
    "ApplicationMenuBar",
    "Menus",
    "The platform application menu drawn as an ASCII menubar where the system does not provide one.",
    "navigation",
    ["07"],
  ),
  entry("Select", "Menus", "A compact option list with a controlled value.", "navigation", ["07"]),
  entry("Combobox", "Menus", "A searchable option field with multi-selection.", "navigation", ["07"]),
  entry(
    "ComboboxChips",
    "Menus",
    "The chosen values as chips before the combobox input.",
    "navigation",
    ["07"],
  ),
  entry(
    "ComboboxChip",
    "Menus",
    "One chosen value as a chip with a remove button.",
    "navigation",
    ["07"],
  ),
  entry(
    "ComboboxContent",
    "Menus",
    "The combobox field and its filterable list.",
    "navigation",
    ["07"],
  ),
  entry(
    "ComboboxItem",
    "Menus",
    "One choice registered with a combobox.",
    "navigation",
    ["07"],
  ),
  entry(
    "ComboboxTrigger",
    "Menus",
    "The combobox disclosure.",
    "navigation",
    ["07"],
  ),
  entry(
    "ComboboxGroup",
    "Menus",
    "A section of a combobox list.",
    "navigation",
    ["07"],
  ),
  entry(
    "ComboboxLabel",
    "Menus",
    "A section's name in a combobox list.",
    "navigation",
    ["07"],
  ),
  entry(
    "ComboboxEmpty",
    "Menus",
    "What a combobox list shows while nothing matches.",
    "navigation",
    ["07"],
  ),
  entry(
    "ComboboxOption",
    "Menus",
    "A combobox row, as renderItem draws it.",
    "navigation",
    ["07"],
  ),
  entry(
    "ComboboxGroupLabel",
    "Menus",
    "A combobox group's header, as renderGroup draws it.",
    "navigation",
    ["07"],
  ),
  entry("Command", "Menus", "A native-filtered command palette with keyboard control.", "navigation", ["07"]),
  entry("CommandRow", "Menus", "A palette row, as renderItem draws it.", "navigation", ["07"]),
  entry("CommandHeading", "Menus", "A palette section heading, as renderGroup draws it.", "navigation", ["07"]),
  entry("CommandEmpty", "Menus", "What a palette shows while nothing matches.", "navigation", ["07"]),
  entry("CommandShortcut", "Menus", "A key cap naming a command's shortcut.", "navigation", ["07"]),
  entry("CommandSeparator", "Menus", "A rule between two palette sections.", "navigation", ["07"]),
  entry("EmojiPicker", "Menus", "A searchable emoji panel with groups, recents, skin tones and custom cells.", "navigation", ["07"]),
  entry("MenuButton", "Menus", "A data-driven button for the platform's native menu.", "navigation", ["07"]),
  entry("Submenu", "Menus", "A nested menu row with back-aware sheet presentation.", "navigation", ["07"]),
  entry(
    "ListPicker",
    "Menus",
    "Searchable, keyboard-driven list with groups, favorites, disabled reasons and empty states.",
    "navigation",
    ["07"],
  ),

  entry(
    "Plot",
    "Data",
    "A complete native chart system: 21 live scenarios plus reusable waterfall, funnel, candlestick, heatmap and radar recipes.",
    "data",
    ["07"],
  ),
  entry(
    "DataTable",
    "Data",
    "A complete native data grid with fixed, grouped, resized and moved columns, sorting, selection, loading and ref methods.",
    "data",
    ["08"],
  ),
  entry("Tree", "Data", "An expandable hierarchy with visible branch structure.", "data", ["07"]),
  entry("Trace", "Data", "Step lines with status and collapsible detail.", "data", ["07"]),

  entry(
    "DiffView",
    "Documents",
    "Side-by-side or unified patches with inline changes and collapsed context.",
    "data",
    ["09"],
  ),
  entry(
    "CodeBlock",
    "Documents",
    "A titled code block with a copy button, line numbers and diff line states.",
    "data",
    ["10"],
  ),
  entry(
    "CodeText",
    "Documents",
    "Selectable code and output text that preserves leading whitespace in every dialect.",
    "data",
    ["10"],
  ),
  entry(
    "Editor",
    "Documents",
    "A native code editor with language highlighting, folding, search and diagnostics.",
    "data",
    ["10"],
  ),
  entry(
    "TextView",
    "Documents",
    "Markdown and HTML documents with selectable text, code, tables and links.",
    "data",
    ["11"],
  ),
  entry(
    "RichEditor",
    "Documents",
    "Structured rich text with a schema, plugins, tables and native input.",
    "forms",
    ["09"],
  ),

  entry(
    "DockArea",
    "Workspace",
    "A dockable workspace with draggable tabs, splits, docks and compact mode.",
    "navigation",
    ["09"],
  ),
  entry(
    "Terminal",
    "Workspace",
    "A native VT terminal view with program output, input, resize reporting and forwarded TerminalApi ref methods.",
    "terminal",
    ["02"],
  ),

  entry("Attachment", "Chat", "A file or media attachment with metadata and state.", "terminal", ["05"]),
  entry("Bubble", "Chat", "Conversational content with direction and grouping.", "terminal", ["05"]),
  entry("Marker", "Chat", "A system note, status row or labeled separator.", "terminal", ["05"]),
  entry("Message", "Chat", "Avatar, header, body and footer in one turn.", "terminal", ["05"]),
  entry(
    "MessageScroller",
    "Chat",
    "A bounded transcript with controlled auto-follow, thresholded pause, jump control and a ref.",
    "terminal",
    ["05"],
  ),
  entry(
    "ToolCall",
    "Chat",
    "A tool call card with status, command, changed files and a bounded lazy output viewer.",
    "terminal",
    ["05"],
  ),
  entry("ToolCallHeader", "Chat", "The tool name, status, duration and exit code of a tool call.", "terminal", ["05"]),
  entry("ToolCallCommand", "Chat", "The selectable command a tool ran, with preserved indentation.", "terminal", ["05"]),
  entry("ToolCallChanges", "Chat", "A bounded list of changed files with status, counts and show-all control.", "terminal", ["05"]),
  entry("ToolCallFile", "Chat", "One changed-file row with a status glyph, truncating path and counts.", "terminal", ["05"]),
  entry("ToolCallOutput", "Chat", "A bounded output preview with expansion, lazy-load progress and open-file action.", "terminal", ["05"]),
  entry("Direction", "Chat", "Incoming, outgoing and system conversation direction.", "terminal", ["05"]),
  entry(
    "RefChip",
    "Chat",
    "A removable @ reference with path, range, preview loading and failed states.",
    "terminal",
    ["05"],
  ),
  entry(
    "AttachmentStrip",
    "Chat",
    "Staged attachments with size budget, optimization, reasons and removal.",
    "terminal",
    ["05"],
  ),
  entry(
    "QueueList",
    "Chat",
    "Queued follow-ups with take-back, delete, reorder and insert confirmation.",
    "terminal",
    ["05"],
  ),
  entry(
    "Checklist",
    "Chat",
    "Task list with ASCII state boxes, progress meter, notes and folding.",
    "terminal",
    ["05"],
  ),
  entry(
    "DecisionCard",
    "Chat",
    "Approval card with risk tone, preview, default-safe options, note and paused states.",
    "terminal",
    ["05"],
  ),
  entry(
    "QuestionForm",
    "Chat",
    "Keyboard-driven single, multiple, yes/no and text questions with progress and validation.",
    "terminal",
    ["05"],
  ),
  entry(
    "ElapsedTimer",
    "Chat",
    "Stepped duration readout for running, paused, timed-out and compact header states.",
    "terminal",
    ["05"],
  ),
  entry(
    "ShimmerLabel",
    "Chat",
    "Stepped activity label with slowed, success, failed and cancelled states.",
    "terminal",
    ["05"],
  ),
  entry(
    "NoticeBanner",
    "Chat",
    "Compact notice with double-encoded tones, actions, details and dismissal.",
    "terminal",
    ["05"],
  ),
  entry(
    "ErrorState",
    "Chat",
    "Error line with code, tone, guarded retry, copy receipt, details and recovered state.",
    "terminal",
    ["05"],
  ),
  entry(
    "ReconnectBar",
    "Chat",
    "Connection status bar for disconnected, reconnecting, recovered and abandoned states.",
    "terminal",
    ["05"],
  ),
  entry(
    "ReviewFileList",
    "Chat",
    "Changed-file list with M/A/D status, line counts, reviewed marks, filter and recent sort.",
    "terminal",
    ["05"],
  ),
  entry(
    "HintNote",
    "Chat",
    "A non-blocking hint with numbered choices, inline details, a read collapse and dismissal.",
    "terminal",
    ["05"],
  ),
  entry(
    "PasteChip",
    "Chat",
    "A pasted-text chip that expands to numbered raw lines and restores the exact text on send.",
    "terminal",
    ["05"],
  ),
  entry(
    "ImageAttachmentCard",
    "Chat",
    "A square image attachment with dimensions, optimization sizes, status placeholders, preview and removal.",
    "terminal",
    ["05"],
  ),
  entry(
    "DraftChip",
    "Chat",
    "A saved-draft chip with time, restore confirmation and dismiss, hidden when empty.",
    "terminal",
    ["05"],
  ),
  entry(
    "StepGroup",
    "Chat",
    "A collapsible group of tool steps with summary, count, duration, forced-open failures and show-all.",
    "terminal",
    ["05"],
  ),
  entry(
    "KeyValueList",
    "Chat",
    "Left-label right-value rows with groups, units, unknown values, dense mode and a machine-voice footer.",
    "terminal",
    ["05"],
  ),
  entry(
    "CommentThread",
    "Chat",
    "An anchored inline comment thread with pending/resolved states, drift, reopen, quote and read-only modes.",
    "terminal",
    ["05"],
  ),
  entry(
    "ChangeSummary",
    "Chat",
    "A changed-file count strip with added/removed readings, undo, actions and a hidden zero state.",
    "terminal",
    ["05"],
  ),
  entry(
    "FilterBar",
    "Chat",
    "A session filter bar with scopes, multi-select status, search, active count, clear and empty results.",
    "terminal",
    ["05"],
  ),
  entry(
    "ViewToolbar",
    "Chat",
    "A transcript toolbar with search count, filter menu, show-all toggle, export and action slot.",
    "terminal",
    ["05"],
  ),
  entry(
    "FindBar",
    "Chat",
    "An inline find bar with match count, previous/next, case and regex toggles, errors and close.",
    "terminal",
    ["05"],
  ),
  entry(
    "AnchorRail",
    "Chat",
    "A thin right-edge transcript rail with turn ticks, status glyphs, hover labels and keyboard jumps.",
    "terminal",
    ["05"],
  ),
  entry(
    "SettingsList",
    "Forms",
    "Grouped settings rows with controls, descriptions, keywords search, disabled reasons and saving/error states.",
    "terminal",
    ["05"],
  ),
  entry(
    "ThemeSwatches",
    "Forms",
    "Theme cards with mini-workbench token previews, current marker, hover preview, auto and disabled states.",
    "terminal",
    ["05"],
  ),
  entry(
    "PermissionCard",
    "Chat",
    "A notification permission card with real triggers, request/test/disable/settings actions and unsupported reasons.",
    "terminal",
    ["05"],
  ),
  entry(
    "CommandMeta",
    "Chat",
    "A command row with cwd, duration, background and kill confirmation, output entry and exit codes.",
    "terminal",
    ["05"],
  ),
  entry(
    "HistorySearchPopover",
    "Chat",
    "Reverse-search composer history with highlighted matches, keyboard selection and fill-only Enter.",
    "terminal",
    ["05"],
  ),
  entry(
    "VoiceButton",
    "Chat",
    "Voice input states from idle and recording waveform to transcription, errors and unavailable reasons.",
    "terminal",
    ["05"],
  ),
  entry(
    "ChecksList",
    "Chat",
    "Check rows with status symbols, durations, auto-expanded failure log tails and rerun or open-log actions.",
    "terminal",
    ["05"],
  ),
  entry(
    "LayoutSwitcher",
    "Chat",
    "Edit, Split and Full layout bar with bottom-panel and terminal toggles and shortcut key caps.",
    "terminal",
    ["05"],
  ),
  entry(
    "ShortcutRecorder",
    "Chat",
    "Shortcut capture row with platform key caps, named conflicts, reset and Escape cancel.",
    "terminal",
    ["05"],
  ),
  entry(
    "DensitySwitch",
    "Chat",
    "Three-tier density selector with a bounded font-size stepper, reset and TUI cell note.",
    "terminal",
    ["05"],
  ),
  entry(
    "BrowserBar",
    "Chat",
    "Preview address bar with URL validation, viewport width switch, external open and annotation mode.",
    "terminal",
    ["05"],
  ),
  entry(
    "AnnotatedScreenshot",
    "Chat",
    "Screenshot block with numbered markers, editable annotations and insert-into-input callback.",
    "terminal",
    ["05"],
  ),


  entry(
    "PixelMotion",
    "Motion",
    "A 5x5 LED frame primitive for orbit, scan, wave, flip, dither and blink motion.",
    "controls",
    ["06"],
  ),
];

const groups: string[][] = [
  ["toggle", "toggle-group"],
  ["progress", "ascii-meter"],
  ["accordion", "collapsible"],
  ["popover", "tooltip", "hover-card"],
  ["dropdown-menu", "menu-button"],
  ["combobox", "emoji-picker"],
  ["menubar", "application-menu-bar"],
  ["chart", "chart-legend", "chart-tooltip"],
  ["message", "message-scroller", "direction"],
];

// Composition parts stay in the catalog (searchable, with usage and API docs)
// but are not exposed as variant tabs; shadcn presents them inside one demo.
const parts: [string, string[]][] = [
  ["dropdown-menu", ["submenu"]],
  [
    "combobox",
    [
      "combobox-trigger",
      "combobox-content",
      "combobox-item",
      "combobox-group",
      "combobox-group-label",
      "combobox-label",
      "combobox-empty",
      "combobox-option",
      "combobox-chips",
      "combobox-chip",
    ],
  ],
  ["command", ["command-row", "command-heading", "command-empty", "command-shortcut", "command-separator"]],
  ["alert", ["alert-action"]],
  ["dialog", ["dialog-body"]],
  [
    "tool-call",
    [
      "tool-call-header",
      "tool-call-command",
      "tool-call-changes",
      "tool-call-file",
      "tool-call-output",
    ],
  ],
];

const referenceFamily: Record<string, Family> = {
  AsciiRule: "ASCII",
  PixelGrid: "ASCII",
  DitherSurface: "ASCII",
  DotMatrix: "ASCII",
  DotDigits: "ASCII",
  Cursor: "ASCII",
  PixelIcon: "ASCII",
  PixelMotion: "Motion",
  Button: "Actions",
  ButtonGroup: "Forms",
  Toggle: "Forms",
  ToggleGroup: "Forms",
  Checkbox: "Forms",
  Empty: "Basics",
  Field: "Forms",
  Input: "Forms",
  InputGroup: "Forms",
  InputOtp: "Forms",
  NativeSelect: "Forms",
  RadioGroup: "Forms",
  Slider: "Forms",
  Switch: "Forms",
  Textarea: "Forms",
  Composer: "Forms",
  Alert: "Basics",
  AlertAction: "Basics",
  AspectRatio: "Basics",
  Avatar: "Basics",
  Badge: "Basics",
  Breadcrumb: "Basics",
  Card: "Basics",
  Item: "Basics",
  Kbd: "Basics",
  Label: "Basics",
  Pagination: "Basics",
  Progress: "Basics",
  Separator: "Basics",
  Skeleton: "Basics",
  Spinner: "Basics",
  Table: "Basics",
  Stat: "Basics",
  RefreshIndicator: "Basics",
  FileIcon: "Basics",
  Accordion: "Layout",
  Calendar: "Layout",
  Carousel: "Layout",
  Collapsible: "Layout",
  Tabs: "Layout",
  Resizable: "Layout",
  ScrollArea: "Layout",
  Sidebar: "Layout",
  Scrollbar: "Layout",
  CollapsingHeader: "Layout",
  NavigationMenu: "Menus",
  Dialog: "Overlays",
  DialogBody: "Overlays",
  AlertDialog: "Overlays",
  Sheet: "Overlays",
  Drawer: "Overlays",
  Popover: "Overlays",
  ImageViewer: "Overlays",
  Tooltip: "Overlays",
  HoverCard: "Overlays",
  Toast: "Overlays",
  DropdownMenu: "Menus",
  ContextMenu: "Menus",
  Menubar: "Menus",
  ApplicationMenuBar: "Menus",
  Select: "Menus",
  Combobox: "Menus",
  ComboboxChips: "Menus",
  ComboboxChip: "Menus",
  ComboboxContent: "Menus",
  ComboboxItem: "Menus",
  ComboboxTrigger: "Menus",
  ComboboxGroup: "Menus",
  ComboboxLabel: "Menus",
  ComboboxEmpty: "Menus",
  ComboboxOption: "Menus",
  ComboboxGroupLabel: "Menus",
  Command: "Menus",
  CommandRow: "Menus",
  CommandHeading: "Menus",
  CommandEmpty: "Menus",
  CommandShortcut: "Menus",
  CommandSeparator: "Menus",
  EmojiPicker: "Menus",
  MenuButton: "Menus",
  Submenu: "Menus",
  Plot: "Data",
  Trace: "Data",
  CodeBlock: "Documents",
  CodeText: "Documents",
  DataTable: "Data",
  Tree: "Data",
  DiffView: "Documents",
  Editor: "Documents",
  TextView: "Documents",
  RichEditor: "Documents",
  DockArea: "Workspace",
  Terminal: "Workspace",
  Attachment: "Chat",
  Bubble: "Chat",
  Marker: "Chat",
  Message: "Chat",
  MessageScroller: "Chat",
  ToolCall: "Chat",
  ToolCallHeader: "Chat",
  ToolCallCommand: "Chat",
  ToolCallChanges: "Chat",
  ToolCallFile: "Chat",
  ToolCallOutput: "Chat",
  Direction: "Chat",
  NavStack: "Layout",
  NavPage: "Layout",
  Stepper: "Layout",
  Toolbar: "Layout",
  TitleBar: "Layout",
  SplitView: "Layout",
  AsciiMeter: "Basics",
  StatusLine: "Basics",
  DragDrop: "Drag & Drop",
  SortableList: "Drag & Drop",
  NumberInput: "Forms",
  DatePicker: "Forms",
  TimeField: "Forms",
  ColorPicker: "Forms",
  SecretField: "Forms",
  ListPicker: "Menus",
  RefChip: "Chat",
  AttachmentStrip: "Chat",
  QueueList: "Chat",
  Checklist: "Chat",
  DecisionCard: "Chat",
  QuestionForm: "Chat",
  ElapsedTimer: "Chat",
  ShimmerLabel: "Chat",
  NoticeBanner: "Chat",
  ErrorState: "Chat",
  ReconnectBar: "Chat",
  ReviewFileList: "Chat",
  HintNote: "Chat",
  PasteChip: "Chat",
  ImageAttachmentCard: "Chat",
  DraftChip: "Chat",
  StepGroup: "Chat",
  KeyValueList: "Chat",
  CommentThread: "Chat",
  ChangeSummary: "Chat",
  FilterBar: "Chat",
  ViewToolbar: "Chat",
  FindBar: "Chat",
  AnchorRail: "Chat",
  SettingsList: "Forms",
  ThemeSwatches: "Forms",
  PermissionCard: "Chat",
  CommandMeta: "Chat",
  HistorySearchPopover: "Chat",
  VoiceButton: "Chat",
  ChecksList: "Chat",
  LayoutSwitcher: "Chat",
  ShortcutRecorder: "Chat",
  DensitySwitch: "Chat",
  BrowserBar: "Chat",
  AnnotatedScreenshot: "Chat",
};

export const catalog: CatalogEntry[] = sourceCatalog.map((item) => ({
  ...item,
  family: referenceFamily[item.name] ?? "Basics",
}));

export const componentGroups: CatalogEntry[] = catalog.map((item) => ({
  ...item,
  parent: groups.flat().includes(item.id)
    ? groups.find((group) => group.includes(item.id))?.[0]
    : parts.some(([, ids]) => ids.includes(item.id))
      ? parts.find(([, ids]) => ids.includes(item.id))?.[0]
      : item.id,
}));

export const referenceFamilyOrder: Family[] = [
  "Actions",
  "Basics",
  "Drag & Drop",
  "Forms",
  "Overlays",
  "Menus",
  "Layout",
  "Chat",
];

export const referencePageOrder: string[] = [
  "button",
  "badge",
  "card",
  "separator",
  "label",
  "kbd",
  "skeleton",
  "spinner",
  "alert",
  "avatar",
  "aspect-ratio",
  "empty",
  "item",
  "breadcrumb",
  "pagination",
  "progress",
  "table",
  "input",
  "textarea",
  "checkbox",
  "radio-group",
  "switch",
  "slider",
  "toggle",
  "toggle-group",
  "button-group",
  "native-select",
  "input-otp",
  "input-group",
  "field",
  "dialog",
  "alert-dialog",
  "sheet",
  "drawer",
  "popover",
  "hover-card",
  "tooltip",
  "toast",
  "dropdown-menu",
  "context-menu",
  "menubar",
  "select",
  "combobox",
  "command",
  "navigation-menu",
  "tabs",
  "accordion",
  "collapsible",
  "scroll-area",
  "resizable",
  "sidebar",
  "carousel",
  "calendar",
  "chart",
  "message",
  "message-scroller",
  "bubble",
  "attachment",
  "marker",
  "direction",
];

export function referencePage(parent: string): number {
  const index = referencePageOrder.indexOf(parent);
  return index < 0 ? referencePageOrder.length : index;
}

export const familyMembers = (group: CatalogEntry): CatalogEntry[] => {
  const ids = groups.find((members) => members.includes(group.parent ?? group.id));
  return ids
    ? ids
        .map((id) => componentGroups.find((item) => item.id === id))
        .filter((item): item is CatalogEntry => Boolean(item))
    : [group];
};

const allPages: CatalogEntry[] = componentGroups
  .filter((item) => item.parent === item.id)
  .sort((left, right) => {
    const extra = (family: Family) => !referenceFamilyOrder.includes(family);
    if (extra(left.family) !== extra(right.family)) {
      return extra(left.family) ? 1 : -1;
    }
    const familyIndex = (family: Family) => {
      const index = referenceFamilyOrder.indexOf(family);
      return index < 0 ? referenceFamilyOrder.length : index;
    };
    const leftFamily = familyIndex(left.family);
    const rightFamily = familyIndex(right.family);
    if (leftFamily !== rightFamily) return leftFamily - rightFamily;
    return referencePage(left.id) - referencePage(right.id);
  });

export const catalogPages: CatalogEntry[] = allPages;
export const shownPages: CatalogEntry[] = allPages;

export const variantCount = catalogPages.reduce(
  (count, item) => count + familyMembers(item).length,
  0,
);

export const componentCount = catalog.length;

export function resolveComponent(id: string): CatalogEntry | undefined {
  return componentGroups.find((item) => item.id === id);
}

export const familyArt: Record<Family, string> = {
  Actions: `> ready_
[ EXECUTE ]
[ CANCEL  ]`,
  "Drag & Drop": `[ SIG-A ⠿ ] → [▼ ROUTE A]
   ⠿ DRAG PREVIEW
   [ CONTROL ONLY ]`,
  Basics: `+----------+
|  CARD    |
|  [OPEN]  |
+----------+`,
  Forms: `[x] BUILD
[ ] TEST
> value_____`,
  Overlays: `+-- MODAL --+
|  focus    |
|  [ENTER]  |
+-----------+`,
  Menus: `> FILE
  OPEN
  SAVE
  ----`,
  Data: `+----+-----+
| ID | 82% |
+----+-----+`,
  Documents: `:: DOC / 001
+--EDITOR--+
| [EDIT]   |
| [DIFF]   |
+----------+`,
  Workspace: `+----+-----+
|DOCK| TERM|
|TABS| >_  |
+----+-----+`,
  Chat: `OP 12:04
+-- message --+
| delivered   |`,
  Layout: `ROOT / DOCS / [HERE]
> TAB | TAB | TAB`,
  ASCII: ` .  .  .  .  .
 +--[##]--+
 | GLYPH  |
 +--------+`,
  Motion: `■ □ ■ □ ■
□ ■ ■ ■ □
■ □ ■ □ ■`,
};

const componentArt: Record<string, string> = {
  AsciiRule: `----------------
[  ASCII RULE  ]
----------------`,
  PixelGrid: `. . . . . . .
. # . . # . .
. . . . . . .`,
  DitherSurface: `░▒▓▒░▒▓▒░▒▓▒░▒
⣿⣶⣤⣀⣤⣶⣿⣶⣤
░▒▓▒░▒▓▒░▒▓▒░▒`,
  DotMatrix: `⠀⢀⣴⣿⣶⣄⠀
⢀⣾⣿⣿⣿⣿⣷⡀
⠀⠙⢿⣿⣿⡿⠋⠀`,
  DotDigits: `■ ■ ■   ■ ■ ■
■ · ■   · · ■
■ ■ ■   ■ ■ ■`,
  PixelMotion: `■ □ ■ □ ■
□ ■ ■ ■ □
■ □ ■ □ ■`,
  Cursor: `> build█
   █  ▄  ⣿  _`,
  PixelIcon: `[24x24] PIXELARTICONS (704) · MIT`,
  Button: `[ EXECUTE ]
[ OUTLINE ]
[ DELETE  ]`,
  ButtonGroup: `[<][SAVE][>]`,
  Toggle: `[x] COMPACT MODE
STATE / ON`,
  ToggleGroup: `[ GRID ][ ASCII ][ MOTION ]`,
  Alert: `[OK]  SYSTEM READY
[!]   INPUT REQUIRED
[ERR] LINK DOWN`,
  AlertAction: `[ CONNECT ] [ LATER ]`,
  AspectRatio: `+-- 16:9 --------+
|     MEDIA      |
+----------------+`,
  Avatar: `[CN]   [AY]   [ER]   [+3]`,
  Badge: `NEW  DRAFT  ERR`,
  Breadcrumb: `ROOT / DOCS :: CURRENT`,
  Card: `+-- MODULE ----+
| NATIVE CORE  |
| [ READY ]    |
+--------------+`,
  Empty: `[ ]
NO PROJECTS
> CREATE PROJECT_`,
  Item: `> CORE RUNTIME
  [ RUNNING ]
> ASCII SYSTEM
  [ SELECTED ]`,
  Kbd: `[CTRL] + [K]
[SHIFT] + [ENTER]`,
  Label: `PROJECT NAME *
[ nsh-glyph      ]`,
  Pagination: `<PAGE] 1 2 ... 4 ... 12 [NEXT>`,
  Progress: `[########........] 64%`,
  AsciiMeter: `BUILD [#####.....] 72%`,
  Separator: `ABOVE
------
BELOW`,
  Skeleton: `[##########]
[#######]
[######]`,
  Spinner: `[ SYNCING ]
 / - \\ | /`,
  Table: `+----+------+----+
| ID | MOD  | OK |
+----+------+----+`,
  StatusLine: `* ENGINE .... READY
* INPUT ..... LISTEN
* QUEUE ..... 03`,
  Checkbox: `[x] COMPILE
[ ] TEST`,
  Field: `LABEL *
[ input value    ]
help / error text`,
  Input: `> command________`,
  InputGroup: `> [ filter... ][GO]`,
  InputOtp: `[1][2][3] [4][5][6]`,
  NativeSelect: `TARGET [ core     v]`,
  RadioGroup: `(*) PIXEL
( ) PAPER
( ) GAME`,
  Slider: `0 [=====#------] 100`,
  Switch: `CURSOR BLINK [ ON ]`,
  Textarea: `+----------------+
| multiline text |
+----------------+`,
  Composer: `> ask anything____
--------+--------+
|        | [SEND] |
+--------+--------+`,
  NumberInput: `[-]  [ 42 ]  [+]`,
  DatePicker: `DATE [DEC 12, 2026 v]
     +--CALENDAR--+`,
  TimeField: `TIME [12]:[04]:[00]`,
  ColorPicker: `COLOR [ #B4F83D ]
[#################]`,
  Accordion: `[-] BUILD PIPELINE
[+] RENDERING`,
  Calendar: `DEC 2026
SU MO TU WE TH FR SA
 1  2  3  4  5  6`,
  Carousel: `<  [ SLIDE 01 ]  >
   1  2  3`,
  Collapsible: `[-] KEYBOARD MAP
CTRL+K ... COMMAND`,
  NavStack: `[ROOT]
  +--DETAIL--+`,
  NavPage: `:: PAGE / MAIN
> DETAIL`,
  Tabs: `[TOKENS] SURFACE BEHAVIOR
ACTIVE / ARROW KEYS`,
  Stepper: `[x]--[x]--[>]--[ ]
PLAN BUILD VERIFY`,
  Toolbar: `[BACK][FWD] | [SAVE] | [SHIP]`,
  TitleBar: `:: NSH / WORKSPACE [READY]
[ _ ][ = ][ x ]`,
  Resizable: `+-------+|+--------+
| LEFT  || RIGHT  |
+-------+|+--------+`,
  ScrollArea: `> row 01
> row 02
> row 03 ...`,
  Sidebar: `NSH://
> OVERVIEW
  COMPONENTS
  SETTINGS`,
  Scrollbar: `+--------+ |
| scroll | |
| content| #
+--------+ |`,
  SplitView: `+------+------+------+
| NAV  | LIST | PAGE |`,
  NavigationMenu: `[COMPONENTS v] [REFERENCE v]
> FORMS`,
  Dialog: `+-- MODAL ------+
| FOCUS TRAPPED |
| [ CLOSE ]     |
+---------------+`,
  DialogBody: `+-- MODAL ------+
| scroll region|
| [ OK ]       |
+--------------+`,
  AlertDialog: `+-- CONFIRM ----+
| DELETE BUILD? |
| [NO]   [YES]  |
+---------------+`,
  Sheet: `[ CONTENT ] ->|
SHEET / RIGHT`,
  Drawer: `+--------------+
| DRAWER / BOTTOM
+--------------+`,
  Popover: `[ANCHOR]
  +--POPOVER--+`,
  Tooltip: `[ FOCUS ]
   +-- HINT --+`,
  HoverCard: `[LINK]
  +--RICH PREVIEW--+`,
  Toast: `[OK] BUILD COMPLETE
     web bundle ready`,
  DropdownMenu: `ACTIONS v
> RUN
  OPEN LOG
  DELETE`,
  ContextMenu: `RIGHT CLICK
> COPY
> INSPECT`,
  Menubar: `FILE   EDIT   VIEW`,
  ApplicationMenuBar: `+-- APPLICATION MENU --------+
| FILE  EDIT  VIEW  HELP     |
+----------------------------+`,
  Select: `CORE [V]
forms | overlays`,
  Combobox: `> filter...
[x] core`,
  Command: `> search...
> RUN BUILD
> OPEN DOCS`,
  EmojiPicker: `[ SEARCH ]
[GRIN][WINK]
[ROCKET][HEART]`,
  MenuButton: `[ MENU v ]
> OPEN
> SAVE`,
  Submenu: `> EXPORT
  +-- MORE --+
  > JSON`,
  Chart: `BUILDS :-:=+**#
ERRORS .....`,
  Plot: `BUILDS / 7D
  .--*
 /  *  *
*--*----*`,
  ChartLegend: `## BUILDS   ## ERRORS`,
  ChartTooltip: `+-- 12:04 -----+
| 12 builds    |
+--------------+`,
  DataTable: `+----+------+---+
| ID | MOD  | % |
+----+------+---+`,
  Tree: `[+] src
 | [+] ui
 |  * data`,
  DiffView: `- fn old() {}
+ fn new() {}
  return true;`,
  Editor: `01 fn main() {
02     run();
03 }`,
  TextView: `# RELEASE

- build ok
- package ok`,
  RichEditor: `[H1] RELEASE NOTES

* build ok
* package ok`,
  DockArea: `+-------+--------+
| FILES | EDITOR |
| [src] | notes  |
+-------+--------+
| TERMINAL       |`,
  Terminal: `$ nsh build
READY
> _`,
  Attachment: `[FILE] build.log
18 KB / READY`,
  Bubble: `+-- compiled --+
|  for review  |
+--------------+`,
  Marker: `*** TODAY 12:04 ***`,
  Message: `[OP] OPERATOR 12:04
     message...`,
  MessageScroller: `[ transcript ]
OP ... ME ...`,
  ToolCall: `[OK] RUN COMMAND
$ nsh build
+- 3 files changed
| 18 lines output
[SHOW FULL] [OPEN]`,
  ToolCallHeader: `[OK] run_command  1.2s  exit 0`,
  ToolCallCommand: `$ nsh build`,
  ToolCallChanges: `+ ADDED   src/new.rs   +42 -0`,
  ToolCallFile: `~ MODIFIED src/ui.rs +12 -3`,
  ToolCallOutput: `OUTPUT / 1.2 KB / 4.8 KB
[##########----------]`,
  Direction: `SYSTEM
INCOMING ->
OUTGOING <-`,
  RefChip: `@src/auth.ts#20-45 ×`,
  AttachmentStrip: `[IMG] shot.png 1.2M ×  [FILE] notes.txt 4K ×
2/8  [+ Add]`,
  QueueList: `> fix the failing tests        ↑ Take back × Delete
> add a regression case        ↑ Take back × Delete
:: Sends after this turn`,
  Checklist: `Tasks 3/7  [###...........]
[x] Read composer
[~] Patch ToolCall
[ ] Run gallery tests`,
  DecisionCard: `! Irreversible
Run cargo clean in ~/work?
$ cargo clean
[1 Allow] [2 Allow session] [3 Deny]`,
  QuestionForm: `Question 2/3  ■ ■ □
Which database?
(x) SQLite
( ) Postgres
[Next (1)] [Skip]`,
  ElapsedTimer: `⠋ 7.4s   1m 04s   1h 02m`,
  ShimmerLabel: `⠋ Compacting... ░▒▓  3/7`,
  NoticeBanner: `[!] Rate limited · retry in 12s
Response cut off at the token limit. [Retry] [Dismiss]`,
  ErrorState: `[ERR] 429 · rateLimit
Too many requests. [Retry] [Copy]`,
  ReconnectBar: `⠋ Reconnecting 2/5 · current turn continues [Cancel]`,
  SecretField: `API KEY  ••••••••••••••••••••  [Show]
[OK] Saved`,
  ListPicker: `:: Search models
> ▸ gpt-6.2-sol       256k  ★
  claude-opus-5-5    200k
  local-mini  [offline]  (unavailable)`,
  ReviewFileList: `Changes 3 files · 1/3 viewed
▸ M src/composer.rs   +18 -3  [ ]  [✓]`,
  HintNote: `[i] Rate limit approaching
Retries slow down after 10 calls.
[1 Understood] [2 Details] [4 Chat]`,
  PasteChip: `Pasted text #2 · 412 lines ▸ ×
01 fn handle_paste() {
02     stash(raw);`,
  ImageAttachmentCard: `[IMG] screenshot.png
1280×800 · 1.8 MB → 420 KB
[OK] Optimized   [preview] [×]`,
  DraftChip: `Draft saved 14:02   [restore] ×`,
  StepGroup: `▾ Explored 4 files · 3 searches  2.4s [!]
  › read src/composer.rs          0.4s ✓
  › grep "Waiting"                1.1s ✓
  › cargo test                    0.9s [!]`,
  KeyValueList: `:: Usage
Input tokens              12.4k
Output tokens              1.8k
Cached                     72%`,
  CommentThread: `src/composer.rs:118  if mode == Waiting
● Pending  reviewer  2m
Patch should keep drafts.
[Resolve] [↵ Quote]`,
  ChangeSummary: `3 files · +66 −12   [Undo these]`,
  FilterBar: `[Current][All][Archived]
[Running][Failed][Unread]  / filter...
2 filters  [Clear]`,
  ViewToolbar: `[ / find...        ] 1/4  [Filter v]
[Show all] [Export]`,
  FindBar: `/ pytest________  2 / 7  ↑ ↓  [Aa] [.*] ×
[!] Unclosed group · missing )`,
  AnchorRail: `●  current turn
○  completed turn
!  failed turn
/  cancelled turn`,
  SettingsList: `:: GENERAL
Appearance     [System][Light][Dark]
Density        [Compact][Relaxed]
:: AGENT
Notifications             [on ]`,
  ThemeSwatches: `┌───────────┐ ┌───────────┐
│ [A] AUTO  │ │ [✓] ASCII │
│ ▷ line    │ │ ▷ line    │
│ [ btn ]   │ │ [ btn ]   │
└───────────┘ └───────────┘`,
  PermissionCard: `[bell] Notifications   [i] Not asked
Turns finished · Needs you · Error
[Enable notifications]  [Off]`,
  CommandMeta: `Run the test suite
$ cargo test --all-features
● Running  1m 04s  [Background Ctrl+B] [Kill]`,
  HistorySearchPopover: `> <Search history...>       2/4
› cargo test --all-targets    14:02
  cargo fmt --check           13:41`,
  VoiceButton: `● [REC] Recording 00:07  ▁▃▅▂▇▃  [Stop] [Cancel]
[OK] Transcribed
[!] No microphone detected`,
  ChecksList: `2/5 passed  [!] 1 failed  [~] 2 waiting
[OK] fmt        0.4s  [Rerun]
[ERR] test      7.1s  [Rerun] [Open log]
  [!] 2 tests failed
  Last 5 of 12 lines · failure tail`,
  LayoutSwitcher: `[Edit][Split][Full]  [Bottom Ctrl+J] [Term Ctrl+\`]
:: Split · panel on · terminal off`,
  ShortcutRecorder: `Open command palette       [⌘] [K]  [Record] [Reset]
[~] Waiting for keys...  [Esc] Cancel
[!] Conflicts with "Search history"`,
  DensitySwitch: `Density  [Compact][Cozy][Spacious]
:: Cozy · Balanced spacing
[A−] 14px [A+]  [Reset]
:: Ties density to TUI cell size`,
  BrowserBar: `[←][→] http://localhost:4173  [Refresh] [Desktop|Mobile]
Desktop 1280  [Open]  [Annotate]
[!] Address is invalid or empty`,
  AnnotatedScreenshot: `[IMG] gallery-icon.png · 2 annotations
1 Describe the primary action      ×
2 Note the footer alignment         ×
[Add annotation]  [Insert into input]`,
};

export function previewArt(item: CatalogEntry): string {
  const art = componentArt[item.name];
  if (art) return art;
  if (item.id.includes("calendar")) {
    return `MO TU WE TH FR
 1  2  3  4  5
 8  9 10 11 12
15 16 17 18 19`;
  }
  if (item.id.includes("chart")) {
    return `BUILDS  :-:=+**#
ERRORS  . . . .`;
  }
  if (item.id.includes("progress") || item.id.includes("meter")) {
    return `[########............]
[####................]
74%`;
  }
  if (item.id.includes("checkbox") || item.id.includes("radio") || item.id.includes("switch")) {
    return `[x] ENABLED
[ ] DISABLED
(o) OPTION_A`;
  }
  if (item.id.includes("dialog") || item.id.includes("sheet") || item.id.includes("drawer")) {
    return `+--- MODAL ----+
| confirm?     |
| [NO]  [YES]  |
+--------------+`;
  }
  if (item.id.includes("message") || item.id.includes("bubble")) {
    return `OP 12:04
+-- web build --+
| DELIVERED     |`;
  }
  return familyArt[item.family];
}
