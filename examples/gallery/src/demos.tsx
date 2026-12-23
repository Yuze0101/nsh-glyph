import type { JSX } from "nsh";
import { horizontalSizeClass, platform, Scroll, signal, Text, View, windowSize } from "nsh";
import coverUrl from "../icon.png?url";
import { createNavStack, NavPage, NavStack } from "nsh/base";
import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
  Alert,
  AlertAction,
  AlertDescription,
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertTitle,
  ApplicationMenuBar,
  AsciiFrame,
  AsciiMeter,
  AsciiRule,
  AspectRatio,
  Attachment,
  AttachmentActions,
  AttachmentContent,
  AttachmentDescription,
  AttachmentGroup,
  AttachmentMedia,
  AttachmentTitle,
  Avatar,
  AvatarBadge,
  AvatarGroup,
  AvatarGroupCount,
  Badge,
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
  Bubble,
  BubbleContent,
  BubbleGroup,
  BubbleReactions,
  Button,
  ButtonGroup,
  ButtonGroupSeparator,
  ButtonGroupText,
  Calendar,
  Card,
  CardAction,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
  Carousel,
  CarouselContent,
  CarouselItem,
  CarouselNext,
  CarouselPagination,
  CarouselPaginationItem,
  CarouselPrevious,
  Chart,
  ChartArea,
  ChartBar,
  ChartLegend,
  ChartLine,
  ChartTooltip,
  Checkbox,
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
  Combobox,
  ComboboxChips,
  ComboboxContent,
  ComboboxEmpty,
  ComboboxItem,
  ComboboxTrigger,
  Command,
  CommandEmpty,
  CommandHeading,
  CommandRow,
  Composer,
  ColorPicker,
  ContextMenu,
  ContextMenuCheckboxItem,
  ContextMenuItem,
  ContextMenuLabel,
  ContextMenuRadioItem,
  ContextMenuSeparator,
  ContextMenuSub,
  ContextMenuTrigger,
  Cursor,
  DataTable,
  DatePicker,
  Dialog,
  DialogBody,
  DialogTrigger,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  dismissAllToasts,
  Direction,
  DirectionProvider,
  DitherSurface,
  DotDigits,
  DragDrop,
  SortableList,
  DotMatrix,
  Drawer,
  DrawerClose,
  DrawerContent,
  DrawerDescription,
  DrawerFooter,
  DrawerHeader,
  DrawerTitle,
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuRadioItem,
  DropdownMenuSeparator,
  DropdownMenuShortcut,
  DropdownMenuSub,
  DropdownMenuTrigger,
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
  Field,
  FieldGroup,
  FieldSet,
  FileIcon,
  PixelIcon,
  PixelMotion,
  HoverCard,
  HoverCardContent,
  HoverCardDescription,
  HoverCardHeader,
  HoverCardTitle,
  Input,
  InputGroup,
  InputGroupAddon,
  InputGroupButton,
  InputGroupInput,
  InputGroupText,
  InputGroupTextarea,
  InputOtp,
  Item,
  ItemActions,
  ItemContent,
  ItemDescription,
  ItemGroup,
  ItemMedia,
  ItemSeparator,
  ItemTitle,
  Kbd,
  KbdGroup,
  Label,
  Marker,
  MarkerContent,
  MarkerIcon,
  Menubar,
  MenubarCheckboxItem,
  MenubarItem,
  MenubarLabel,
  MenubarMenu,
  MenubarRadioItem,
  MenubarSeparator,
  MenubarShortcut,
  MenubarSub,
  MenuButton,
  Message,
  MessageAvatar,
  MessageContent,
  MessageFooter,
  MessageHeader,
  MessageScroller,
  MessageScrollerButton,
  MessageScrollerContent,
  MessageScrollerItem,
  MessageScrollerProvider,
  MessageScrollerViewport,
  NativeSelect,
  NavigationMenu,
  NumberInput,
  Pagination,
  PixelGrid,
  Popover,
  PopoverTrigger,
  PopoverContent,
  PopoverDescription,
  PopoverHeader,
  PopoverTitle,
  Progress,
  Radio,
  RadioGroup,
  ResizablePanel,
  ResizablePanelGroup,
  ScrollArea,
  Scrollbar,
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectLabel,
  SelectTrigger,
  SelectValue,
  Separator,
  Sheet,
  SheetClose,
  SheetContent,
  SheetDescription,
  SheetFooter,
  SheetHeader,
  SheetTitle,
  showToast,
  updateToast,
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarSeparator,
  SidebarTrigger,
  Skeleton,
  Slider,
  Sparkline,
  Spinner,
  Stat,
  StatGroup,
  RefreshIndicator,
  ImageViewer,
  CollapsingHeader,
  CollapsingHeaderBar,
  CollapsingHeaderTitle,
  Trace,
  TraceCollapsible,
  TraceCollapsibleContent,
  TraceCollapsibleTrigger,
  TraceIcon,
  TraceLine,
  TraceTitle,
  TraceDescription,
  CodeBlockActions,
  CodeBlockCopyButton,
  CodeBlockView as CodeBlock,
  CodeBlockContent,
  CodeBlockHeader,
  CodeBlockTitle,
  CodeText,
  SplitView,
  StatusLine,
  Stepper,
  Switch,
  Table,
  TableBody,
  TableCaption,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
  Textarea,
  TimeField,
  Toast,
  ToastHost,
  Toggle,
  ToggleGroup,
  ToggleGroupItem,
  Toolbar,
  ToolbarGroup,
  ToolbarSeparator,
  ToolCall,
  ToolCallChanges,
  ToolCallCommand,
  ToolCallHeader,
  ToolCallOutput,
  Tooltip,
  TooltipContent,
  TitleBar,
  Tree,
  Submenu,
  type ColumnVisibility,
  type DataTableSelection,
  type DataTableSort,
} from "nsh-glyph";
import { EmojiPicker } from "nsh/base";
import {
  checkAscii,
  checkBuild,
  checkMotion,
  comboValue,
  command,
  effort,
  lastCommand,
  nativeSelect,
  notes,
  otp,
  page,
  presses,
  progress,
  radioChoice,
  selectValue,
  viewer,
  slider,
  step,
  switchOn,
  tab,
  toggleGroup,
  toggleOn,
} from "./state";
import { Eyebrow, Mono, Muted } from "./ui";
import { DocumentDemo } from "./document-demos";
import { PlotDemo } from "./plot-demos";
import { AgentP0Demo } from "./agent-demos";
import { AgentP1Demo } from "./agent-p1-demos";
import { AgentP2Demo } from "./agent-p2-demos";

const toastDemoOpen = signal(false);
let toastReplaceId: number | null = null;
const unitCount = signal<number | null>(3);
const dueDate = signal<string | null>("2026-12-12");
const startTime = signal("09:30");
const accentColor = signal("#b4f83d");
const pickedEmoji = signal("None");
const composerDraft = signal("Fix the failing tests and explain the change.");
const composerLog = signal("IDLE / no submission");
const composerRunning = signal(false);
const composerCancelling = signal(false);
const composerError = signal<string | null>(null);
const composerMode = signal<"normal" | "shell" | "waiting" | "invalid">("normal");
const composerSlotDraft = signal("");
const composerSlotLog = signal("MODE / normal");
const composerShellDraft = signal("");
const composerShellMode = signal<"normal" | "shell">("normal");
const composerShellLog = signal("SHELL / normal · type ! at the start of an empty input");
const composerGhostDraft = signal("");
const composerGhostEnabled = signal(true);
const composerGhostLog = signal("GHOST / visible");
const listDraft = signal("");
const listLog = signal("LIST / idle");
const composerWaitingDraft = signal("Keep this draft while the run waits");
const composerWaitingMode = signal<"waiting" | "normal">("waiting");
const composerWaitingLog = signal("WAITING / draft kept");
const pasteDraft = signal("");
const pasteOrder = signal("");
const pasteLog = signal("PASTE / idle");
const pasteSubmitLog = signal("SUBMIT / idle");
const pasteLimitedDraft = signal("");
const pasteLimitedLog = signal("LIMITED / idle");

type PasteEventView = {
  text: string;
  files: File[];
  tooLarge: { name: string; type: string; size: number }[];
  uris: string[];
};

function pasteSummary(event: PasteEventView) {
  const files = event.files
    .map((file) => `${file.name}:${file.type}:${file.size}:${file instanceof File}`)
    .join(",");
  const tooLarge = event.tooLarge
    .map((file) => `${file.name}:${file.type}:${file.size}`)
    .join(",");
  return `PASTE / ${event.text} / files:${files} / too:${tooLarge} / uris:${event.uris.join(",")}`;
}
const traceShowAll = signal(false);
const reviewCount = signal(2);
const reviewTotal = signal(3);
const reviewReason = signal<string | null>(null);
type GallerySessionTab = {
  id: string;
  label: string;
  unread?: boolean;
  running?: boolean;
  badge?: string | null;
};
const gallerySessionTabs = signal<GallerySessionTab[]>([
  { id: "s1", label: "auth", unread: true },
  { id: "s2", label: "scroll", running: true, badge: "1" },
  { id: "s3", label: "gallery" },
  { id: "s4", label: "docs" },
  { id: "s5", label: "settings" },
  { id: "s6", label: "tabs", badge: "0" },
  { id: "s7", label: "queue", unread: true },
  { id: "s8", label: "theme" },
  { id: "s9", label: "release" },
]);
const gallerySessionTab = signal("s1");
const gallerySessionLog = signal("SESSIONS / 9 open · 6 inline +3 overflow");
const galleryTabOrderProbe = signal(["a", "b", "c", "d", "e", "f", "g"]);
const galleryTabOrderSelected = signal("a");
const galleryTabOrderLog = signal("PROBE / 7 tabs · 6 inline +1 overflow");
const galleryTabOrderRefs = new Map<string, { focus(): void }>();
let galleryClosedSessions: GallerySessionTab[] = [];
const segmentedMode = signal(["plan"]);
const budgetUsed = signal(12.4);
const budgetLimit = signal(20);
const budgetLog = signal("BUDGET / $12.40 of $20.00 · 62%");
const verbosity = signal(["standard"]);
const verbosityLog = signal("VERBOSITY / standard");
const verbosityLocked = signal(false);
type GalleryFileTab = {
  id: string;
  label: string;
  path: string;
  unread?: boolean;
  running?: boolean;
  view: { scroll: number; mode: "source" | "rendered" };
};
const galleryFileInitial = (): GalleryFileTab[] => [
  { id: "f1", label: "tabs.rs", path: "src/ui/navigation/tabs.rs", unread: true, view: { scroll: 0, mode: "source" } },
  { id: "f2", label: "progress.rs", path: "src/ui/progress.rs", running: true, view: { scroll: 120, mode: "source" } },
  { id: "f3", label: "voice.rs", path: "src/ui/agent/voice_button.rs", view: { scroll: 0, mode: "rendered" } },
  { id: "f4", label: "checks.rs", path: "src/ui/agent/checks_list.rs", unread: true, view: { scroll: 40, mode: "source" } },
  { id: "f5", label: "browser.rs", path: "src/ui/agent/browser_bar.rs", view: { scroll: 0, mode: "source" } },
  { id: "f6", label: "density.rs", path: "src/ui/agent/density_switch.rs", view: { scroll: 0, mode: "rendered" } },
  { id: "f7", label: "layout.rs", path: "src/ui/agent/layout_switcher.rs", unread: true, view: { scroll: 0, mode: "source" } },
  { id: "f8", label: "shortcut.rs", path: "src/ui/agent/shortcut_recorder.rs", view: { scroll: 80, mode: "source" } },
];
const galleryFileTabs = signal<GalleryFileTab[]>(galleryFileInitial());
const galleryFileSelected = signal("f1");
const galleryFileClosed = signal<GalleryFileTab[]>([]);
const galleryFileLog = signal("FILE TABS / 8 open · 5 inline +3 overflow");
let galleryFileSeq = 9;
const galleryFilePool: Array<{ label: string; path: string }> = [
  { label: "history.rs", path: "src/ui/agent/history_search_popover.rs" },
  { label: "annotate.rs", path: "src/ui/agent/annotated_screenshot.rs" },
  { label: "toggle_group.rs", path: "src/ui/actions/toggle_group.rs" },
  { label: "tabs_extra.rs", path: "src/ui/navigation/tabs.rs" },
  { label: "progress_extra.rs", path: "src/ui/progress.rs" },
  { label: "voice_extra.rs", path: "src/ui/agent/voice_button.rs" },
];
const addGalleryFile = (): GalleryFileTab | null => {
  const current = galleryFileTabs();
  if (current.length >= 12) return null;
  const pool = galleryFilePool[(galleryFileSeq - 9) % galleryFilePool.length];
  const tab: GalleryFileTab = {
    id: `f${galleryFileSeq++}`,
    label: pool.label,
    path: pool.path,
    unread: true,
    view: { scroll: 0, mode: "source" },
  };
  galleryFileTabs.set([...current, tab]);
  galleryFileSelected.set(tab.id);
  return tab;
};
const updateGalleryFileView = (id: string, patch: Partial<GalleryFileTab["view"]>) => {
  galleryFileTabs.set(
    galleryFileTabs().map((tab) =>
      tab.id === id ? { ...tab, view: { ...tab.view, ...patch } } : tab,
    ),
  );
};
const resetGalleryFiles = () => {
  galleryFileSeq = 9;
  galleryFileTabs.set(galleryFileInitial());
  galleryFileSelected.set("f1");
  galleryFileClosed.set([]);
  galleryFileLog.set("RESET / 8 open tabs · 5 inline +3 overflow · file contents intact");
};
const commandLog = signal("COMMAND / idle");
const toolRerunLog = signal("RERUN / idle");
const treeLog = signal("TREE / idle");
const treeFileItems = [
  {
    id: "src",
    label: "src",
    expandable: true,
    children: [
      {
        id: "src/ui",
        label: "ui",
        expandable: true,
        children: [
          { id: "src/ui/composer.rs", label: "composer.rs" },
          { id: "src/ui/tree.rs", label: "tree.rs" },
          { id: "src/queue", label: "queue", expandable: true, children: [] },
        ],
      },
      { id: "src/locked", label: "locked", expandable: true, children: [] },
      { id: "src/legacy.rs", label: "legacy.rs" },
    ],
  },
  {
    id: "docs",
    label: "docs",
    children: [{ id: "docs/readme.md", label: "README.md" }],
  },
];
const treeFileMeta = [
  { id: "src", status: "modified" as const, added: 24, removed: 6, recent: true },
  { id: "src/ui", status: "modified" as const, added: 82, removed: 7, recent: true },
  {
    id: "src/ui/composer.rs",
    status: "modified" as const,
    added: 18,
    removed: 3,
    reviewed: true,
    recent: true,
  },
  { id: "src/ui/tree.rs", status: "added" as const, added: 64, removed: 0, recent: true },
  { id: "src/queue", loading: true },
  { id: "src/locked", error: "permission denied" },
  { id: "src/legacy.rs", status: "deleted" as const, added: 0, removed: 44 },
  { id: "docs", status: "modified" as const, added: 2, removed: 0 },
  { id: "docs/readme.md", status: null, ignored: true },
];
const submittedNotes = signal("None");
const selectedConfig = signal("local");
const transcriptFollow = signal(true);
const transcriptUnread = signal(0);
const toolOutput = signal(
  "$ cargo test --all-targets\n   Compiling nsh-glyph v0.1.0\n    Finished test build in 2.1s\n     Running 197 tests\n        PASS  ui::button::tests\n        PASS  ui::chat::core::tool_call::tests\n",
);
const toolOutputEof = signal(false);
const toolOutputLoaded = signal(1536);
const toolOutputTotal = signal(4096);
const toolOpenedFile = signal("None");
const dataTableSelection = signal<DataTableSelection | null>(null);
const dataTableSort = signal<DataTableSort | null>(null);
const dataTableStatus = signal("REF / idle");
const sortableRack = signal([
  { id: "power", label: "Power rail", detail: "12V / 4A supply" },
  { id: "clock", label: "Clock divider", detail: "÷8 / 100 ppm" },
  { id: "relay", label: "Relay bank", detail: "8 channels / 24V" },
  { id: "tone", label: "Tone generator", detail: "440 Hz / line level" },
]);
const sortableRackLog = signal("Ready / 04 modules");
const patchSignals = [
  { id: "sig-a", label: "SIG-A", detail: "0.0 V" },
  { id: "sig-b", label: "SIG-B", detail: "2.4 V" },
  { id: "clk-01", label: "CLK-01", detail: "8.0 Hz" },
];
const patchRoutes = signal<Record<string, string>>({
  "sig-a": "a",
  "sig-b": "b",
  "clk-01": "a",
});
const patchLog = signal("Ready / 3 signals routed");
const navigationOpen = signal(true);
const navigationSelection = signal("None");
const menuSelection = signal("Ready");
const menuOpen = signal(false);
const inputGroupCopied = signal(0);
const validationTarget = signal("");
const validationInvalid = signal(false);
const validationAccepted = signal(false);
const calendarPreview = signal<"single" | "range" | "outside">("single");
const colorPreview = signal<"accent" | "surface">("accent");
let dataTableRef:
  | {
      fitColumn(key: string): Promise<number>;
      dump(start?: number, end?: number): Promise<{ headers: string[]; rows: string[][] }>;
      scrollToRow(row: number, animated?: boolean): void;
    }
  | undefined;
let transcriptRef:
  | {
      scrollToEnd(animated?: boolean): void;
      following(): Promise<boolean>;
    }
  | undefined;
let composerRef:
  | {
      focus(): void;
    }
  | undefined;

function StateCell(props: { label: string; note?: string; children: JSX.Element }) {
  const terminal = platform.idiom === "terminal";
  return (
    <View
      class={
        terminal
          ? "min-w-0 w-full gap-1.5 border border-border bg-card p-2"
          : "min-w-0 flex-1 gap-3 border border-border bg-card p-5"
      }
    >
      <View class="flex-row items-baseline justify-between gap-2">
        <Text class={`font-mono ${terminal ? "text-[11px]" : "text-xs"} font-medium text-muted-foreground`}>
          {props.label}
        </Text>
        {props.note ? (
          <Text class={`font-mono ${terminal ? "text-[11px]" : "text-xs"} text-muted-foreground`}>{props.note}</Text>
        ) : null}
      </View>
      <View class={`w-full ${terminal ? "gap-1.5" : "gap-2"}`}>{props.children}</View>
    </View>
  );
}

function MatrixPanel(props: { title: string; note: string; children: JSX.Element }) {
  const terminal = platform.idiom === "terminal";
  return (
    <View class={terminal ? "w-full gap-1" : "w-full gap-2.5"}>
      <View class="flex-row flex-wrap items-baseline justify-between gap-2">
        <Text class={`font-mono ${terminal ? "text-[11px]" : "text-xs"} font-semibold text-foreground`}>
          {props.title}
        </Text>
        <Text class={`font-mono ${terminal ? "text-[11px]" : "text-xs"} text-muted-foreground`}>
          {props.note}
        </Text>
      </View>
      <View class={terminal ? "w-full border border-border bg-card p-2" : "w-full border border-border bg-card p-5 sm:p-6"}>
        {props.children}
      </View>
    </View>
  );
}


function NewComponentDemo(props: { kind: string }) {
  switch (props.kind) {
    case "Stat":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Figures in a row" note="Label / value / unit / note">
            <StatGroup>
              <Stat label="Build" value="42" unit="s" note="last run" />
              <Stat label="Files" value="128" note="changed" tone="accent" />
              <Stat label="Errors" value="0" note="clean" tone="muted" />
            </StatGroup>
          </MatrixPanel>
          <MatrixPanel title="Matrix LED numerals" note="5x7 dot digits">
            <StatGroup>
              <Stat label="Uptime" value="99.8%" display="matrix" tone="accent" note="30d window" />
              <Stat label="Latency" value="14" unit="ms" display="matrix" note="p95" />
              <Stat label="Alerts" value="02" display="matrix" tone="danger" note="active" />
            </StatGroup>
          </MatrixPanel>
          <MatrixPanel title="A failing figure" note="Danger tone">
            <Stat label="Failed" value="3" note="retry pending" tone="danger" />
          </MatrixPanel>
        </View>
      );
    case "RefreshIndicator":
      return (
        <MatrixPanel title="Pull and refresh" note="ASCII Chip">
          <View class="flex-row flex-wrap items-center gap-3">
            <RefreshIndicator label="Syncing" pulling />
            <RefreshIndicator label="Loaded" refreshing />
          </View>
        </MatrixPanel>
      );
    case "CollapsingHeader": {
      const collapsed = signal(false);
      return (
        <MatrixPanel title="Full and collapsed" note={collapsed() ? "Collapsed bar" : "Expanded backdrop"}>
          <View class="flex-col gap-4">
            <View class="flex-row items-center gap-2">
              <Button
                label={collapsed() ? "Expand header" : "Collapse header"}
                size="sm"
                variant="outline"
                onPress={() => collapsed.update((value) => !value)}
              />
            </View>
            <CollapsingHeader collapsed={collapsed()}>
              <View class="flex h-40 items-center justify-center border border-border bg-muted">
                <Text class="font-mono text-2xl font-bold tracking-widest">BACKDROP</Text>
              </View>
              <CollapsingHeaderBar>
                <CollapsingHeaderTitle text="Recent" />
              </CollapsingHeaderBar>
            </CollapsingHeader>
            <CollapsingHeader collapsed>
              <CollapsingHeaderBar>
                <CollapsingHeaderTitle text="Recent (pinned collapsed)" />
              </CollapsingHeaderBar>
            </CollapsingHeader>
          </View>
        </MatrixPanel>
      );
    }
    case "ImageViewer":
      return (
        <MatrixPanel title="Full-screen image" note="Open / close">
          <View class="flex-col gap-3">
            <Button label="Open image" variant="outline" onPress={() => viewer.set(true)} />
            <Button label="Close image" variant="ghost" onPress={() => viewer.set(false)} />
            <ImageViewer open={viewer()} src={coverUrl} alt="Cover" onClose={() => viewer.set(false)} />
          </View>
        </MatrixPanel>
      );
    case "Trace":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Agent steps" note="Running / pending / error / done">
            <Trace>
              <TraceLine status="done">
                <TraceIcon>{"[v]"}</TraceIcon>
                <TraceTitle title="Read the build log" />
                <TraceDescription>{"18 lines"}</TraceDescription>
              </TraceLine>
              <TraceLine status="running">
                <TraceIcon>{"[ ]"}</TraceIcon>
                <TraceTitle title="Compiling the crate" />
                <TraceDescription>{"2.4s"}</TraceDescription>
              </TraceLine>
              <TraceLine status="pending">
                <TraceIcon>{"[ ]"}</TraceIcon>
                <TraceTitle title="Packaging the app" />
              </TraceLine>
              <TraceLine status="error">
                <TraceIcon>{"[!]"}</TraceIcon>
                <TraceTitle title="Linker failed" />
              </TraceLine>
            </Trace>
          </MatrixPanel>
          <MatrixPanel title="Grouped steps" note="Summary · count · duration · failed forces open">
            <View class="w-full max-w-[620px] gap-4">
              <View class="w-full flex-col gap-1">
                <Text class="font-mono text-[11px] font-bold tracking-[0.12em] text-muted-foreground">
                  COLLAPSED / DONE
                </Text>
                <TraceCollapsible
                  summary="Explored 4 files · 3 searches"
                  count={4}
                  duration="2.4s"
                  status="done"
                  defaultOpen={false}
                >
                  <TraceCollapsibleContent>
                    <Trace>
                      <TraceLine status="done">
                        <TraceIcon>{"›"}</TraceIcon>
                        <TraceTitle title="Read composer.rs" />
                        <TraceDescription>{"0.4s"}</TraceDescription>
                      </TraceLine>
                      <TraceLine status="done">
                        <TraceIcon>{"›"}</TraceIcon>
                        <TraceTitle title="Search Waiting" />
                        <TraceDescription>{"6 matches"}</TraceDescription>
                      </TraceLine>
                    </Trace>
                  </TraceCollapsibleContent>
                </TraceCollapsible>
              </View>
              <View class="w-full flex-col gap-1">
                <Text class="font-mono text-[11px] font-bold tracking-[0.12em] text-muted-foreground">
                  RUNNING
                </Text>
                <TraceCollapsible
                  summary="Ran 3 checks"
                  count={3}
                  duration="8.1s"
                  status="running"
                  defaultOpen
                >
                  <TraceCollapsibleContent>
                    <Trace>
                      <TraceLine status="done">
                        <TraceIcon>{"›"}</TraceIcon>
                        <TraceTitle title="cargo fmt --check" />
                        <TraceDescription>{"0.4s"}</TraceDescription>
                      </TraceLine>
                      <TraceLine status="running">
                        <TraceIcon>{"›"}</TraceIcon>
                        <TraceTitle title="cargo test" />
                        <TraceDescription>{"7.1s"}</TraceDescription>
                      </TraceLine>
                    </Trace>
                  </TraceCollapsibleContent>
                </TraceCollapsible>
              </View>
              <View class="w-full flex-col gap-1">
                <Text class="font-mono text-[11px] font-bold tracking-[0.12em] text-muted-foreground">
                  FAILED / FORCED OPEN
                </Text>
                <TraceCollapsible
                  summary="Verified the workspace"
                  count={2}
                  duration="4.2s"
                  status="error"
                >
                  <TraceCollapsibleContent>
                    <Trace>
                      <TraceLine status="error">
                        <TraceIcon>{"[!]"}</TraceIcon>
                        <TraceTitle title="Linker failed: fixture missing" />
                        <TraceDescription>{"exit 1"}</TraceDescription>
                      </TraceLine>
                      <TraceLine status="pending">
                        <TraceIcon>{"[~]"}</TraceIcon>
                        <TraceTitle title="Packaging the app" />
                      </TraceLine>
                    </Trace>
                  </TraceCollapsibleContent>
                </TraceCollapsible>
              </View>
              <View class="w-full flex-col gap-1">
                <Text class="font-mono text-[11px] font-bold tracking-[0.12em] text-muted-foreground">
                  LONG / SHOW ALL
                </Text>
                <TraceCollapsible
                  summary="Touched 6 files in the workspace"
                  count={6}
                  duration="12.0s"
                  status="done"
                  defaultOpen
                >
                  <TraceCollapsibleContent>
                    <Trace>
                      <TraceLine status="done">
                        <TraceIcon>{"›"}</TraceIcon>
                        <TraceTitle title="Read src/ui/agent/mod.rs" />
                      </TraceLine>
                      <TraceLine status="done">
                        <TraceIcon>{"›"}</TraceIcon>
                        <TraceTitle title="Read src/ui/agent/queue_list.rs" />
                      </TraceLine>
                      <TraceLine status="done">
                        <TraceIcon>{"›"}</TraceIcon>
                        <TraceTitle title="Read src/ui/agent/trace.rs" />
                      </TraceLine>
                      {traceShowAll() ? (
                        <View class="w-full flex-col gap-1">
                          <TraceLine status="done">
                            <TraceIcon>{"›"}</TraceIcon>
                            <TraceTitle title="Read src/ui/navigation/tabs.rs" />
                          </TraceLine>
                          <TraceLine status="done">
                            <TraceIcon>{"›"}</TraceIcon>
                            <TraceTitle title="Read src/ui/navigation/breadcrumb.rs" />
                          </TraceLine>
                          <TraceLine status="done">
                            <TraceIcon>{"›"}</TraceIcon>
                            <TraceTitle title="Read src/ui/forms_ext/composer.rs" />
                          </TraceLine>
                        </View>
                      ) : null}
                    </Trace>
                    <Button
                      label={traceShowAll() ? "Show fewer" : "Show all 6"}
                      size="xs"
                      variant="ghost"
                      onPress={() => traceShowAll.set(!traceShowAll())}
                    />
                  </TraceCollapsibleContent>
                </TraceCollapsible>
              </View>
              <View class="w-full flex-col gap-1">
                <Text class="font-mono text-[11px] font-bold tracking-[0.12em] text-muted-foreground">
                  LEGACY TRIGGER / EXPANDED
                </Text>
                <TraceCollapsible defaultOpen>
                  <TraceCollapsibleTrigger accessibilityLabel="Show group detail">
                    <TraceIcon>{"[i]"}</TraceIcon>
                    <TraceTitle title="Grouped detail with a custom trigger" />
                  </TraceCollapsibleTrigger>
                  <TraceCollapsibleContent>
                    <TraceLine status="done">
                      <TraceIcon>{"›"}</TraceIcon>
                      <TraceTitle title="Single step inside the group" />
                    </TraceLine>
                  </TraceCollapsibleContent>
                </TraceCollapsible>
              </View>
              <Text class="font-mono text-[11px] text-muted-foreground">
                Empty group: omit the group so it occupies no height. The built-in group header
                keeps the single-step TraceLine API unchanged.
              </Text>
            </View>
          </MatrixPanel>
        </View>
      );
    case "CodeBlock": {
      const sampleCode = "fn main() {\n    run();\n}";
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Source" note="Numbered + copy">
            <CodeBlock>
              <CodeBlockHeader>
                <CodeBlockTitle title="main.rs" />
                <CodeBlockActions>
                  <CodeBlockCopyButton
                    value={sampleCode}
                    accessibilityLabel="Copy main.rs"
                    onPress={() => showToast("Copied", "main.rs copied to clipboard.", "success")}
                  />
                </CodeBlockActions>
              </CodeBlockHeader>
              <CodeBlockContent code={sampleCode} lineNumbers language="rust" />
            </CodeBlock>
          </MatrixPanel>
          <MatrixPanel title="No wrap" note="Horizontal scroll inside a fixed width">
            <View class="w-full max-w-[420px]" testID="codeblock-nowrap">
              <CodeBlock>
                <CodeBlockHeader>
                  <CodeBlockTitle title="client.ts" />
                </CodeBlockHeader>
                <CodeBlockContent
                  code={"const message = \"this line is deliberately long so it must scroll horizontally instead of widening the panel\";\nconsole.log(message);"}
                  language="typescript"
                  wrap={false}
                />
              </CodeBlock>
            </View>
          </MatrixPanel>
          <MatrixPanel title="Error output" note="Destructive">
            <CodeBlock variant="destructive">
              <CodeBlockHeader>
                <CodeBlockTitle title="stderr" />
              </CodeBlockHeader>
              <CodeBlockContent code="error: linking failed" />
            </CodeBlock>
          </MatrixPanel>
        </View>
      );
    }
    default:
      return <Muted>{`No demo registered for ${props.kind}.`}</Muted>;
  }
}

function ButtonDemo() {
  const press = () => presses.update((value) => value + 1);
  const terminal = platform.idiom === "terminal";
  return (
    <View class={terminal ? "w-full gap-3" : "w-full gap-4"}>
      <MatrixPanel title="Variants" note="Click to count">
        <View class="flex-row flex-wrap items-center gap-3">
          <Button label="Button" onPress={press} />
          <Button label="Secondary" variant="secondary" onPress={press} />
          <Button label="Destructive" variant="destructive" onPress={press} />
          <Button label="Outline" variant="outline" onPress={press} />
          <Button label="Ghost" variant="ghost" onPress={press} />
          <Button label="Link" variant="link" onPress={press} />
          <Button label="Open log" variant="ascii" onPress={press} />
        </View>
      </MatrixPanel>
      <MatrixPanel title="Sizes" note="Text and icon sizes">
        <View class="gap-3">
          <View class="flex-row flex-wrap items-center gap-3">
            <Button label="Extra small" size="xs" onPress={press} />
            <Button label="Small" size="sm" onPress={press} />
            <Button label="Default" onPress={press} />
            <Button label="Large" size="lg" onPress={press} />
          </View>
          <View class="flex-row flex-wrap items-center gap-3">
            <Button icon="plus" accessibilityLabel="Icon extra small" size="icon-xs" variant="outline" onPress={press} />
            <Button icon="plus" accessibilityLabel="Icon small" size="icon-sm" variant="outline" onPress={press} />
            <Button icon="plus" accessibilityLabel="Icon default" size="icon" variant="outline" onPress={press} />
            <Button icon="plus" accessibilityLabel="Icon large" size="icon-lg" variant="outline" onPress={press} />
          </View>
        </View>
      </MatrixPanel>
      <MatrixPanel title="With icons" note="Glyph before the label">
        <View class="flex-row flex-wrap items-center gap-3">
          <Button label="New branch" icon="box" variant="outline" size="sm" onPress={press} />
          <Button label="Send" icon="arrow-right" onPress={press} />
          <Button icon="check" variant="outline" accessibilityLabel="Add" size="icon" onPress={press} />
          <Button icon="arrow-up" variant="secondary" accessibilityLabel="Submit" size="icon-sm" onPress={press} />
        </View>
      </MatrixPanel>
      <MatrixPanel title="Copy receipt" note="Copies, swaps for the lattice hold, then settles">
        <View class="flex-row flex-wrap items-center gap-3">
          <Button label="Copy path" copyValue="src/components/workspace" copyReceiptTicks={90} variant="outline" size="sm" />
          <Button
            label="Copy session"
            copyValue="session-42"
            copiedLabel="[OK]"
            copiedAccessibilityLabel="Session copied"
            copyReceiptTicks={90}
            variant="outline"
            size="sm"
          />
        </View>
      </MatrixPanel>
      <MatrixPanel title="Icon copy receipt" note="Icon-only sizes stay square and swap to check">
        <View class="flex-row items-center gap-1">
          <Button
            label={null}
            icon="copy"
            copyValue="icon-copy"
            copiedLabel="[OK] Copied"
            copiedAccessibilityLabel="Icon copied"
            copyReceiptTicks={90}
            variant="ghost"
            size="icon-xs"
            accessibilityLabel="Copy icon"
            testID="copy-icon-button"
          />
          <Button
            label={null}
            icon="undo"
            variant="ghost"
            size="icon-xs"
            accessibilityLabel="Undo icon"
            testID="undo-icon-button"
          />
        </View>
      </MatrixPanel>
      <MatrixPanel title="Loading" note="Spinner before the label">
        <View class="flex-row flex-wrap items-center gap-3">
          <Button label="Please wait" loading />
          <Button label="Please wait" variant="outline" loading />
          <Button label="Please wait" variant="secondary" loading />
        </View>
      </MatrixPanel>
      <MatrixPanel title="Truncating labels" note="Padding stays; ellipsis keeps the button compact">
        <View class="flex-row flex-wrap items-start gap-3">
          <View class="w-48">
            <Button
              label="Connect to production workspace"
              truncate
              class="w-full"
              onPress={press}
            />
          </View>
          <View class="w-40">
            <Button
              label="Open the full deployment report"
              variant="outline"
              size="sm"
              truncate
              class="w-full"
              onPress={press}
            />
          </View>
        </View>
      </MatrixPanel>
      <MatrixPanel title="Disabled" note="No press events">
        <View class="flex-row flex-wrap items-center gap-3">
          <Button label="Button" disabled />
          <Button label="Secondary" variant="secondary" disabled />
          <Button label="Destructive" variant="destructive" disabled />
          <Button label="Outline" variant="outline" disabled />
        </View>
      </MatrixPanel>
      <View class="flex-row flex-wrap items-center gap-3 border-t border-border pt-4">
        <Text class="font-mono text-xs text-muted-foreground">Pressed</Text>
        <Text class="font-mono text-lg font-bold text-accent-foreground">{String(presses()).padStart(2, "0")}</Text>
        <View class="flex-1" />
        <Badge label="controlled" variant="outline" dot />
      </View>
    </View>
  );
}

function ComposerDemo() {
  const terminal = platform.idiom === "terminal";
  return (
    <View class={terminal ? "w-full gap-3" : "w-full gap-4"}>
      <MatrixPanel title="Prompt composer" note={composerRunning() ? "RUNNING / STOP AVAILABLE" : "ENTER SENDS / SHIFT+ENTER ADDS A LINE"}>
        <View class="w-full max-w-[680px] gap-2">
          <Composer
            ref={(node) => {
              composerRef = node;
            }}
            value={composerDraft()}
            placeholder="Ask the agent to make a change..."
            accessibilityLabel="Agent prompt"
            fieldTestID="agent-prompt"
            hint="Enter sends / Shift+Enter adds a line"
            running={composerRunning()}
            cancelling={composerCancelling()}
            error={composerError()}
            invalid={composerError() !== null}
            trailing={
              <Button
                label="Retry"
                variant="outline"
                size="sm"
                onPress={() => {
                  composerError.set(null);
                  composerLog.set("RETRY / ready");
                }}
              />
            }
            footer={
              <Text class="w-full font-mono text-[11px] text-muted-foreground">
                CMD+N NEW · CMD+F SEARCH · ENTER SEND · SHIFT+ENTER NEWLINE
              </Text>
            }
            onChange={(event) => composerDraft.set(event.value)}
            onSubmit={(event) => {
              composerError.set(null);
              composerLog.set(`SUBMITTED / ${event.value.length} chars`);
              composerCancelling.set(false);
              composerRunning.set(true);
            }}
            onStop={() => {
              composerRunning.set(false);
              composerCancelling.set(false);
              composerLog.set("STOPPED / draft kept");
            }}
          />
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <Text class="font-mono text-[11px] text-muted-foreground">{composerLog()}</Text>
            <View class="flex-row flex-wrap items-center gap-2">
              <Button
                label="Focus prompt"
                variant="ghost"
                size="xs"
                onPress={() => composerRef?.focus()}
              />
              <Button
                label="Request cancel"
                variant="outline"
                size="xs"
                onPress={() => {
                  if (composerRunning()) {
                    composerCancelling.set(true);
                    composerLog.set("CANCELLING / stop locked");
                  }
                }}
              />
              <Button
                label="Finish cancel"
                variant="ghost"
                size="xs"
                onPress={() => {
                  if (composerRunning()) {
                    composerRunning.set(false);
                    composerCancelling.set(false);
                    composerLog.set("CANCELLED / draft kept");
                  }
                }}
              />
            </View>
          </View>
        </View>
      </MatrixPanel>
      <View class="w-full flex-col gap-4 md:flex-row">
        <StateCell label="Empty" note="Submit disabled until text">
          <Composer placeholder="Describe a task..." accessibilityLabel="Empty composer" />
        </StateCell>
        <StateCell label="Error" note="Invalid frame and message">
          <Composer
            value="Continue with the old token"
            placeholder="Message"
            error="Credentials expired. Reconnect before sending."
            invalid
            accessibilityLabel="Errored composer"
          />
        </StateCell>
        <StateCell label="Disabled" note="Locked while offline">
          <Composer
            value="Queued prompt"
            placeholder="Message"
            hint="Reconnect to edit"
            disabled
            disabledReason="Reconnect to edit queued prompts"
            accessibilityLabel="Disabled composer"
          />
        </StateCell>
      </View>
      <MatrixPanel title="Modes and slots" note="queue / header / toolbar / ghost / history">
        <View class="w-full max-w-[680px] gap-2">
          <Composer
            value={composerSlotDraft()}
            mode={composerMode()}
            placeholder="Ask the agent..."
            accessibilityLabel="Slot composer"
            ghostSuggestion={composerMode() === "normal" ? "and update the regression test" : null}
            history={[
              "fix the failing tests",
              "add a regression case",
              "summarize the diff",
            ]}
            historySearch
            queue={
              <Text class="font-mono text-[11px] text-muted-foreground">
                {"○ Also update the changelog · ↑ Take back"}
              </Text>
            }
            header={
              <View class="flex-row flex-wrap items-center gap-2">
                <Kbd label="gpt-6.2-sol" />
                <Kbd label="main" />
              </View>
            }
            toolbar={
              <View class="flex-row flex-wrap items-center gap-2">
                <Kbd label="Enter" />
                <Mono>send</Mono>
                <Kbd label="Ctrl Enter" />
                <Mono>queue</Mono>
              </View>
            }
            onChange={(event) => composerSlotDraft.set(event.value)}
            onSubmit={(event) =>
              composerSlotLog.set(
                `${composerMode().toUpperCase()} / SUBMITTED / ${event.value.length} chars`,
              )
            }
          />
          <View class="flex-row flex-wrap items-center gap-2">
            {(["normal", "shell", "waiting", "invalid"] as const).map((mode) => (
              <Button
                label={`Mode ${mode}`}
                variant={composerMode() === mode ? "default" : "ghost"}
                size="xs"
                onPress={() => {
                  composerMode.set(mode);
                  composerSlotLog.set(`MODE / ${mode}`);
                }}
              />
            ))}
            <Mono>{composerSlotLog()}</Mono>
          </View>
        </View>
      </MatrixPanel>
      <MatrixPanel
        title="Shell mode"
        note="! at the start of an empty input · Tab completes · Ctrl+B backgrounds · Esc exits"
      >
        <View class="w-full max-w-[680px] gap-2">
          <Composer
            value={composerShellDraft()}
            mode={composerShellMode()}
            accessibilityLabel="Shell composer"
            history={["cargo test", "cargo fmt --check", "git status"]}
            onChange={(event) => composerShellDraft.set(event.value)}
            onModeChange={(event) => {
              composerShellMode.set(event.mode === "shell" ? "shell" : "normal");
              composerShellLog.set(`MODE / ${event.mode}`);
            }}
            onComplete={(event) => composerShellLog.set(`COMPLETE / no history for ${event.value}`)}
            onBackground={(event) => composerShellLog.set(`BACKGROUND / ${event.value}`)}
            onSubmit={(event) =>
              composerShellLog.set(`SHELL / SUBMITTED / ${event.value.length} chars`)
            }
          />
          <View class="flex-row flex-wrap items-center gap-2">
            <Button
              label="Exit shell"
              size="xs"
              variant="ghost"
              onPress={() => {
                composerShellMode.set("normal");
                composerShellLog.set("MODE / normal");
              }}
            />
            <Button
              label="Clear shell"
              size="xs"
              variant="ghost"
              onPress={() => {
                composerShellDraft.set("");
                composerShellLog.set("SHELL / cleared");
              }}
            />
            <Mono>{composerShellLog()}</Mono>
          </View>
        </View>
      </MatrixPanel>
      <MatrixPanel
        title="Ghost suggestion"
        note="Tab or → accepts into editable text · never auto-sends · Esc/blur discards"
      >
        <View class="w-full max-w-[680px] gap-2">
          <Composer
            value={composerGhostDraft()}
            mode="normal"
            accessibilityLabel="Ghost composer"
            ghostSuggestion={composerGhostEnabled() ? "and update the regression test" : null}
            onChange={(event) => {
              composerGhostDraft.set(event.value);
              composerGhostLog.set(
                event.value
                  ? `GHOST / accepted or typed · ${event.value.length} chars`
                  : composerGhostEnabled()
                    ? "GHOST / visible"
                    : "GHOST / generating, none shown",
              );
            }}
            onSubmit={(event) =>
              composerGhostLog.set(`SUBMITTED / ${event.value.length} chars (after Enter)`)
            }
          />
          <View class="flex-row flex-wrap items-center gap-2">
            <Button
              label="Suggestion on"
              size="xs"
              variant="outline"
              onPress={() => {
                composerGhostEnabled.set(true);
                composerGhostLog.set("GHOST / visible");
              }}
            />
            <Button
              label="Suggestion off"
              size="xs"
              variant="outline"
              onPress={() => {
                composerGhostEnabled.set(false);
                composerGhostLog.set("GHOST / generating, none shown");
              }}
            />
            <Button
              label="Clear ghost input"
              size="xs"
              variant="ghost"
              onPress={() => {
                composerGhostDraft.set("");
                composerGhostLog.set(
                  composerGhostEnabled() ? "GHOST / visible" : "GHOST / generating, none shown",
                );
              }}
            />
            <Mono>{composerGhostLog()}</Mono>
          </View>
        </View>
      </MatrixPanel>
      <MatrixPanel
        title="List continuation"
        note="Shift+Enter continues bullets, numbers and task lists · fenced code stays literal"
      >
        <View class="w-full max-w-[680px] gap-2">
          <Composer
            value={listDraft()}
            placeholder="- item or 1. item"
            accessibilityLabel="List composer"
            fieldTestID="list-composer"
            onChange={(event) => {
              listDraft.set(event.value);
              listLog.set(`LIST / ${event.value.length} chars`);
            }}
            onSubmit={(event) =>
              listLog.set(`LIST / SUBMITTED / ${event.value.length} chars`)
            }
          />
          <View class="flex-row flex-wrap items-center gap-2">
            <Button
              label="Clear list input"
              size="xs"
              variant="ghost"
              onPress={() => {
                listDraft.set("");
                listLog.set("LIST / cleared");
              }}
            />
            <Mono>{listLog()}</Mono>
          </View>
        </View>
      </MatrixPanel>
      <MatrixPanel title="Paste intake" note="Text, files, file URLs and oversize files">
        <View class="w-full max-w-[680px] gap-2">
          <Composer
            value={pasteDraft()}
            placeholder="Paste text or files..."
            accessibilityLabel="Paste composer"
            fieldTestID="paste-composer"
            pasteMaxSize={1_000_000}
            onPaste={(event) => {
              pasteOrder.set(`${pasteOrder()}P`);
              pasteLog.set(pasteSummary(event));
            }}
            onChange={(event) => {
              pasteDraft.set(event.value);
              pasteOrder.set(`${pasteOrder()}C`);
            }}
            onSubmit={(event) => pasteSubmitLog.set(`SUBMIT / ${event.value}`)}
          />
          <Mono>{pasteLog()}</Mono>
          <Mono>{`ORDER / ${pasteOrder()}`}</Mono>
          <Mono>{pasteSubmitLog()}</Mono>
        </View>
        <View class="w-full max-w-[680px] gap-2">
          <Composer
            value={pasteLimitedDraft()}
            placeholder="Paste a small file..."
            accessibilityLabel="Limited paste composer"
            fieldTestID="paste-limited"
            pasteMaxSize={100}
            onPaste={(event) => {
              pasteLimitedLog.set(
                `LIMITED / files:${event.files.length} / too:${event.tooLarge
                  .map((file) => `${file.name}:${file.type}:${file.size}`)
                  .join(",")}`,
              );
            }}
            onChange={(event) => pasteLimitedDraft.set(event.value)}
          />
          <Mono>{pasteLimitedLog()}</Mono>
        </View>
      </MatrixPanel>
      <MatrixPanel
        title="Waiting mode"
        note="Orange edge · Enter answers the question instead of sending a new task · draft kept"
      >
        <View class="w-full max-w-[680px] gap-2">
          <Composer
            value={composerWaitingDraft()}
            mode={composerWaitingMode()}
            accessibilityLabel="Waiting composer"
            onChange={(event) => composerWaitingDraft.set(event.value)}
            onAnswer={(event) => {
              composerWaitingLog.set(`ANSWER / ${event.value.length} chars · back to normal`);
              composerWaitingMode.set("normal");
            }}
            onSubmit={(event) =>
              composerWaitingLog.set(`SUBMIT / ${event.value.length} chars`)
            }
          />
          <View class="flex-row flex-wrap items-center gap-2">
            <Button
              label="Wait again"
              size="xs"
              variant="outline"
              onPress={() => {
                composerWaitingMode.set("waiting");
                composerWaitingLog.set("WAITING / draft kept");
              }}
            />
            <Button
              label="Back to normal"
              size="xs"
              variant="ghost"
              onPress={() => {
                composerWaitingMode.set("normal");
                composerWaitingLog.set("NORMAL / draft kept");
              }}
            />
            <Button
              label="Clear waiting draft"
              size="xs"
              variant="ghost"
              onPress={() => {
                composerWaitingDraft.set("");
                composerWaitingLog.set("WAITING / draft cleared");
              }}
            />
            <Mono>{composerWaitingLog()}</Mono>
          </View>
        </View>
      </MatrixPanel>
    </View>
  );
}

function CodeTextDemo() {
  const expandedTabs = "fn compare(left: i32, right: i32) -> bool {\n\tlet delta = left - right;\n    if delta == 0 {\n        return true;\n    }\n    println!(\"delta={delta}\");\n    false\n}";
  const terminal = platform.idiom === "terminal";
  return (
    <View class={terminal ? "w-full gap-3" : "w-full gap-4"}>
      <MatrixPanel title="Preserved indentation" note="Spaces and tab stops">
        <View class="w-full max-w-[640px] border border-border bg-card p-3">
          <CodeText
            text={expandedTabs}
            tabSize={4}
            accessibilityLabel="Rust function with indentation"
          />
        </View>
      </MatrixPanel>
      <View class="w-full flex-col gap-4 md:flex-row">
        <StateCell label="Clamped output" note="maxLines=2">
          <View class="w-full border border-border bg-card p-3">
            <CodeText
              text={"    compiling module\n    linking binary\n    writing archive\n    signing bundle\n    finished"}
              maxLines={2}
              tabSize={4}
              accessibilityLabel="Clamped build log"
            />
          </View>
        </StateCell>
        <StateCell label="No wrap" note="wrap={false}">
          <View class="w-full overflow-hidden border border-border bg-card p-3">
            <CodeText
              text={"    long-command --with-many-arguments --that-keeps-going --without-wrapping"}
              wrap={false}
              selectable
              accessibilityLabel="Long command line"
            />
          </View>
        </StateCell>
      </View>
      <MatrixPanel title="Copyable plain text" note="Ordinary spaces retained">
        <View class="w-full max-w-[640px] border border-border bg-card p-3">
          <CodeText
            text={"first\n    second\n        third"}
            accessibilityLabel="Indented plain text"
          />
        </View>
      </MatrixPanel>
    </View>
  );
}

const toolCallChanges = [
  { path: "crates/ui/src/composer.rs", status: "added" as const, added: 128, removed: 0 },
  { path: "crates/ui/src/transcript.rs", status: "modified" as const, added: 32, removed: 14 },
  { path: "crates/ui/src/tool_call.rs", status: "added" as const, added: 240, removed: 0 },
  { path: "crates/ui/src/legacy.rs", status: "deleted" as const, added: 0, removed: 88 },
  { path: "crates/ui/tests/composer.test.tsx", status: "added" as const, added: 62, removed: 0 },
  { path: "crates/ui/tests/transcript.test.tsx", status: "modified" as const, added: 24, removed: 8 },
  { path: "crates/ui/src/select.rs", status: "modified" as const, added: 18, removed: 4 },
  { path: "crates/ui/src/scroll.rs", status: "modified" as const, added: 41, removed: 19 },
  { path: "assets/terminal.png", status: "modified" as const, binary: true },
  { path: "crates/ui/src/lib.rs", status: "modified" as const, added: 6, removed: 1 },
];

function ToolCallDemo() {
  const terminal = platform.idiom === "terminal";
  return (
    <View class={terminal ? "w-full gap-3" : "w-full gap-4"}>
      <MatrixPanel title="Running command" note="preview / lazy chunks / open file">
        <View class="w-full max-w-[760px] gap-2">
          <ToolCall>
            <ToolCallHeader name="run_command" status="running" durationMs={1200} />
            <ToolCallCommand command="cargo test --all-targets" />
            <ToolCallChanges files={toolCallChanges} maxFiles={6} />
            <ToolCallOutput
              output={toolOutput()}
              path="target/test-output.log"
              eof={toolOutputEof()}
              loadedBytes={toolOutputLoaded()}
              totalBytes={toolOutputTotal()}
              previewLines={4}
              previewChars={420}
              loadMoreLabel="Load more output"
              openFileLabel="Open output file"
              onLoadMore={() => {
                toolOutput.set(
                  `${toolOutput()}\n        PASS  examples::gallery\n        PASS  examples::blocks\n        OK / 40 passed\n`,
                );
                toolOutputLoaded.set(4096);
                toolOutputEof.set(true);
              }}
              onOpenFile={() => toolOpenedFile.set("target/test-output.log")}
            />
          </ToolCall>
          <Text class="font-mono text-[11px] text-muted-foreground">{`OPENED / ${toolOpenedFile()}`}</Text>
        </View>
      </MatrixPanel>
      <MatrixPanel
        title="Live header and reviewed output"
        note="[BG] / live timer / re-run / tail preview / auto-expand on error"
      >
        <View class="w-full max-w-[760px] flex-col gap-3">
          <ToolCall>
            <ToolCallHeader
              name="run_command"
              status="running"
              startedAtMs={Date.now() - 6200}
              background
              canRerun
              rerunLabel="Re-run command"
              onRerun={() => toolRerunLog.set("RERUN / requested")}
            />
            <ToolCallCommand command="cargo test --workspace" />
            <ToolCallOutput
              output={"line 01\nline 02\nline 03\nline 04\nline 05\nline 06"}
              previewLines={2}
              previewFromTail
              truncatedLines={12}
              eof
              expandLabel="Show full tail"
              collapseLabel="Collapse tail"
            />
          </ToolCall>
          <Text class="font-mono text-[11px] text-muted-foreground">{toolRerunLog()}</Text>
          <ToolCall>
            <ToolCallHeader name="apply_patch" status="error" durationMs={420} exitCode={1} />
            <ToolCallOutput
              output={
                "error[E0308]: mismatched types\n  --> src/lib.rs:12:5\n   |\n12 |     parse(input)\n   |     ^^^^^^^^^^^^ expected `&str`, found `String`"
              }
              error="Command failed with exit code 1."
              previewLines={2}
              expandLabel="Show error output"
              collapseLabel="Collapse error output"
            />
          </ToolCall>
        </View>
      </MatrixPanel>
      <MatrixPanel title="Status matrix" note="queued / ok / error / cancelled">
        <View class="w-full max-w-[760px] flex-col gap-3">
          <ToolCall>
            <ToolCallHeader name="read_file" status="queued" />
            <ToolCallOutput output="Waiting for the worker to start." eof={false} loading />
          </ToolCall>
          <ToolCall>
            <ToolCallHeader name="apply_patch" status="ok" durationMs={420} exitCode={0} />
            <ToolCallCommand command="apply_patch src/composer.rs" />
          </ToolCall>
          <ToolCall>
            <ToolCallHeader name="run_command" status="error" durationMs={2100} exitCode={2} />
            <ToolCallOutput
              output={"error: unresolved import\n    at src/lib.rs:12"}
              path="src/lib.rs"
              error="Command failed with exit code 2."
            />
          </ToolCall>
          <ToolCall>
            <ToolCallHeader name="run_command" status="cancelled" durationMs={840} />
            <ToolCallOutput
              output={"    partial output kept after cancel\n    no error was recorded"}
              previewLines={2}
            />
          </ToolCall>
        </View>
      </MatrixPanel>
    </View>
  );
}

const AVATAR_PHOTO =
  "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='96' height='96' viewBox='0 0 96 96'%3E%3Crect width='96' height='96' fill='%23cbd5e1'/%3E%3Ccircle cx='48' cy='36' r='18' fill='%231e293b'/%3E%3Cpath d='M16 96c3-23 15-35 32-35s29 12 32 35' fill='%231e293b'/%3E%3C/svg%3E";

function NewFormDemo(props: { kind: string }) {
  switch (props.kind) {
    case "NumberInput":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Controlled / clamped" note="Step 1 / range 0-99">
            <View class="w-full max-w-[420px] gap-3">
              <NumberInput
                value={unitCount()}
                min={0}
                max={99}
                step={1}
                accessibilityLabel="Build count"
                placeholder="Empty"
                onChange={(event) => unitCount.set(event.value)}
              />
              <Text class="font-mono text-xs text-muted-foreground">{`Value / ${unitCount() ?? "empty"}`}</Text>
            </View>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Default" note="Native field">
              <NumberInput defaultValue={4} min={0} max={12} accessibilityLabel="Workers" />
            </StateCell>
            <StateCell label="Disabled" note="Value remains legible">
              <NumberInput value={12} disabled accessibilityLabel="Locked count" />
            </StateCell>
          </View>
        </View>
      );
    case "DatePicker":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Calendar picker" note={`Value ${dueDate() ?? "None"}`}>
            <View class="w-full max-w-[420px]">
              <DatePicker
                label="Release"
                value={dueDate()}
                cleanable
                presets={[{ label: "Today", value: "2026-12-12" }]}
                onChange={(event) => {
                  if (typeof event.value === "string" || event.value === null) {
                    dueDate.set(event.value);
                  }
                }}
              />
            </View>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="No presets" note="Direct month navigation">
              <DatePicker label="Start" defaultValue="2026-12-12" />
            </StateCell>
            <StateCell label="Disabled" note="Inert picker">
              <DatePicker label="Locked" value="2026-12-12" disabled />
            </StateCell>
          </View>
        </View>
      );
    case "TimeField":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Hour cycle / H23" note={`Value ${startTime()}`}>
            <View class="w-full max-w-[420px]">
              <TimeField
                label="Start"
                value={startTime()}
                precision="minute"
                hourCycle="h23"
                onChange={(event) => startTime.set(event.value)}
              />
            </View>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="12 Hour" note="AM / PM segments">
              <TimeField label="Alarm" defaultValue="09:30" hourCycle="h12" />
            </StateCell>
            <StateCell label="Disabled" note="Read-only value">
              <TimeField label="Locked" value="17:45" disabled />
            </StateCell>
          </View>
        </View>
      );
    case "ColorPicker":
      if (platform.idiom === "terminal") {
        const target = colorPreview() === "accent" ? "Accent" : "Surface";
        const value = colorPreview() === "accent" ? accentColor() : "#22261c";
        return (
          <View class="w-full gap-3">
            <MatrixPanel title="Hex editor" note="Switch target">
              <View class="flex-row flex-wrap gap-2">
                {(["accent", "surface"] as const).map((item) => (
                  <Button
                    label={item === "accent" ? "Accent" : "Surface"}
                    size="xs"
                    variant={colorPreview() === item ? "default" : "outline"}
                    onPress={() => colorPreview.set(item)}
                  />
                ))}
              </View>
              <View class="gap-2 border border-border bg-background p-2">
                <Text class="font-mono text-xs font-bold text-foreground">{`${target.toUpperCase()} / ${value.toUpperCase()}`}</Text>
                <ColorPicker label={target} format="hex" value={value} onChange={(event) => {
                  if (colorPreview() === "accent") accentColor.set(event.value);
                }} />
                <Text class="font-mono text-[11px] text-muted-foreground">
                  {`swatches · hex · rgb · alpha · hue · copied ${value}`}
                </Text>
              </View>
            </MatrixPanel>
          </View>
        );
      }
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Hex editor" note="Switch target">
            <View class="gap-4">
              <View class="flex-row flex-wrap gap-2">
                {(["accent", "surface"] as const).map((target) => (
                  <View
                    class={`border px-3 py-2 ${
                      colorPreview() === target
                        ? "border-primary bg-primary text-primary-foreground"
                        : "border-border bg-background text-muted-foreground hover:text-foreground"
                    }`}
                    role="button"
                    accessibilityLabel={`Color ${target}`}
                    accessibilityState={{ selected: colorPreview() === target }}
                    onPress={() => colorPreview.set(target)}
                  >
                    <Text class="font-mono text-[11px] font-bold">
                      {target === "accent" ? "Accent" : "Surface"}
                    </Text>
                  </View>
                ))}
              </View>
              {colorPreview() === "accent" ? (
                <View class="w-full max-w-[520px]">
                  <ColorPicker
                    label="Accent"
                    format="hex"
                    value={accentColor()}
                    onChange={(event) => accentColor.set(event.value)}
                  />
                </View>
              ) : (
                <View class="w-full max-w-[520px]">
                  <ColorPicker label="Surface" format="hex" defaultValue="#22261c" />
                </View>
              )}
            </View>
          </MatrixPanel>
        </View>
      );
    default:
      return null;
  }
}

function ScrollbarDemo() {
  const target = signal<any>(null);
  return (
    <View class="h-[220px] w-full max-w-[520px] gap-2">
      <View class="relative h-[190px] border border-border bg-card">
        <Scroll
          class="h-full pr-3"
          ref={(node) => {
            target.set(node);
          }}
        >
          <View class="gap-2 p-3">
            {Array.from({ length: 14 }, (_, index) => (
              <Text class="font-mono text-xs">{`> row ${String(index + 1).padStart(2, "0")} / native scroll`}</Text>
            ))}
          </View>
        </Scroll>
        <Scrollbar
          scroll={target()}
          orientation="vertical"
          mode="always"
          accessibilityLabel="Log scroll"
        />
      </View>
      <Muted>Scroll the rows; the square thumb tracks the native scroll position.</Muted>
    </View>
  );
}

function SplitViewDemo() {
  const visibility = signal<ColumnVisibility>("all");
  const mailbox = signal("Inbox");
  const message = signal("No message selected");
  const sidebarNavigation = createNavStack(["workspace"]);
  const contentNavigation = createNavStack(["inbox"]);
  const detailNavigation = createNavStack(["message"]);
  const compact = () => horizontalSizeClass() === "compact";
  const openMailbox = (next: string) => {
    mailbox.set(next);
    message.set("No message selected");
    contentNavigation.replace(next);
    detailNavigation.replace("message");
    if (compact()) visibility.set("doubleColumn");
  };
  const openMessage = (next: string) => {
    message.set(next);
    detailNavigation.replace(next);
    if (compact()) visibility.set("detailOnly");
  };
  return (
    <View class="h-[320px] w-full">
      <SplitView
        columnVisibility={visibility()}
        onColumnVisibilityChange={({ columnVisibility }) => visibility.set(columnVisibility)}
        sidebar={
          <NavStack state={sidebarNavigation}>
            {() => (
              <NavPage header={<TitleBar title="Workspace" status="3 Mailboxes" />}>
                <View class="gap-2 bg-card p-4">
                  <Eyebrow>Mailboxes</Eyebrow>
                  {["Inbox", "Sent", "Archive"].map((item) => (
                    <View
                      class="flex-row items-center gap-2 border border-border px-2 py-1 hover:bg-secondary"
                      role="button"
                      accessibilityLabel={`Open ${item}`}
                      accessibilityState={{ selected: mailbox() === item }}
                      onPress={() => openMailbox(item)}
                    >
                      <Text class="font-mono text-xs font-bold">{`> ${item}`}</Text>
                    </View>
                  ))}
                </View>
              </NavPage>
            )}
          </NavStack>
        }
        content={
          <NavStack state={contentNavigation}>
            {() => (
              <NavPage
                header={
                  <TitleBar
                    title="Messages"
                    status={mailbox()}
                    leading={
                      compact() ? (
                        <Button
                          label="< Workspace"
                          accessibilityLabel="Back to workspace"
                          size="sm"
                          variant="outline"
                          onPress={() => visibility.set("all")}
                        />
                      ) : undefined
                    }
                  />
                }
              >
                <View class="gap-2 p-4">
                  <Eyebrow>{`Messages / ${mailbox()}`}</Eyebrow>
                  {["Release notes", "Build report"].map((item) => (
                    <View
                      class="flex-row items-center gap-2 border border-border px-2 py-1 hover:bg-secondary"
                      role="button"
                      accessibilityLabel={`Open ${item}`}
                      accessibilityState={{ selected: message() === item }}
                      onPress={() => openMessage(item)}
                    >
                      <Text class="font-mono text-xs font-bold">{`> ${item}`}</Text>
                    </View>
                  ))}
                </View>
              </NavPage>
            )}
          </NavStack>
        }
        detail={
          <NavStack state={detailNavigation}>
            {() => (
              <NavPage
                header={
                  <TitleBar
                    title="Message"
                    status={message()}
                    leading={
                      compact() ? (
                        <Button
                          label="< Messages"
                          accessibilityLabel="Back to messages"
                          size="sm"
                          variant="outline"
                          onPress={() => visibility.set("doubleColumn")}
                        />
                      ) : undefined
                    }
                  />
                }
              >
                <View class="gap-2 p-4">
                  <Eyebrow>Message / detail</Eyebrow>
                  <Text class="font-mono text-sm font-bold">{message()}</Text>
                  <Muted>Each column keeps its own native navigation state.</Muted>
                </View>
              </NavPage>
            )}
          </NavStack>
        }
      />
    </View>
  );
}

function NavStackDemo() {
  const navigation = createNavStack<string>(["Inbox", "Release notes"]);
  return (
    <View class="h-[320px] w-full">
      <NavStack state={navigation} testID="nav-stack-demo" class="h-full w-full">
        {(route) => (
          <NavPage
            header={
              <TitleBar
                title={route}
                status={`${navigation.routes().length} pages`}
                leading={
                  navigation.routes().length > 1 ? (
                    <Button label="< Back" size="sm" variant="outline" onPress={() => navigation.pop()} />
                  ) : undefined
                }
                trailing={<Button label="Push" size="sm" variant="outline" onPress={() => navigation.push("Settings")} />}
              />
            }
          >
            <View class="gap-3 p-4">
              <Eyebrow>Current route</Eyebrow>
              <Text class="font-mono text-lg font-bold">{route}</Text>
              <Muted>The stack preserves each page's state while routes change.</Muted>
            </View>
          </NavPage>
        )}
      </NavStack>
    </View>
  );
}

function NavPageDemo() {
  const navigation = createNavStack<string>(["Settings"]);
  const backEvents = signal(0);
  const dismissals = signal(0);
  return (
    <View class="h-[320px] w-full">
      <NavStack state={navigation} testID="nav-page-demo" class="h-full w-full">
        {(route) => (
          <NavPage
            header={
              <TitleBar
                title={route}
                status="Active"
                leading={
                  navigation.routes().length > 1 ? (
                    <Button label="< Back" size="sm" variant="outline" onPress={() => navigation.pop()} />
                  ) : undefined
                }
              />
            }
            onDismiss={() => dismissals.update((value) => value + 1)}
            onBackPress={() => backEvents.update((value) => value + 1)}
          >
            <View class="gap-3 p-4">
              <Eyebrow>Nav page / dismissal</Eyebrow>
              <Text class="font-mono text-lg font-bold">{route}</Text>
              <Text class="font-mono text-xs text-muted-foreground">{`Back events / ${backEvents()}`}</Text>
              <Text class="font-mono text-xs text-muted-foreground">{`Dismissals / ${dismissals()}`}</Text>
              <View class="flex-row flex-wrap gap-2">
                <Button
                  label="Push child"
                  size="sm"
                  onPress={() => navigation.push(`Child ${navigation.routes().length + 1}`)}
                />
                <Button label="Pop page" size="sm" variant="outline" onPress={() => navigation.pop()} />
              </View>
              <Muted>Use Escape, the back action or the page's own back button to exercise both hooks.</Muted>
            </View>
          </NavPage>
        )}
      </NavStack>
    </View>
  );
}

function TitleBarDemo() {
  return (
    <View class="gap-3">
      <TitleBar
        title="NSH / Workspace"
        status="Ready"
        trailing={<Badge label="local" variant="accent" />}
      />
      <Muted>Square terminal chrome for window and workspace headers.</Muted>
    </View>
  );
}

function MenuButtonDemo() {
  const selected = signal("None");
  return (
    <View class="w-fit gap-3">
      <MenuButton
        label="Actions"
        title="Document actions"
        accessibilityLabel="Document actions"
        items={[
          { id: "open", label: "Open" },
          { id: "save", label: "Save" },
          { id: "settings", label: "Settings", items: [{ id: "theme", label: "Theme" }] },
        ]}
        onSelect={(event) => selected.set(event.id)}
      />
      <Text class="font-mono text-xs text-muted-foreground">{`Last select / ${selected()}`}</Text>
    </View>
  );
}

function SubmenuDemo() {
  return (
    <DropdownMenu class="w-fit" trigger={<DropdownMenuTrigger label="Export menu" />}>
      <DropdownMenuItem label="Quick export" />
      <Submenu label="Export as">
        <DropdownMenuItem label="JSON" />
        <DropdownMenuItem label="CSV" />
      </Submenu>
    </DropdownMenu>
  );
}

function sphereValues(columns: number, rows: number, time: number): number[] {
  const values: number[] = [];
  const light = [-0.48, 0.62, 0.62];
  for (let y = 0; y < rows; y += 1) {
    const v = ((y + 0.5) / rows) * 2 - 1;
    for (let x = 0; x < columns; x += 1) {
      const u = ((x + 0.5) / columns) * 2 - 1;
      const radius = Math.hypot(u, v);
      if (radius > 1) {
        values.push(0);
        continue;
      }
      const z = Math.sqrt(Math.max(0, 1 - u * u - v * v));
      const nx = u;
      const ny = -v;
      const nz = z;
      const diff = Math.max(0, nx * light[0] + ny * light[1] + nz * light[2]);
      const rim = Math.pow(radius, 6) * (0.5 + 0.5 * Math.sin(time * 0.9 + x * 0.3));
      values.push(Math.min(1, 0.08 + diff * 0.62 + rim * 0.45));
    }
  }
  return values;
}

function PixelMotionDemo() {
  const patterns = [
    { name: "Orbit", pattern: "orbit", note: "90 ms / 3 dots", tone: "accent" },
    { name: "Scan", pattern: "scan", note: "100 ms / column", tone: "default" },
    { name: "Wave", pattern: "wave", note: "140 ms / 5 frames", tone: "accent" },
    { name: "Flip", pattern: "flip", note: "70 ms / diagonal", tone: "default" },
    { name: "Dither", pattern: "dither", note: "80 ms / bayer", tone: "default" },
    { name: "Blink", pattern: "blink", note: "530 ms / hard cut", tone: "accent" },
  ] as const;
  return (
    <View class="w-full gap-4" testID="pixel-motion-demo">
      <MatrixPanel title="LED frame library / 5x5" note="Orbit / scan / wave / flip / dither / blink">
        <View class="flex-col gap-3">
          {[patterns.slice(0, 3), patterns.slice(3)].map((row) => (
            <View class="flex-row flex-wrap gap-3">
              {row.map((item) => (
                <View class="min-w-[150px] flex-1 gap-2 border border-border bg-background p-3">
                  <View class="flex-row items-center justify-between gap-2">
                    <Text class="font-mono text-[11px] font-bold text-foreground">
                      {item.name}
                    </Text>
                    <Text class="font-mono text-[10px] text-muted-foreground">{item.note}</Text>
                  </View>
                  <View class="h-14 flex-row items-center justify-center">
                    <PixelMotion pattern={item.pattern} size="lg" tone={item.tone} />
                  </View>
                </View>
              ))}
            </View>
          ))}
        </View>
      </MatrixPanel>
      <MatrixPanel
        title="Applied signals"
        note="Fixed cell footprint / rest frame under reduced motion"
      >
        <View class="flex-row flex-wrap items-center gap-6">
          <View class="flex-row items-center gap-2">
            <PixelMotion pattern="orbit" size="xs" tone="accent" />
            <Text class="font-mono text-xs font-bold">Syncing</Text>
          </View>
          <Spinner variant="led" label="building" />
          <View class="flex-row items-center gap-2">
            <PixelMotion pattern="blink" size="sm" tone="accent" />
            <Text class="font-mono text-xs font-bold">Live</Text>
          </View>
        </View>
      </MatrixPanel>
    </View>
  );
}

function AsciiPrimitiveDemo(props: {
  kind: "rule" | "grid" | "dither" | "dots" | "cursor" | "glyph";
}) {
  switch (props.kind) {
    case "rule":
      return (
        <View class="w-full gap-4" testID="core-ascii-rule">
          <MatrixPanel title="Labeled / unlabeled" note="Full width">
            <View class="w-full min-w-0 gap-3 overflow-hidden">
              <AsciiRule label="Stretched" stretch />
              <AsciiRule label="Section" length={12} />
              <AsciiRule length={18} glyph="-" decorative />
            </View>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Glyph / =" note="Printable ASCII only">
              <AsciiRule label="End" length={8} glyph="=" />
            </StateCell>
            <StateCell label="Vertical" note="Divider between groups">
              <View class="h-[88px] flex-row justify-center">
                <AsciiRule orientation="vertical" length={5} />
              </View>
            </StateCell>
            <StateCell label="Labelless" note="Decorative, hidden from AT">
              <AsciiRule length={14} glyph="." decorative />
            </StateCell>
          </View>
        </View>
      );
    case "grid":
      return (
        <View class="w-full gap-4" testID="core-pixel-grid">
          <MatrixPanel title="Dot field / decorative" note="Responsive cell count">
            <View class="w-full min-w-0 overflow-hidden">
              <PixelGrid columns={18} rows={5} glyph="." />
            </View>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Sparse" note="12 x 3">
              <View class="w-full min-w-0 overflow-hidden">
                <PixelGrid columns={12} rows={3} glyph="." />
              </View>
            </StateCell>
            <StateCell label="Dense" note="18 x 4 / hash">
              <View class="w-full min-w-0 overflow-hidden">
                <PixelGrid columns={18} rows={4} glyph="#" />
              </View>
            </StateCell>
            <StateCell label="With content" note="Grid as texture">
              <PixelGrid columns={10} rows={2} glyph="+">
                <Text class="font-mono text-[11px] font-bold">Pixel surface</Text>
              </PixelGrid>
            </StateCell>
          </View>
        </View>
      );
    case "dither":
      return (
        <View class="w-full gap-4" testID="core-dither">
          <MatrixPanel title="Accent / dots" note="Summary surface">
            <DitherSurface pattern="dots" tone="accent" class="w-full">
              <View class="gap-2 p-5">
                <Text class="font-mono text-sm font-bold">Dither surface</Text>
                <Muted>Optional texture for summaries, callouts and terminal headers.</Muted>
              </View>
            </DitherSurface>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Lines / default" note="Quiet background">
              <DitherSurface pattern="lines" class="w-full">
                <View class="p-4">
                  <Text class="font-mono text-xs font-bold">Scanline</Text>
                </View>
              </DitherSurface>
            </StateCell>
            <StateCell label="Checks / danger" note="Attention without color alone">
              <DitherSurface pattern="checks" tone="danger" class="w-full">
                <View class="gap-1 p-4">
                  <Text class="font-mono text-xs font-bold">Unstable</Text>
                  <Muted>Retry the last operation.</Muted>
                </View>
              </DitherSurface>
            </StateCell>
          </View>
        </View>
      );
    case "dots": {
      const columns = 36;
      const rows = 14;
      const dithered = sphereValues(columns, rows, 0);
      const plain: number[] = [];
      for (let y = 0; y < rows; y += 1) {
        for (let x = 0; x < columns; x += 1) {
          const value = dithered[y * columns + x];
          plain.push(Math.round(value * 4) / 4);
        }
      }
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Dot matrix / Braille 2x4, LED & shade" note="Unicode + matrix dot">
            <View class="flex-col gap-4">
              <View class="flex-col gap-4 lg:flex-row">
                <View class="min-w-0 flex-1 gap-2">
                  <Eyebrow>BRAILLE 2x4 / 8x DENSITY</Eyebrow>
                  <DotMatrix
                    columns={columns}
                    rows={rows}
                    values={dithered}
                    mode="braille"
                    tone="accent"
                    accessibilityLabel="Braille 2x4 dot-matrix sphere"
                  />
                </View>
                <View class="min-w-0 flex-1 gap-2">
                  <Eyebrow>LED / FLIP-DOT PIXELS</Eyebrow>
                  <DotMatrix
                    columns={16}
                    rows={8}
                    values={Array.from({ length: 16 * 8 }, (_, idx) => {
                      const x = idx % 16;
                      const y = Math.floor(idx / 16);
                      const wave = Math.sin((x / 15) * Math.PI * 2) * 0.35 + 0.5;
                      return 1 - Math.abs(y / 7 - wave) * 2.2;
                    })}
                    mode="led"
                    tone="accent"
                    accessibilityLabel="LED dot-matrix waveform"
                  />
                </View>
              </View>
              <View class="flex-col gap-4 lg:flex-row">
                <View class="min-w-0 flex-1 gap-2">
                  <Eyebrow>Unicode shade / 4x4 bayer</Eyebrow>
                  <DotMatrix
                    columns={columns}
                    rows={rows}
                    values={dithered}
                    ramp="shade"
                    accessibilityLabel="Unicode shade dot-matrix sphere"
                  />
                </View>
                <View class="min-w-0 flex-1 gap-2">
                  <Eyebrow>Ascii ramp / no dither</Eyebrow>
                  <DotMatrix
                    columns={columns}
                    rows={rows}
                    values={plain}
                    ramp="ascii"
                    dither={false}
                    accessibilityLabel="Quantized ASCII sphere"
                  />
                </View>
              </View>
              <View class="flex-row flex-wrap gap-4">
                <View class="min-w-[220px] flex-1 gap-2 border border-border bg-card p-3">
                  <Eyebrow>Rest / single frame</Eyebrow>
                  <Text class="font-mono text-xs leading-relaxed">{`+----------+
|  REST    |
+----------+
  ##########`}</Text>
                </View>
                <View class="min-w-[220px] flex-1 gap-2 border border-border bg-card p-3">
                  <Eyebrow>Raised / double frame</Eyebrow>
                  <Text class="font-mono text-xs leading-relaxed">{`+==========+
|  RAISED  |
+==========+
  ##########`}</Text>
                </View>
              </View>
              <Muted>
                Dot-matrix is a resolution choice: depth is shaded first, then an ordered threshold
                picks a printable-ASCII glyph. Weight carries elevation: a single frame rests, a double
                frame is raised, and a hard ASCII shadow sits below it.
              </Muted>
            </View>
          </MatrixPanel>
        </View>
      );
    }
    case "cursor":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Cursor modes" note="Static + blink">
            <View class="flex-col gap-4 md:flex-row md:flex-wrap">
              <StateCell label="Block" note="Default terminal cursor">
                <View class="h-8 flex-row items-center gap-2">
                  <Cursor mode="block" />
                  <Text class="font-mono text-xs">READY_</Text>
                </View>
              </StateCell>
              <StateCell label="Block / blink" note="Motion can be disabled">
                <View class="h-8 flex-row items-center gap-2">
                  <Cursor mode="block" blink />
                  <Text class="font-mono text-xs">RUNNING_</Text>
                </View>
              </StateCell>
              <StateCell label="Underscore" note="Quiet inline cursor">
                <View class="h-8 flex-row items-center gap-2">
                  <Cursor mode="underscore" />
                  <Text class="font-mono text-xs">WAITING_</Text>
                </View>
              </StateCell>
              <StateCell label="Bar" note="Insertion point">
                <View class="h-8 flex-row items-center gap-2">
                  <Cursor mode="bar" />
                  <Text class="font-mono text-xs">INSERT_</Text>
                </View>
              </StateCell>
            </View>
          </MatrixPanel>
        </View>
      );
    case "glyph":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Sizes" note="Sm / md / lg">
            <View class="flex-row flex-wrap items-end gap-6">
              <View class="items-center gap-2">
                <PixelIcon name="terminal" size="sm" />
                <Text class="font-mono text-[11px] text-muted-foreground">SM</Text>
              </View>
              <View class="items-center gap-2">
                <PixelIcon name="terminal" size="md" />
                <Text class="font-mono text-[11px] text-muted-foreground">MD</Text>
              </View>
              <View class="items-center gap-2">
                <PixelIcon name="terminal" size="lg" />
                <Text class="font-mono text-[11px] text-muted-foreground">LG</Text>
              </View>
            </View>
          </MatrixPanel>
          <MatrixPanel title="Pixel icon vocabulary" note="Tones + labels">
            <View class="flex-row flex-wrap items-center gap-5">
              <View class="items-center gap-1">
                <PixelIcon name="terminal" size="lg" tone="primary" />
                <Text class="font-mono text-[11px] text-muted-foreground">PROMPT</Text>
              </View>
              <View class="items-center gap-1">
                <PixelIcon name="check" size="lg" />
                <Text class="font-mono text-[11px] text-muted-foreground">CHECK</Text>
              </View>
              <View class="items-center gap-1">
                <PixelIcon name="warning-diamond" size="lg" tone="danger" />
                <Text class="font-mono text-[11px] text-muted-foreground">WARNING</Text>
              </View>
              <View class="items-center gap-1">
                <PixelIcon name="arrow-right" size="lg" tone="muted" />
                <Text class="font-mono text-[11px] text-muted-foreground">ARROW</Text>
              </View>
              <View class="items-center gap-1">
                <PixelIcon name="box" size="lg" />
                <Text class="font-mono text-[11px] text-muted-foreground">BOX</Text>
              </View>
              <View class="items-center gap-1">
                <PixelIcon name="circle" size="lg" />
                <Text class="font-mono text-[11px] text-muted-foreground">DOT</Text>
              </View>
            </View>
          </MatrixPanel>
        </View>
      );
  }
}

function EmptyDemo() {
  return (
    <View class="w-full gap-4">
      <MatrixPanel title="Demo" note="Media / title / description / actions">
        <View class="w-full flex-col gap-6 lg:flex-row">
          <Empty class="flex-1">
            <EmptyHeader>
              <EmptyMedia variant="icon" icon="folder" />
              <EmptyTitle title="No projects yet" />
              <EmptyDescription description="You have not created any projects yet. Get started by creating your first project." />
            </EmptyHeader>
            <EmptyContent>
              <View class="flex-row flex-wrap items-center justify-center gap-2">
                <Button label="Create project" size="sm" />
                <Button label="Import project" size="sm" variant="outline" />
              </View>
            </EmptyContent>
            <Button label="Learn more" variant="link" size="sm" />
          </Empty>
          <Empty class="flex-1 border border-dashed border-border">
            <EmptyHeader>
              <EmptyMedia variant="icon" icon="cloud" />
              <EmptyTitle title="Cloud storage empty" />
              <EmptyDescription description="Upload files to your cloud storage to access them anywhere." />
            </EmptyHeader>
            <EmptyContent>
              <Button label="Upload files" size="sm" variant="outline" />
            </EmptyContent>
          </Empty>
        </View>
      </MatrixPanel>
    </View>
  );
}

function DisplayBasicDemo(props: { kind: string }) {
  const terminal = platform.idiom === "terminal";
  const terminalCompact = terminal && windowSize().width < 720;
  switch (props.kind) {
    case "Alert":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Title and description" note="Icon / semantic tone">
            <View class="gap-3">
              <Alert title="Build ready" tone="success">
                <AlertTitle title="Native runtime ready" />
                <AlertDescription description="Every component compiled and the input loop is listening." />
              </Alert>
              <Alert title="Input required" tone="warning">
                <AlertTitle title="A command needs one more argument" />
                <AlertDescription description="Type a target after BUILD and press Return." />
              </Alert>
              <Alert title="Link down" tone="danger">
                <AlertTitle title="Unable to reach the build runner" />
                <AlertDescription description="ERR 0x2F. Retry after the next render cycle.">
                  <Mono>Check card</Mono>
                  <Mono>Check funds</Mono>
                  <Mono>Check address</Mono>
                </AlertDescription>
              </Alert>
            </View>
          </MatrixPanel>
          <MatrixPanel title="Plain callout" note="No icon / no description">
            <Alert title="Local only">
              <Mono>No remote services are configured for this workspace.</Mono>
            </Alert>
          </MatrixPanel>
          <MatrixPanel title="Structured actions" note="Credential guidance">
            <Alert title="Credential required" tone="warning">
              <AlertTitle title="The model provider needs a fresh token" />
              <AlertDescription description="Connect the provider in Settings, then resume the queued request." />
              <AlertAction accessibilityLabel="Credential actions">
                <Button
                  label="Reconnect provider"
                  size="sm"
                  onPress={() => showToast("Provider", "Credential flow opened.", "info")}
                />
                <Button
                  label="Copy request"
                  size="sm"
                  variant="outline"
                  onPress={() => showToast("Copied", "Pending request copied.", "success")}
                />
              </AlertAction>
            </Alert>
          </MatrixPanel>
        </View>
      );
    case "AlertAction":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Structured actions" note="Credential guidance">
            <Alert title="Credential required" tone="warning">
              <AlertTitle title="The model provider needs a fresh token" />
              <AlertDescription description="Connect the provider in Settings, then resume the queued request." />
              <AlertAction accessibilityLabel="Credential actions">
                <Button
                  label="Reconnect provider"
                  size="sm"
                  onPress={() => showToast("Provider", "Credential flow opened.", "info")}
                />
                <Button
                  label="Copy request"
                  size="sm"
                  variant="outline"
                  onPress={() => showToast("Copied", "Pending request copied.", "success")}
                />
              </AlertAction>
            </Alert>
          </MatrixPanel>
        </View>
      );
    case "AspectRatio":
      if (terminal) {
        return (
          <View class="w-full gap-3">
            <MatrixPanel title="Ratio / fixed media frames" note="Width drives height">
              <View class="w-full flex-row flex-wrap items-center gap-2">
                <View class="min-w-0 flex-1 gap-1 border border-border bg-muted p-2">
                  <Text class="font-mono text-[11px] font-bold text-accent-foreground">16:9</Text>
                  <Text class="font-mono text-[11px] text-muted-foreground">Wide video / slide / preview frame</Text>
                </View>
                <View class="w-24 items-center justify-center border border-border bg-card p-2">
                  <Text class="font-mono text-xs font-bold text-foreground">1:1</Text>
                </View>
              </View>
            </MatrixPanel>
          </View>
        );
      }
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Responsive ratio" note="Width drives height">
            <View class="w-full flex-col items-stretch gap-4 md:flex-row">
              <View class="min-w-0 flex-1">
                <AspectRatio ratio={16 / 9}>
                  <View class="h-full w-full items-center justify-center border border-border bg-muted">
                    <Text class="font-mono text-2xl font-bold tracking-widest text-accent-foreground">16:9</Text>
                  </View>
                </AspectRatio>
              </View>
              <View class="w-full md:w-[180px]">
                <AspectRatio ratio={1}>
                  <View class="h-full w-full items-center justify-center border border-border bg-card">
                    <Text class="font-mono text-xl font-bold tracking-widest">1:1</Text>
                  </View>
                </AspectRatio>
              </View>
            </View>
          </MatrixPanel>
        </View>
      );
    case "Avatar":
      if (terminalCompact) {
        return (
          <View class="w-full gap-3">
            <MatrixPanel title="Demo / fallback and sizes" note="Initials / group / badge">
              <View class="flex-row flex-wrap items-center gap-2">
                <Avatar fallback="AL" alt="Ada Lovelace" />
                <Avatar fallback="CN" alt="@shadcn" />
                <Avatar fallback="LR" alt="@maxleiter" size="sm" />
                <AvatarGroup accessibilityLabel="Contributors">
                  <Avatar fallback="ER" alt="@evilrabbit" />
                </AvatarGroup>
                <Avatar fallback="AY" alt="Avery" size="lg" />
              </View>
              <Text class="font-mono text-[11px] text-muted-foreground">
                Image fallback · initials · group count · status badge · name label
              </Text>
            </MatrixPanel>
          </View>
        );
      }
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Demo" note="Image / fallback / group">
            <View class="flex-row flex-wrap items-center gap-8">
              <Avatar src={AVATAR_PHOTO} alt="Ada Lovelace" fallback="AL" />
              <Avatar fallback="CN" alt="@shadcn" />
              <AvatarGroup accessibilityLabel="Contributors">
                <Avatar fallback="CN" alt="@shadcn" />
                <Avatar fallback="LR" alt="@maxleiter" />
                <Avatar fallback="ER" alt="@evilrabbit" />
              </AvatarGroup>
            </View>
          </MatrixPanel>
          <MatrixPanel title="Sizes" note="Sm 24 / md 32 / lg 40">
            <View class="flex-row flex-wrap items-end gap-5">
              <View class="items-center gap-2">
                <Avatar fallback="CN" alt="@shadcn" size="sm" />
                <Text class="font-mono text-[11px] text-muted-foreground">SM</Text>
              </View>
              <View class="items-center gap-2">
                <Avatar fallback="CN" alt="@shadcn" />
                <Text class="font-mono text-[11px] text-muted-foreground">MD</Text>
              </View>
              <View class="items-center gap-2">
                <Avatar fallback="CN" alt="@shadcn" size="lg" />
                <Text class="font-mono text-[11px] text-muted-foreground">LG</Text>
              </View>
            </View>
          </MatrixPanel>
          <MatrixPanel title="Badge" note="Dot / custom / icon">
            <View class="flex-row flex-wrap items-center gap-6">
              <Avatar fallback="CN" alt="@shadcn" size="sm">
                <AvatarBadge />
              </Avatar>
              <Avatar fallback="CN" alt="@shadcn">
                <AvatarBadge class="bg-secondary text-foreground" />
              </Avatar>
              <Avatar fallback="CN" alt="@shadcn" size="lg">
                <AvatarBadge icon="plus" />
              </Avatar>
            </View>
          </MatrixPanel>
          <MatrixPanel title="Group with count" note="Overlap / ring / count">
            <AvatarGroup accessibilityLabel="Project members">
              <Avatar fallback="CN" alt="@shadcn" />
              <Avatar fallback="LR" alt="@maxleiter" />
              <Avatar fallback="ER" alt="@evilrabbit" />
              <AvatarGroupCount count="+3" />
            </AvatarGroup>
          </MatrixPanel>
        </View>
      );
    case "Badge":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Variants" note="Default / secondary / destructive / outline">
            <View class="flex-row flex-wrap items-center gap-3">
              <Badge label="Badge" />
              <Badge label="Secondary" variant="secondary" />
              <Badge label="Destructive" variant="destructive" />
              <Badge label="Outline" variant="outline" />
            </View>
          </MatrixPanel>
          <MatrixPanel title="With icon and counts" note="Icon before label / counts">
            <View class="flex-row flex-wrap items-center gap-3">
              <Badge label="Verified" variant="secondary" icon="check" />
              <Badge label="8" />
              <Badge label="99" variant="destructive" />
              <Badge label="20+" variant="outline" />
            </View>
          </MatrixPanel>
          <MatrixPanel title="With state dots" note="Terminal draws a visible glyph">
            <View class="flex-row flex-wrap items-center gap-3">
              <Badge label="Live" dot />
              <Badge label="Cached" variant="secondary" dot />
              <Badge label="Review" variant="outline" dot />
            </View>
          </MatrixPanel>
          <MatrixPanel title="With spinner" note="Async status">
            <View class="flex-row flex-wrap items-center gap-3">
              <Badge variant="default">
                <Spinner size="sm" />
                <Text>Syncing</Text>
              </Badge>
              <Badge variant="secondary">
                <Spinner size="sm" />
                <Text>Updating</Text>
              </Badge>
              <Badge variant="outline">
                <Spinner size="sm" />
                <Text>Processing</Text>
              </Badge>
            </View>
          </MatrixPanel>
        </View>
      );
    case "Breadcrumb":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Path / default" note="Current page">
            <Breadcrumb>
              <BreadcrumbList>
                <BreadcrumbItem>
                  <BreadcrumbLink label="root" href="#" />
                </BreadcrumbItem>
                <BreadcrumbItem>
                  <BreadcrumbSeparator />
                </BreadcrumbItem>
                <BreadcrumbItem>
                  <BreadcrumbLink label="components" href="#" />
                </BreadcrumbItem>
                <BreadcrumbItem>
                  <BreadcrumbSeparator symbol="::" />
                </BreadcrumbItem>
                <BreadcrumbItem>
                  <BreadcrumbPage label="breadcrumb" />
                </BreadcrumbItem>
              </BreadcrumbList>
            </Breadcrumb>
          </MatrixPanel>
          <MatrixPanel title="Deep path" note="Wraps at narrow widths">
            <Breadcrumb>
              <BreadcrumbList>
                <BreadcrumbItem>
                  <BreadcrumbLink label="workspace" href="#" />
                </BreadcrumbItem>
                <BreadcrumbItem>
                  <BreadcrumbSeparator />
                </BreadcrumbItem>
                <BreadcrumbItem>
                  <BreadcrumbLink label="charts" href="#" />
                </BreadcrumbItem>
                <BreadcrumbItem>
                  <BreadcrumbSeparator />
                </BreadcrumbItem>
                <BreadcrumbItem>
                  <BreadcrumbLink label="market" href="#" />
                </BreadcrumbItem>
                <BreadcrumbItem>
                  <BreadcrumbSeparator />
                </BreadcrumbItem>
                <BreadcrumbItem>
                  <BreadcrumbPage label="revenue" />
                </BreadcrumbItem>
              </BreadcrumbList>
            </Breadcrumb>
          </MatrixPanel>
          <MatrixPanel
            title="Long path"
            note="Middle truncation keeps the first segment + … + last two · hover shows the full path"
          >
            <View class="w-full max-w-[560px] gap-2">
              <Breadcrumb
                path="~/code/nsh-glyph/crates/ui/src/agent/settings_list.rs"
                copyable
                onCopy={(event) => showToast("Copied", event.path, "success")}
                onNavigate={(event) => showToast("Open", event.path, "info")}
              />
              <Text class="font-mono text-[11px] text-muted-foreground">
                Focus the copy control or click Copy; feedback reads [OK] Copied for 1.5s.
              </Text>
            </View>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Unreachable" note="[!] + reason, no navigation">
              <Breadcrumb
                path="root/archive/2025/report.md"
                unreachable="archive"
                unreachableReason="Directory no longer exists"
                copyable
                onCopy={(event) => showToast("Copied", event.path, "success")}
              />
            </StateCell>
            <StateCell label="Single segment" note="File name only">
              <Breadcrumb
                path="README.md"
                copyable
                onCopy={(event) => showToast("Copied", event.path, "success")}
              />
            </StateCell>
            <StateCell label="Explicit parts" note="Unreachable link">
              <Breadcrumb>
                <BreadcrumbList>
                  <BreadcrumbItem>
                    <BreadcrumbLink label="root" href="#" />
                  </BreadcrumbItem>
                  <BreadcrumbItem>
                    <BreadcrumbSeparator />
                  </BreadcrumbItem>
                  <BreadcrumbItem>
                    <BreadcrumbLink
                      label="deleted-folder"
                      href="#"
                      unreachable
                      unreachableReason="Removed in the last commit"
                    />
                  </BreadcrumbItem>
                  <BreadcrumbItem>
                    <BreadcrumbSeparator />
                  </BreadcrumbItem>
                  <BreadcrumbItem>
                    <BreadcrumbPage label="file.md" />
                  </BreadcrumbItem>
                </BreadcrumbList>
              </Breadcrumb>
            </StateCell>
          </View>
        </View>
      );
    case "Card":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Default" note="Header / content / footer">
            <Card class="w-full max-w-[480px]">
              <CardHeader
                action={
                  <CardAction>
                    <Button
                      label="Sign up"
                      variant="ghost"
                      size="sm"
                      onPress={() => showToast("Sign up", "Switched to account registration.", "info")}
                    />
                  </CardAction>
                }
              >
                <CardTitle text="Login to your account" />
                <CardDescription text="Enter your email below to login to your account." />
              </CardHeader>
              <CardContent>
                <View class="gap-4">
                  <Field label="Email" description="Used for build notifications.">
                    <Input placeholder="you@example.com" accessibilityLabel="Email" />
                  </Field>
                  <View class="gap-2">
                    <View class="flex-row items-center justify-between gap-2">
                      <Label label="Password" />
                      <Button
                        label="Forgot your password?"
                        variant="link"
                        size="xs"
                        onPress={() =>
                          showToast("Password reset", "Reset link selected.", "info")
                        }
                      />
                    </View>
                    <Input placeholder="password" masked accessibilityLabel="Password" />
                  </View>
                </View>
              </CardContent>
              <CardFooter class="flex-col">
                <Button
                  label="Login"
                  class="w-full"
                  onPress={() => showToast("Signed in", "Session authenticated.", "success")}
                />
                <Button
                  label="Login with Google"
                  variant="outline"
                  class="w-full"
                  onPress={() => showToast("OAuth", "Continue with Google selected.", "info")}
                />
              </CardFooter>
            </Card>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Title / description" note="Composable parts">
              <Card class="w-full">
                <CardHeader>
                  <CardTitle text="Build 042" />
                  <CardDescription text="Web bundle metadata and verification state." />
                </CardHeader>
                <CardContent>
                  <StatusLine label="Size" value="14.9 MB" tone="muted" />
                  <StatusLine label="State" value="Ready" tone="success" />
                </CardContent>
                <CardFooter>
                  <Button
                    label="Open log"
                    variant="ascii"
                    size="sm"
                    onPress={() => showToast("Build 042", "Opened bundle verification log.", "info")}
                  />
                </CardFooter>
              </Card>
            </StateCell>
            <StateCell label="Actionable" note="Header action + footer">
              <Card class="w-full">
                <CardHeader
                  action={
                    <CardAction>
                      <Badge label="3" variant="destructive" />
                    </CardAction>
                  }
                >
                  <CardTitle text="Pending checks" />
                  <CardDescription text="Three components changed since the last verified build." />
                </CardHeader>
                <CardContent>
                  <Muted>Three components changed since the last verified build.</Muted>
                </CardContent>
                <CardFooter>
                  <Button
                    label="Run checks"
                    size="sm"
                    onPress={() => showToast("Checks queued", "Running 3 pending checks.", "info")}
                  />
                  <Button
                    label="Review"
                    variant="outline"
                    size="sm"
                    onPress={() => showToast("Review", "Opened diff for 3 components.", "info")}
                  />
                </CardFooter>
              </Card>
            </StateCell>
          </View>
        </View>
      );
    case "Item":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Structured rows" note="Media / title / META / action">
            <ItemGroup>
              <Item>
                <ItemMedia>
                  <PixelIcon name="box" size="md" tone="primary" />
                </ItemMedia>
                <ItemContent>
                  <ItemTitle text="Core runtime" />
                  <ItemDescription text="native renderer / input / platform adapters" />
                </ItemContent>
                <ItemActions>
                  <Badge label="running" variant="accent" />
                </ItemActions>
              </Item>
              <ItemSeparator />
              <Item selected>
                <ItemMedia>
                  <PixelIcon name="code" size="md" />
                </ItemMedia>
                <ItemContent>
                  <ItemTitle text="ASCII components" />
                  <ItemDescription text="display / forms / navigation" />
                </ItemContent>
                <ItemActions>
                  <Badge label="selected" />
                </ItemActions>
              </Item>
              <ItemSeparator />
              <Item disabled>
                <ItemMedia>
                  <PixelIcon name="circle" size="md" tone="muted" />
                </ItemMedia>
                <ItemContent>
                  <ItemTitle text="Overlay batch" />
                  <ItemDescription text="queued for the next review pass" />
                </ItemContent>
                <ItemActions>
                  <Badge label="pending" variant="outline" />
                </ItemActions>
              </Item>
            </ItemGroup>
          </MatrixPanel>
          <MatrixPanel title="Selectable cards" note="Two lines / badge / keyboard">
            <ItemGroup>
              <Item
                variant="card"
                density="compact"
                pressable
                selected={selectedConfig() === "local"}
                accessibilityLabel="Local workspace connection"
                onPress={() => selectedConfig.set("local")}
              >
                <ItemContent>
                  <ItemTitle text="Local workspace — development connection" truncate />
                  <ItemDescription
                    text="Ships with the app, no credentials, bounded to this machine."
                    maxLines={2}
                  />
                </ItemContent>
                <ItemActions>
                  <Badge
                    label={selectedConfig() === "local" ? "DEFAULT" : "SELECT"}
                    variant={selectedConfig() === "local" ? "default" : "outline"}
                  />
                </ItemActions>
              </Item>
              <Item
                variant="card"
                density="compact"
                pressable
                selected={selectedConfig() === "remote"}
                accessibilityLabel="Remote sandbox connection"
                onPress={() => selectedConfig.set("remote")}
              >
                <ItemContent>
                  <ItemTitle text="Remote sandbox" />
                  <ItemDescription text="Isolated runner with network access." />
                </ItemContent>
                <ItemActions>
                  <Badge
                    label={selectedConfig() === "remote" ? "DEFAULT" : "SELECT"}
                    variant={selectedConfig() === "remote" ? "default" : "outline"}
                  />
                </ItemActions>
              </Item>
              <Item
                variant="card"
                density="compact"
                pressable
                disabled
                accessibilityLabel="Enterprise connection, unavailable"
              >
                <ItemContent>
                  <ItemTitle text="Enterprise runner" />
                  <ItemDescription text="Unavailable until the workspace token is renewed." />
                </ItemContent>
                <ItemActions>
                  <Badge label="LOCKED" variant="outline" />
                </ItemActions>
              </Item>
            </ItemGroup>
            <Text class="mt-2 font-mono text-[11px] text-muted-foreground">
              {`SELECTED / ${selectedConfig()}`}
            </Text>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Actionable" note="Trailing controls">
              <ItemGroup>
                <Item>
                  <ItemMedia>
                    <PixelIcon name="terminal" size="md" tone="primary" />
                  </ItemMedia>
                  <ItemContent>
                    <ItemTitle text="Web bundle" />
                    <ItemDescription text="14.9 MB / ready" />
                  </ItemContent>
                  <ItemActions>
                    <Button
                      label="Open"
                      size="sm"
                      variant="outline"
                      onPress={() => showToast("Web bundle", "Opened 14.9 MB build output.", "info")}
                    />
                  </ItemActions>
                </Item>
              </ItemGroup>
            </StateCell>
            <StateCell label="Plain" note="Minimal content">
              <ItemGroup>
                <Item>
                  <ItemContent>
                    <ItemTitle text="System logs" />
                    <ItemDescription text="12 entries / latest 12:04" />
                  </ItemContent>
                </Item>
              </ItemGroup>
            </StateCell>
          </View>
        </View>
      );
    case "Kbd":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Demo" note="Unicode / grouped keys">
            <View class="gap-4">
              <KbdGroup>
                <Kbd label="⌘" />
                <Kbd label="⇧" />
                <Kbd label="⌥" />
                <Kbd label="⌃" />
              </KbdGroup>
              <KbdGroup>
                <Kbd label="⏎" />
                <Kbd label="⌫" />
                <Kbd label="↑" />
                <Kbd label="↓" />
                <Kbd label="←" />
                <Kbd label="→" />
              </KbdGroup>
              <KbdGroup>
                <Kbd label="CMD" />
                <Kbd label="Shift" />
                <Kbd label="Opt" />
                <Kbd label="Ctrl" />
              </KbdGroup>
              <KbdGroup>
                <Kbd label="Ctrl" />
                <Text class="text-xs text-muted-foreground">+</Text>
                <Kbd label="B" />
              </KbdGroup>
            </View>
          </MatrixPanel>
          <MatrixPanel title="Group" note="Inline shortcut">
            <View class="flex-row flex-wrap items-center gap-2">
              <Text class="text-sm text-muted-foreground">Use</Text>
              <KbdGroup>
                <Kbd label="Ctrl + B" />
                <Kbd label="Ctrl + K" />
              </KbdGroup>
              <Text class="text-sm text-muted-foreground">to open the command palette</Text>
            </View>
          </MatrixPanel>
          <MatrixPanel title="Buttons" note="Keys inside actions">
            <View class="flex-row flex-wrap items-center gap-3">
              <Button label="Accept" variant="outline" size="sm">
                <Kbd label="Enter" />
              </Button>
              <Button label="Cancel" variant="outline" size="sm">
                <Kbd label="ESC" />
              </Button>
              <Button label="Submit" variant="outline" size="sm">
                <Kbd label="⏎" />
              </Button>
            </View>
          </MatrixPanel>
        </View>
      );
    case "Label":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Associated label" note="Above control">
            <View class="w-full max-w-[480px]">
              <Label label="Project name" required>
                <Input defaultValue="nsh-glyph" accessibilityLabel="Project name" />
              </Label>
            </View>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Optional" note="No required marker">
              <View class="w-full gap-1.5">
                <Label label="Description" />
                <Input placeholder="Optional note" accessibilityLabel="Description" />
              </View>
            </StateCell>
            <StateCell label="Disabled" note="Muted but legible">
              <View class="w-full gap-1.5">
                <Label label="Read only" disabled />
                <Input defaultValue="locked" readonly accessibilityLabel="Read only" />
              </View>
            </StateCell>
          </View>
        </View>
      );
    case "Pagination":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Page window" note={`PAGE ${page()} OF 12`}>
            <Pagination
              page={page()}
              totalPages={12}
              accessibilityLabel="Data pages"
              onChange={(event) => page.set(event.page)}
            />
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Compact" note="Previous / next only">
              <Pagination page={4} totalPages={8} compact accessibilityLabel="Compact pages" />
            </StateCell>
            <StateCell label="Disabled" note="Inert pagination">
              <Pagination page={2} totalPages={5} disabled accessibilityLabel="Disabled pages" />
            </StateCell>
          </View>
        </View>
      );
    case "Progress":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title={`Controlled / ${progress()}%`} note="Determinate">
            <View class="gap-3">
              <Progress value={progress()} accessibilityLabel="Build progress" />
              <View class="flex-row flex-wrap gap-2">
                <Button label="-10" size="sm" variant="outline" onPress={() => progress.update((v) => Math.max(0, v - 10))} />
                <Button label="+10" size="sm" variant="outline" onPress={() => progress.update((v) => Math.min(100, v + 10))} />
                <Button label="Reset" size="sm" variant="ascii" onPress={() => progress.set(0)} />
              </View>
            </View>
          </MatrixPanel>
          <MatrixPanel title="Indeterminate" note="Extent unknown">
            <View class="gap-3">
              <Progress indeterminate accessibilityLabel="Indexing workspace" />
              <Progress value={82} accessibilityLabel="Uploading bundle">
                <Text class="font-mono text-[11px] font-bold text-muted-foreground">82%</Text>
              </Progress>
            </View>
          </MatrixPanel>
          <MatrixPanel
            title="Review progress"
            note="Right-side label slot · screen reader reads the count · complete guides to Git"
          >
            <View class="w-full max-w-[560px] gap-3">
              {reviewCount() > 0 ? (
                <Progress
                  value={(reviewCount() / reviewTotal()) * 100}
                  accessibilityLabel={`${reviewCount()} of ${reviewTotal()} files reviewed`}
                >
                  <Text
                    class={`font-mono text-[11px] tabular-nums ${
                      reviewCount() >= reviewTotal()
                        ? "font-bold text-primary"
                        : "text-muted-foreground"
                    }`}
                  >
                    {reviewReason()
                      ? reviewReason()!
                      : reviewCount() >= reviewTotal()
                        ? `${reviewCount()} of ${reviewTotal()} files reviewed · Ready to commit → Git`
                        : `${reviewCount()} of ${reviewTotal()} files reviewed`}
                  </Text>
                </Progress>
              ) : (
                <Text class="font-mono text-[11px] text-muted-foreground">
                  0 files reviewed — hidden by the caller.
                </Text>
              )}
              <View class="flex-row flex-wrap items-center gap-2">
                <Button
                  label="Mark next"
                  size="xs"
                  variant="outline"
                  onPress={() => {
                    reviewCount.set(Math.min(reviewTotal(), reviewCount() + 1));
                    reviewReason.set(null);
                  }}
                />
                <Button
                  label="Complete"
                  size="xs"
                  variant="outline"
                  onPress={() => {
                    reviewCount.set(reviewTotal());
                    reviewReason.set(null);
                  }}
                />
                <Button
                  label="New changes"
                  size="xs"
                  variant="outline"
                  onPress={() => {
                    reviewCount.set(1);
                    reviewReason.set("New changes in src/ui/agent/new.rs · review reset to 1 of 3");
                  }}
                />
                <Button
                  label="Hide at zero"
                  size="xs"
                  variant="ghost"
                  onPress={() => {
                    reviewCount.set(0);
                    reviewReason.set(null);
                  }}
                />
              </View>
            </View>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="In progress" note="Label sits on the right in GUI">
              <Progress value={66} accessibilityLabel="2 of 3 files reviewed">
                <Text class="font-mono text-[11px] tabular-nums text-muted-foreground">
                  2 of 3 files reviewed
                </Text>
              </Progress>
            </StateCell>
            <StateCell label="Complete" note="Full bar + guidance">
              <Progress value={100} accessibilityLabel="3 of 3 files reviewed">
                <Text class="font-mono text-[11px] font-bold tabular-nums text-primary">
                  3 of 3 · Ready to commit → Git
                </Text>
              </Progress>
            </StateCell>
            <StateCell label="Interrupted" note="Value drops back + reason">
              <Progress value={33} accessibilityLabel="1 of 3 files reviewed">
                <Text class="font-mono text-[11px] text-muted-foreground">
                  1 of 3 · new changes in src/lib.rs
                </Text>
              </Progress>
            </StateCell>
          </View>
          <MatrixPanel
            title={`Budget / ${budgetUsed().toFixed(2)} of ${budgetLimit().toFixed(2)}`}
            note="normal < 80% · warning ≥ 80% · exceeded > limit · no fake track without a limit"
          >
            <View class="w-full max-w-[620px] gap-3">
              <Progress
                used={budgetUsed()}
                limit={budgetLimit()}
                formatValue="${value}"
                accessibilityLabel="Monthly budget"
                action={
                  <Button
                    label="Set limit"
                    size="xs"
                    variant="outline"
                    onPress={() => budgetLog.set("SET LIMIT / host opens budget settings")}
                  />
                }
              />
              <View class="flex-row flex-wrap items-center gap-2">
                <Button
                  label="-$2"
                  size="xs"
                  variant="outline"
                  onPress={() => {
                    budgetUsed.update((value) => Math.max(0, Number((value - 2).toFixed(2))));
                    budgetLog.set(`BUDGET / ${budgetUsed().toFixed(2)}`);
                  }}
                />
                <Button
                  label="+$2"
                  size="xs"
                  variant="outline"
                  onPress={() => {
                    budgetUsed.update((value) => Number((value + 2).toFixed(2)));
                    budgetLog.set(`BUDGET / ${budgetUsed().toFixed(2)}`);
                  }}
                />
                <Button
                  label="80% threshold"
                  size="xs"
                  variant="outline"
                  onPress={() => {
                    budgetUsed.set(16);
                    budgetLog.set("BUDGET / 80% warning threshold");
                  }}
                />
                <Button
                  label="Exceeded"
                  size="xs"
                  variant="outline"
                  onPress={() => {
                    budgetUsed.set(20.6);
                    budgetLog.set("BUDGET / exceeded by $0.60");
                  }}
                />
                <Button
                  label="Reset"
                  size="xs"
                  variant="ghost"
                  onPress={() => {
                    budgetUsed.set(12.4);
                    budgetLimit.set(20);
                    budgetLog.set("BUDGET / reset");
                  }}
                />
              </View>
              <Mono>{budgetLog()}</Mono>
            </View>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Normal" note="62% of $20.00">
              <Progress used={12.4} limit={20} formatValue="${value}" accessibilityLabel="Normal budget" />
            </StateCell>
            <StateCell label="Warning" note="[~] at ≥ 80%">
              <Progress used={16} limit={20} formatValue="${value}" accessibilityLabel="Warning budget" />
            </StateCell>
            <StateCell label="Exceeded" note="[!] over limit $0.60">
              <Progress used={20.6} limit={20} formatValue="${value}" accessibilityLabel="Exceeded budget" />
            </StateCell>
          </View>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="No limit" note="Used only, no fake track">
              <Progress used={12.4} formatValue="${value}" accessibilityLabel="Unlimited budget" />
            </StateCell>
            <StateCell label="Limit unknown" note="[i] Limit —">
              <Progress
                used={12.4}
                limitKnown={false}
                formatValue="${value}"
                accessibilityLabel="Unknown budget limit"
              />
            </StateCell>
            <StateCell label="Empty" note="0%">
              <Progress used={0} limit={20} formatValue="${value}" accessibilityLabel="Empty budget" />
            </StateCell>
          </View>
          <StateCell label="Disabled" note="Grey + reason, no action">
            <Progress
              used={12.4}
              limit={20}
              formatValue="${value}"
              disabled
              disabledReason="Budget tracking is paused for this workspace"
              accessibilityLabel="Disabled budget"
            />
          </StateCell>
        </View>
      );
    case "AsciiMeter":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Text meter / 24 cells" note={`Value ${progress()}%`}>
            <View class="gap-3">
              <AsciiMeter value={progress()} width={24} accessibilityLabel="Build progress" />
              <Muted>Copyable, selectable and still announced as a progress bar.</Muted>
            </View>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Short / 12" note="Dense status rows">
              <AsciiMeter value={33} width={12} accessibilityLabel="Short meter" />
            </StateCell>
            <StateCell label="Complete" note="100%">
              <AsciiMeter value={100} width={16} accessibilityLabel="Complete meter" />
            </StateCell>
          </View>
        </View>
      );
    case "Separator":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Horizontal" note="Quiet division">
            <View class="gap-4">
              <Text class="font-mono text-xs">ABOVE</Text>
              <Separator />
              <Text class="font-mono text-xs">BELOW</Text>
            </View>
          </MatrixPanel>
          <MatrixPanel title="Vertical" note="Between inline groups">
            <View class="h-[52px] flex-row items-stretch gap-4">
              <View class="flex-1 justify-center">
                <Text class="font-mono text-xs">BEFORE</Text>
              </View>
              <Separator orientation="vertical" />
              <View class="flex-1 justify-center">
                <Text class="font-mono text-xs">AFTER</Text>
              </View>
            </View>
          </MatrixPanel>
        </View>
      );
    case "Skeleton":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Demo" note="Avatar / two lines">
            <View class="flex-row items-center gap-4">
              <Skeleton class="h-12 w-12 shrink-0" />
              <View class="flex-1 gap-2">
                <Skeleton class="h-4 w-full max-w-[250px]" />
                <Skeleton class="h-4 w-full max-w-[200px]" />
              </View>
            </View>
          </MatrixPanel>
          <MatrixPanel title="Card" note="Media / title / description">
            <View class="gap-3">
              <Skeleton class="h-[125px] w-[250px] max-w-full" />
              <View class="gap-2">
                <Skeleton class="h-4 w-[250px] max-w-full" />
                <Skeleton class="h-4 w-[200px] max-w-full" />
              </View>
            </View>
          </MatrixPanel>
        </View>
      );
    case "Spinner":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Sizes" note="16 / 24 / 32 Px">
            <View class="flex-row flex-wrap items-center gap-6">
              <Spinner label="syncing" size="sm" />
              <Spinner label="loading" />
              <Spinner label="deploying" size="lg" />
            </View>
          </MatrixPanel>
          <MatrixPanel title="Frame families" note="5 Indicator families">
            <View class="flex-row flex-wrap items-center gap-6">
              <Spinner label="braille" />
              <Spinner variant="matrix" label="matrix" />
              <Spinner variant="dots" label="dots" />
              <Spinner variant="led" label="led" />
              <Spinner variant="ascii" label="ascii" />
            </View>
          </MatrixPanel>
          <StateCell label="In context" note="Inline activity">
            <View class="flex-row flex-wrap items-center justify-between gap-3">
              <Text class="font-mono text-xs">Bundle 14.9 MB</Text>
              <Spinner label="verifying" size="sm" />
            </View>
          </StateCell>
          <StateCell label="Spoken label" note="Announces without drawing text">
            <View class="flex-row flex-wrap items-center gap-3">
              <Spinner accessibilityLabel="Background sync in progress" size="sm" />
              <Text class="font-mono text-xs text-muted-foreground">
                Glyph only / screen-reader name
              </Text>
            </View>
          </StateCell>
        </View>
      );
    case "Table":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Build jobs" note="Stable rows + headers">
            <Table accessibilityLabel="Build process table">
              <TableHeader>
                <TableRow>
                  <TableHead text="ID" />
                  <TableHead text="Module" />
                  <TableHead text="State" />
                </TableRow>
              </TableHeader>
              <TableBody>
                <TableRow>
                  <TableCell>
                    <Text class="font-mono text-xs font-bold text-accent-foreground">001</Text>
                  </TableCell>
                  <TableCell>
                    <Text class="font-mono text-xs font-bold">core</Text>
                  </TableCell>
                  <TableCell>
                    <View class="gap-2">
                      <Badge label="running" variant="outline" />
                      <Progress value={82} accessibilityLabel="Core progress" />
                    </View>
                  </TableCell>
                </TableRow>
                <TableRow>
                  <TableCell>
                    <Text class="font-mono text-xs font-bold text-accent-foreground">002</Text>
                  </TableCell>
                  <TableCell>
                    <Text class="font-mono text-xs font-bold">ascii</Text>
                  </TableCell>
                  <TableCell>
                    <View class="gap-2">
                      <Badge label="ready" variant="accent" />
                      <Progress value={100} accessibilityLabel="ASCII progress" />
                    </View>
                  </TableCell>
                </TableRow>
                <TableRow>
                  <TableCell>
                    <Text class="font-mono text-xs font-bold text-accent-foreground">003</Text>
                  </TableCell>
                  <TableCell>
                    <Text class="font-mono text-xs font-bold">forms</Text>
                  </TableCell>
                  <TableCell>
                    <View class="gap-2">
                      <Badge label="error" variant="destructive" />
                      <Progress value={12} accessibilityLabel="Forms progress" />
                    </View>
                  </TableCell>
                </TableRow>
              </TableBody>
              <TableCaption>
                <Text class="font-mono text-[11px] text-muted-foreground">
                  {"Build jobs / updated 12:04"}
                </Text>
              </TableCaption>
            </Table>
          </MatrixPanel>
          <MatrixPanel title="Compact table" note="Dense metadata">
            <Table accessibilityLabel="Package table">
              <TableHeader>
                <TableRow>
                  <TableHead text="Package" />
                  <TableHead text="Version" />
                </TableRow>
              </TableHeader>
              <TableBody>
                <TableRow>
                  <TableCell>
                    <Text class="font-mono text-xs">nsh-glyph</Text>
                  </TableCell>
                  <TableCell>
                    <Text class="font-mono text-xs">0.1.0</Text>
                  </TableCell>
                </TableRow>
                <TableRow>
                  <TableCell>
                    <Text class="font-mono text-xs">nsh-base</Text>
                  </TableCell>
                  <TableCell>
                    <Text class="font-mono text-xs">0.9.0</Text>
                  </TableCell>
                </TableRow>
              </TableBody>
            </Table>
          </MatrixPanel>
        </View>
      );
    case "StatusLine":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Runtime / status" note="One line per signal">
            <View class="gap-1">
              <StatusLine label="Engine" value="Ready" tone="success" />
              <StatusLine label="Input" value="Listening" tone="active" />
              <StatusLine label="Network" value="Local only" tone="muted" />
              <StatusLine label="Queue" value="03 Jobs" tone="warning" />
              <StatusLine label="Assets" value="Missing" tone="danger" />
            </View>
          </MatrixPanel>
          <MatrixPanel title="Summary row" note="Composed status strip">
            <View class="flex-col gap-2 md:flex-row">
              <View class="flex-1">
                <StatusLine label="Build" value="14.9 MB" tone="success" />
              </View>
              <View class="flex-1">
                <StatusLine label="Tests" value="25 Pass" tone="active" />
              </View>
              <View class="flex-1">
                <StatusLine label="Warnings" value="00" tone="muted" />
              </View>
            </View>
          </MatrixPanel>
        </View>
      );
    default:
      return null;
  }
}

function ButtonGroupDemo() {
  return (
    <View class="w-full gap-4">
      <MatrixPanel title="Joined actions" note="Collapsed interior borders">
        <View class="flex-row flex-wrap items-center gap-4">
          <ButtonGroup accessibilityLabel="Document controls">
            <Button label="Back" variant="outline" size="sm" />
            <Button label="Save" variant="outline" size="sm" />
            <Button label="Run" variant="outline" size="sm" />
          </ButtonGroup>
          <ButtonGroup accessibilityLabel="Format controls">
            <ButtonGroupText label="Fmt" />
            <Button label="B" variant="outline" size="sm" />
            <Button label="I" variant="outline" size="sm" />
            <Button label="U" variant="outline" size="sm" />
          </ButtonGroup>
        </View>
      </MatrixPanel>
      <MatrixPanel title="Sizes" note="Set size on the items">
        <View class="flex-row flex-wrap items-end gap-4">
          <ButtonGroup accessibilityLabel="Extra small actions">
            <Button label="Cut" variant="outline" size="xs" />
            <Button label="Copy" variant="outline" size="xs" />
            <Button label="Paste" variant="outline" size="xs" />
          </ButtonGroup>
          <ButtonGroup accessibilityLabel="Small actions">
            <Button label="Cut" variant="outline" size="sm" />
            <Button label="Copy" variant="outline" size="sm" />
            <Button label="Paste" variant="outline" size="sm" />
          </ButtonGroup>
          <ButtonGroup accessibilityLabel="Default actions">
            <Button label="Cut" variant="outline" />
            <Button label="Copy" variant="outline" />
            <Button label="Paste" variant="outline" />
          </ButtonGroup>
          <ButtonGroup accessibilityLabel="Large actions">
            <Button label="Cut" variant="outline" size="lg" />
            <Button label="Copy" variant="outline" size="lg" />
            <Button label="Paste" variant="outline" size="lg" />
          </ButtonGroup>
        </View>
      </MatrixPanel>
      <MatrixPanel title="Input and separator" note="One shared frame">
        <View class="flex-row flex-wrap items-center gap-4">
          <ButtonGroup class="w-64" accessibilityLabel="Search group">
            <Input placeholder="Search components" accessibilityLabel="Search components" />
            <Button label="Go" />
          </ButtonGroup>
          <ButtonGroup accessibilityLabel="Split actions">
            <Button label="Copy" variant="secondary" size="sm" />
            <ButtonGroupSeparator />
            <Button label="Paste" variant="secondary" size="sm" />
          </ButtonGroup>
        </View>
      </MatrixPanel>
      <View class="w-full flex-col gap-4 md:flex-row">
        <StateCell label="Vertical" note="Stacked joined items">
          <ButtonGroup orientation="vertical" accessibilityLabel="Vertical navigation">
            <Button label="Up" variant="outline" size="sm" />
            <Button label="Down" variant="outline" size="sm" />
          </ButtonGroup>
        </StateCell>
        <StateCell label="Disabled items" note="Group stays visually joined">
          <ButtonGroup accessibilityLabel="Disabled group">
            <Button label="Save" variant="outline" size="sm" disabled />
            <Button label="Ship" variant="outline" size="sm" disabled />
          </ButtonGroup>
        </StateCell>
      </View>
    </View>
  );
}

function ToggleDemo(props: { group: boolean }) {
  if (props.group) {
    return (
      <View class="w-full gap-4">
        <MatrixPanel title="Multiple selection" note="Icon + label / controlled">
          <ToggleGroup
            type="multiple"
            variant="outline"
            value={toggleGroup()}
            onValueChange={(event) => toggleGroup.set(event.value)}
          >
            <ToggleGroupItem value="grid" icon="grid-2x2-2" label="Grid" />
            <ToggleGroupItem value="ascii" icon="terminal" label="ASCII" />
            <ToggleGroupItem value="motion" icon="play" label="Motion" />
          </ToggleGroup>
        </MatrixPanel>
        <MatrixPanel title="Segmented single mode" note="Ink fill / arrow keys / disabled reason">
          <View class="flex-row flex-wrap items-center gap-4">
            <ToggleGroup
              type="single"
              variant="segmented"
              value={segmentedMode()}
              onValueChange={(event) => segmentedMode.set(event.value)}
            >
              <ToggleGroupItem value="plan" label="Plan" />
              <ToggleGroupItem value="act" label="Act" dot />
              <ToggleGroupItem
                value="goal"
                label="Goal"
                description="Not enabled for this workspace"
                disabled
              />
            </ToggleGroup>
            <Mono>{`MODE / ${segmentedMode().join(",") || "none"}`}</Mono>
          </View>
        </MatrixPanel>
        <MatrixPanel
          title="VerbositySwitch"
          note="Three-step single select · caption below · ←→ keys"
        >
          <View class="w-full gap-4">
            <View class="flex-row flex-wrap items-start gap-4">
              <ToggleGroup
                type="single"
                variant="segmented"
                size="sm"
                showDescription
                disabled={verbosityLocked()}
                value={verbosity()}
                onValueChange={(event) => {
                  verbosity.set(event.value);
                  verbosityLog.set(`VERBOSITY / ${event.value.join(",") || "none"}`);
                }}
              >
                <ToggleGroupItem
                  value="concise"
                  label="Concise"
                  description="Collapse tool output and thinking"
                />
                <ToggleGroupItem
                  value="standard"
                  label="Standard"
                  description="Default tool output and thinking"
                />
                <ToggleGroupItem
                  value="full"
                  label="Full"
                  description="Show all tool output and thinking"
                />
              </ToggleGroup>
              <Button
                label={verbosityLocked() ? "Unlock session" : "Lock session"}
                size="xs"
                variant="outline"
                onPress={() => {
                  const next = !verbosityLocked();
                  verbosityLocked.set(next);
                  verbosityLog.set(
                    next
                      ? "LOCK / current session is running · verbosity locked"
                      : `UNLOCK / ${verbosity().join(",")}`,
                  );
                }}
              />
              <Mono>{verbosityLog()}</Mono>
            </View>
            {verbosityLocked() ? (
              <Text class="font-mono text-[11px] text-muted-foreground">
                [i] Current session is running — verbosity can change when the turn finishes.
              </Text>
            ) : null}
            <View class="w-full flex-col gap-4 md:flex-row">
              <StateCell label="Narrow wrap" note="No overflow at 200px">
                <View class="w-full max-w-[200px] border border-border bg-background p-2">
                  <ToggleGroup
                    type="single"
                    variant="segmented"
                    size="sm"
                    value={verbosity()}
                    onValueChange={(event) => {
                      verbosity.set(event.value);
                      verbosityLog.set(`VERBOSITY / ${event.value.join(",") || "none"}`);
                    }}
                  >
                    <ToggleGroupItem value="concise" label="Concise" />
                    <ToggleGroupItem value="standard" label="Standard" />
                    <ToggleGroupItem value="full" label="Full" />
                  </ToggleGroup>
                </View>
              </StateCell>
              <StateCell label="Disabled item" note="Greyed + reason">
                <ToggleGroup
                  type="single"
                  variant="segmented"
                  size="sm"
                  defaultValue={["standard"]}
                >
                  <ToggleGroupItem value="concise" label="Concise" />
                  <ToggleGroupItem value="standard" label="Standard" />
                  <ToggleGroupItem
                    value="full"
                    label="Full"
                    description="Current session is running"
                    disabled
                  />
                </ToggleGroup>
              </StateCell>
            </View>
          </View>
        </MatrixPanel>
        <View class="w-full flex-col gap-4 md:flex-row">
          <StateCell label="Single / icon-only" note="Alignment with spoken labels">
            <ToggleGroup type="single" defaultValue={["left"]} orientation="horizontal">
              <ToggleGroupItem value="left" icon="text-align-left" accessibilityLabel="Align left" />
              <ToggleGroupItem value="center" icon="text-align-center" accessibilityLabel="Align center" />
              <ToggleGroupItem value="right" icon="text-align-right" accessibilityLabel="Align right" />
            </ToggleGroup>
          </StateCell>
          <StateCell label="Disabled item" note="Remaining options stay live">
            <ToggleGroup type="multiple" defaultValue={["bookmark"]}>
              <ToggleGroupItem value="bookmark" icon="bookmark" label="Bookmark" disabled />
              <ToggleGroupItem value="heart" icon="heart" label="Heart" />
            </ToggleGroup>
          </StateCell>
        </View>
        <View class="w-full flex-col gap-4 md:flex-row">
          <StateCell label="Extra small" note="24-point controls">
            <ToggleGroup type="multiple" size="xs" defaultValue={["bookmark"]}>
              <ToggleGroupItem value="bookmark" icon="bookmark" label="Bookmark" />
              <ToggleGroupItem value="heart" icon="heart" label="Heart" />
            </ToggleGroup>
          </StateCell>
          <StateCell label="Small" note="32-point controls">
            <ToggleGroup type="multiple" size="sm" defaultValue={["bookmark"]}>
              <ToggleGroupItem value="bookmark" icon="bookmark" label="Bookmark" />
              <ToggleGroupItem value="heart" icon="heart" label="Heart" />
            </ToggleGroup>
          </StateCell>
        </View>
        <StateCell label="Large + spacing" note="40-point outline items">
          <ToggleGroup type="multiple" size="lg" spacing="spaced" variant="outline" defaultValue={["bookmark"]}>
            <ToggleGroupItem value="bookmark" icon="bookmark" label="Bookmark" />
            <ToggleGroupItem value="heart" icon="heart" label="Heart" />
          </ToggleGroup>
        </StateCell>
      </View>
    );
  }
  return (
    <View class="w-full gap-4">
      <MatrixPanel title="Demo" note="Icon + label / controlled">
        <View class="flex-row flex-wrap items-center gap-3">
          <Toggle
            icon="bookmark"
            label="Bookmark"
            pressed={toggleOn()}
            onPressedChange={(event) => toggleOn.set(event.pressed)}
          />
          <Mono>{toggleOn() ? "Bookmarked / yes" : "Bookmarked / no"}</Mono>
        </View>
      </MatrixPanel>
      <View class="w-full flex-col gap-4 md:flex-row">
        <StateCell label="Unpressed" note="Borderless resting state">
          <Toggle icon="heart" label="Heart" />
        </StateCell>
        <StateCell label="Pressed" note="Durable selected state">
          <Toggle icon="star" label="Star" defaultPressed />
        </StateCell>
        <StateCell label="Disabled" note="Readable, inert">
          <Toggle icon="lock" label="Locked" disabled />
        </StateCell>
      </View>
      <MatrixPanel title="Icon only" note="Provide an accessibility label">
        <View class="flex-row flex-wrap items-center gap-2">
          <Toggle icon="bookmark" accessibilityLabel="Bookmark" />
          <Toggle icon="heart" accessibilityLabel="Heart" defaultPressed />
          <Toggle icon="star" accessibilityLabel="Star" variant="outline" />
          <Toggle icon="lock" accessibilityLabel="Locked" disabled />
        </View>
      </MatrixPanel>
      <MatrixPanel title="Outline" note="Bordered treatment">
        <View class="flex-row flex-wrap items-center gap-2">
          <Toggle icon="bookmark" label="Bookmark" variant="outline" />
          <Toggle icon="star" label="Star" variant="outline" defaultPressed />
        </View>
      </MatrixPanel>
      <MatrixPanel title="Sizes" note="Xs / sm / md / lg">
        <View class="flex-row flex-wrap items-center gap-2">
          <Toggle icon="bookmark" label="Extra small" size="xs" />
          <Toggle icon="bookmark" label="Small" size="sm" />
          <Toggle icon="bookmark" label="Default" />
          <Toggle icon="bookmark" label="Large" size="lg" />
        </View>
      </MatrixPanel>
    </View>
  );
}

function FormDemo(props: { kind: string }) {
  switch (props.kind) {
    case "Checkbox":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Demo" note="Press to change">
            <View class="gap-4">
              <Checkbox
                label="Compile Rust components"
                checked={checkBuild()}
                onCheckedChange={(event) => checkBuild.set(event.checked)}
              />
              <Checkbox
                label="Generate TSX declarations"
                checked={checkAscii()}
                onCheckedChange={(event) => checkAscii.set(event.checked)}
              />
              <Checkbox
                label="Enable cursor blink"
                checked={checkMotion()}
                onCheckedChange={(event) => checkMotion.set(event.checked)}
              />
            </View>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="With text" note="Label and supporting copy">
              <View class="gap-3">
                <Checkbox label="Accept terms and conditions" defaultChecked />
                <Muted>You agree to our terms of service and privacy policy.</Muted>
              </View>
            </StateCell>
            <StateCell label="Invalid" note="Legible at rest">
              <View class="gap-3">
                <Checkbox label="Accept terms and conditions" invalid />
                <Checkbox label="Enable notifications" disabled />
              </View>
            </StateCell>
          </View>
        </View>
      );
    case "Field":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Input" note="Field set / label / description">
            <FieldSet class="w-full max-w-[520px]">
              <FieldGroup>
                <Field label="Username" description="Choose a unique username for your account.">
                  <Input defaultValue="max-leiter" accessibilityLabel="Username" />
                </Field>
                <Field label="Password" description="Must be at least 8 characters long.">
                  <Input defaultValue="12345678" masked accessibilityLabel="Password" />
                </Field>
              </FieldGroup>
            </FieldSet>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Switch" note="Horizontal field">
              <Field
                orientation="horizontal"
                label="Multi-factor authentication"
                description="Enable an additional verification step."
              >
                <Switch label="MFA" defaultChecked />
              </Field>
            </StateCell>
            <StateCell label="Checkbox and error" note="Validation stays visible">
              <View class="gap-4">
                <Field orientation="horizontal" label="Same as shipping address">
                  <Checkbox label="Use shipping address" defaultChecked />
                </Field>
                <Field label="Email" error="Enter a valid email address.">
                  <Input defaultValue="max@" invalid accessibilityLabel="Email" />
                </Field>
              </View>
            </StateCell>
          </View>
          <MatrixPanel title="Choice card" note="Radio + field content">
            <RadioGroup value="kubernetes" accessibilityLabel="Compute environment">
              <View class="gap-3">
                <View class="border border-primary bg-card p-3">
                  <Radio value="kubernetes" label="Kubernetes">
                    <Muted>Run GPU workloads on a Kubernetes cluster.</Muted>
                  </Radio>
                </View>
                <View class="border border-border bg-background p-3">
                  <Radio value="vm" label="Virtual machine">
                    <Muted>Access a VM-configured cluster.</Muted>
                  </Radio>
                </View>
              </View>
            </RadioGroup>
          </MatrixPanel>
        </View>
      );
    case "Input":
      if (platform.idiom === "terminal") {
        return (
          <View class="w-full gap-3">
            <MatrixPanel title="Default" note="Live value">
              <View class="w-full gap-2">
                <Input
                  value={command()}
                  placeholder="type a command"
                  accessibilityLabel="Command"
                  onChange={(event) => command.set(event.value)}
                />
                <Text class="font-mono text-[11px] text-muted-foreground">{`${command().length} chars / value ${command() || "empty"} · focus ring · native cursor`}</Text>
              </View>
            </MatrixPanel>
            <MatrixPanel title="Validation" note="Submit empty to refuse">
              <View class="w-full gap-2">
                <Input
                  value={validationTarget()}
                  placeholder="deploy@prod"
                  accessibilityLabel="Deploy target"
                  invalid={validationInvalid()}
                  onChange={(event) => {
                    validationTarget.set(event.value);
                    validationInvalid.set(false);
                    validationAccepted.set(false);
                  }}
                />
                <View class="flex-row flex-wrap items-center gap-2">
                  <Button
                    label="Submit"
                    size="xs"
                    onPress={() => {
                      const empty = validationTarget().trim().length === 0;
                      validationInvalid.set(empty);
                      validationAccepted.set(!empty);
                    }}
                  />
                  <Button
                    label="Clear"
                    size="xs"
                    variant="outline"
                    onPress={() => {
                      validationTarget.set("");
                      validationInvalid.set(false);
                      validationAccepted.set(false);
                    }}
                  />
                  <Text class="font-mono text-[11px] text-muted-foreground">{validationTarget() || "empty"}</Text>
                </View>
              </View>
            </MatrixPanel>
            <StateCell label="Field states" note="Disabled / invalid / read-only">
              <View class="gap-2">
                <Input defaultValue="locked" disabled accessibilityLabel="Disabled command" />
                <Input defaultValue="bad@host" invalid accessibilityLabel="Invalid address" />
                <Input defaultValue="read only" readonly accessibilityLabel="Read-only command" />
              </View>
            </StateCell>
          </View>
        );
      }
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Default" note="Live value">
            <View class="w-full max-w-[560px] gap-3">
              <Input
                value={command()}
                placeholder="type a command"
                accessibilityLabel="Command"
                onChange={(event) => command.set(event.value)}
              />
              <Text class="font-mono text-xs text-muted-foreground">{`${command().length} chars / value ${command() || "empty"}`}</Text>
            </View>
          </MatrixPanel>
          <MatrixPanel title="Validation" note="Submit empty to refuse">
            <View class="w-full max-w-[560px] gap-3">
              <Input
                value={validationTarget()}
                placeholder="deploy@prod"
                accessibilityLabel="Deploy target"
                invalid={validationInvalid()}
                onChange={(event) => {
                  validationTarget.set(event.value);
                  validationInvalid.set(false);
                  validationAccepted.set(false);
                }}
              />
              <View class="flex-row flex-wrap items-center gap-3">
                <Button
                  label="Submit"
                  size="sm"
                  onPress={() => {
                    const empty = validationTarget().trim().length === 0;
                    validationInvalid.set(empty);
                    validationAccepted.set(!empty);
                  }}
                />
                <Button
                  label="Clear"
                  size="sm"
                  variant="outline"
                  onPress={() => {
                    validationTarget.set("");
                    validationInvalid.set(false);
                    validationAccepted.set(false);
                  }}
                />
                <Text
                  class={`font-mono text-[11px] ${
                    validationInvalid() ? "text-destructive" : "text-muted-foreground"
                  }`}
                >
                  {validationInvalid()
                    ? "!! deploy target is required"
                    : validationAccepted()
                      ? "✓ accepted"
                      : "// leave empty and press submit"}
                </Text>
              </View>
            </View>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Disabled" note="No focus, no edit">
              <Input defaultValue="locked" disabled accessibilityLabel="Disabled command" />
            </StateCell>
            <StateCell label="Invalid" note="App check failed">
              <Input defaultValue="missing target" invalid accessibilityLabel="Invalid command" />
            </StateCell>
            <StateCell label="With label" note="Associated field">
              <Field label="Email">
                <Input defaultValue="m@example.com" accessibilityLabel="Email" />
              </Field>
            </StateCell>
          </View>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="With button" note="Field plus action">
              <View class="flex-row gap-2">
                <View class="min-w-0 flex-1">
                  <Input defaultValue="m@example.com" accessibilityLabel="Subscribe email" />
                </View>
                <Button label="Subscribe" variant="outline" />
              </View>
            </StateCell>
            <StateCell label="With text" note="Help copy">
              <View class="gap-2">
                <Input defaultValue="m@example.com" accessibilityLabel="Contact email" />
                <Muted>Enter your email address.</Muted>
              </View>
            </StateCell>
            <StateCell label="Text types" note="Masked / numeric / read only">
              <View class="gap-3">
                <Input defaultValue="secret" masked accessibilityLabel="Masked secret" />
                <Input defaultValue="42" keyboardType="number-pad" accessibilityLabel="Numeric value" />
                <Input defaultValue="read only" readonly accessibilityLabel="Read only command" />
              </View>
            </StateCell>
          </View>
        </View>
      );
    case "InputGroup":
      if (platform.idiom === "terminal") {
        return (
          <View class="w-full gap-3">
            <MatrixPanel title="Search and URL groups" note="Addon / input / action">
              <View class="w-full gap-2">
                <InputGroup>
                  <InputGroupAddon>
                    <InputGroupText label="/" />
                  </InputGroupAddon>
                  <InputGroupInput placeholder="Search components..." accessibilityLabel="Search components" />
                  <InputGroupAddon align="inlineEnd">
                    <InputGroupText label="12 results" />
                  </InputGroupAddon>
                </InputGroup>
                <InputGroup>
                  <InputGroupAddon>
                    <InputGroupText label="https://" />
                  </InputGroupAddon>
                  <InputGroupInput placeholder="nsh.dev" accessibilityLabel="Website URL" />
                  <InputGroupAddon align="inlineEnd">
                    <InputGroupButton label="Info" accessibilityLabel="URL information" />
                  </InputGroupAddon>
                </InputGroup>
                <Text class="font-mono text-[11px] text-muted-foreground">
                  Addons align inline start or end; URLs copy as one field.
                </Text>
              </View>
            </MatrixPanel>
            <MatrixPanel title="Text and actions" note="Units and buttons">
              <View class="w-full gap-2">
                <InputGroup>
                  <InputGroupAddon>
                    <InputGroupText label="$" />
                  </InputGroupAddon>
                  <InputGroupInput placeholder="0.00" accessibilityLabel="Amount" />
                  <InputGroupAddon align="inlineEnd">
                    <InputGroupText label="USD" />
                  </InputGroupAddon>
                </InputGroup>
                <InputGroup>
                  <InputGroupInput placeholder="Enter your username" accessibilityLabel="Username" />
                  <InputGroupAddon align="inlineEnd">
                    <InputGroupText label="@company.com" />
                  </InputGroupAddon>
                </InputGroup>
                <InputGroup>
                  <InputGroupInput defaultValue="https://nsh.dev" readonly accessibilityLabel="Documentation URL" />
                  <InputGroupAddon align="inlineEnd">
                    <InputGroupButton
                      label="Copy"
                      accessibilityLabel="Copy documentation URL"
                      onPress={() => inputGroupCopied.update((count) => count + 1)}
                    />
                  </InputGroupAddon>
                </InputGroup>
                <Text class="font-mono text-[11px] text-muted-foreground">{`COPIED / ${inputGroupCopied()}`}</Text>
              </View>
            </MatrixPanel>
            <MatrixPanel title="Multiline" note="Block addon + native textarea">
              <InputGroup>
                <InputGroupAddon align="blockStart">
                  <InputGroupText label="PROMPT" />
                </InputGroupAddon>
                <InputGroupTextarea
                  defaultValue={"Run the build.\n    Keep the log bounded."}
                  placeholder="Write a multiline command..."
                  submitBehavior="submit"
                  autoCorrect={false}
                  accessibilityLabel="Multiline command"
                />
              </InputGroup>
            </MatrixPanel>
          </View>
        );
      }
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Demo" note="Search / URL / confirm">
            <View class="w-full max-w-[560px] gap-3">
              <InputGroup>
                <InputGroupAddon>
                  <PixelIcon name="search" size="sm" tone="muted" />
                </InputGroupAddon>
                <InputGroupInput placeholder="Search..." accessibilityLabel="Search components" />
                <InputGroupAddon align="inlineEnd">
                  <InputGroupText label="12 results" />
                </InputGroupAddon>
              </InputGroup>
              <InputGroup>
                <InputGroupAddon>
                  <InputGroupText label="https://" />
                </InputGroupAddon>
                <InputGroupInput placeholder="example.com" accessibilityLabel="Website URL" />
                <InputGroupAddon align="inlineEnd">
                  <InputGroupButton label="Info" accessibilityLabel="URL information" />
                </InputGroupAddon>
              </InputGroup>
              <InputGroup>
                <InputGroupInput placeholder="@nsh" accessibilityLabel="Handle" />
                <InputGroupAddon align="inlineEnd">
                  <PixelIcon name="check" size="sm" tone="primary" />
                </InputGroupAddon>
              </InputGroup>
            </View>
          </MatrixPanel>
          <MatrixPanel title="Multiline" note="Block addon + native textarea surface">
            <View class="w-full max-w-[560px]">
              <InputGroup>
                <InputGroupAddon align="blockStart">
                  <InputGroupText label="PROMPT" />
                </InputGroupAddon>
                <InputGroupTextarea
                  defaultValue={"Run the build.\n    Keep the log bounded."}
                  placeholder="Write a multiline command..."
                  submitBehavior="submit"
                  autoCorrect={false}
                  accessibilityLabel="Multiline command"
                />
              </InputGroup>
            </View>
          </MatrixPanel>

          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Text" note="Units around a value">
              <View class="gap-3">
                <InputGroup>
                  <InputGroupAddon>
                    <InputGroupText label="$" />
                  </InputGroupAddon>
                  <InputGroupInput placeholder="0.00" accessibilityLabel="Amount" />
                  <InputGroupAddon align="inlineEnd">
                    <InputGroupText label="USD" />
                  </InputGroupAddon>
                </InputGroup>
                <InputGroup>
                  <InputGroupInput placeholder="Enter your username" accessibilityLabel="Username" />
                  <InputGroupAddon align="inlineEnd">
                    <InputGroupText label="@company.com" />
                  </InputGroupAddon>
                </InputGroup>
              </View>
            </StateCell>

            <StateCell label="Button" note="Copy and search actions">
              <View class="gap-3">
                <InputGroup>
                  <InputGroupInput
                    defaultValue="https://nsh.dev"
                    readonly
                    accessibilityLabel="Documentation URL"
                  />
                  <InputGroupAddon align="inlineEnd">
                    <InputGroupButton
                      label="Copy"
                      accessibilityLabel="Copy documentation URL"
                      onPress={() => inputGroupCopied.update((count) => count + 1)}
                    />
                  </InputGroupAddon>
                </InputGroup>
                <InputGroup>
                  <InputGroupInput placeholder="Type to search..." accessibilityLabel="Search query" />
                  <InputGroupAddon align="inlineEnd">
                    <InputGroupButton
                      label="Search"
                      variant="secondary"
                      accessibilityLabel="Search"
                    />
                  </InputGroupAddon>
                </InputGroup>
                <Text class="font-mono text-xs text-muted-foreground">
                  {`COPIED / ${inputGroupCopied()}`}
                </Text>
              </View>
            </StateCell>
          </View>

          <MatrixPanel title="Textarea" note="Block addon / actions">
            <View class="w-full max-w-[560px]">
              <InputGroup>
                <InputGroupTextarea placeholder="Ask, search or chat..." accessibilityLabel="Prompt" />
                <InputGroupAddon align="blockEnd">
                  <InputGroupButton label="+" variant="outline" accessibilityLabel="Attach file" />
                  <InputGroupButton label="Auto" accessibilityLabel="Automatic mode" />
                  <View class="ml-auto flex-row items-center gap-2">
                    <InputGroupText label="52% used" />
                    <InputGroupButton
                      label="Send"
                      variant="default"
                      disabled
                      accessibilityLabel="Send prompt"
                    />
                  </View>
                </InputGroupAddon>
              </InputGroup>
            </View>
          </MatrixPanel>
        </View>
      );
    case "InputOtp":
      if (platform.idiom === "terminal") {
        return (
          <View class="w-full gap-3">
            <MatrixPanel title="Demo" note={otp().length === 6 ? "Ready" : `${otp().length} / 6 CELLS`}>
              <InputOtp length={6} groups={3} value={otp()} accessibilityLabel="Recovery code" onChange={(event) => otp.set(event.value)} />
              <Text class="font-mono text-[11px] text-muted-foreground">
                {`CODE / ${otp() || "______"} · six cells / three groups / paste ready`}
              </Text>
            </MatrixPanel>
            <View class="w-full flex-row flex-wrap gap-2">
              <StateCell label="Four" note="Single group">
                <InputOtp length={4} groups={1} accessibilityLabel="Pin" />
              </StateCell>
              <StateCell label="Separators" note="Two groups">
                <InputOtp length={8} groups={2} separators accessibilityLabel="Recovery groups" />
              </StateCell>
              <StateCell label="Compact" note="Eight cells">
                <InputOtp length={8} groups={4} compact accessibilityLabel="Backup code" />
              </StateCell>
            </View>
          </View>
        );
      }
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Demo" note={otp().length === 6 ? "Ready" : `${otp().length} / 6 CELLS`}>
            <InputOtp
              length={6}
              groups={3}
              value={otp()}
              accessibilityLabel="Recovery code"
              onChange={(event) => otp.set(event.value)}
            />
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Single group" note="One visual group">
              <InputOtp length={4} groups={1} accessibilityLabel="Pin" />
            </StateCell>
            <StateCell label="Separators" note="Divider between groups">
              <InputOtp length={8} groups={2} separators accessibilityLabel="Recovery groups" />
            </StateCell>
            <StateCell label="Compact / eight" note="Long code">
              <InputOtp length={8} groups={4} compact accessibilityLabel="Backup code" />
            </StateCell>
          </View>
        </View>
      );
    case "NativeSelect":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Demo" note={`Selected / ${nativeSelect()}`}>
            <View class="w-full max-w-[420px]">
              <NativeSelect
                value={nativeSelect()}
                options={[
                  { value: "core", title: "Core" },
                  { value: "forms", title: "Forms" },
                  { value: "overlays", title: "Overlays" },
                ]}
                accessibilityLabel="Target module"
                onChange={(event) => nativeSelect.set(event.value)}
              />
            </View>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Groups" note="Two option groups">
              <NativeSelect
                options={[
                  { value: "day", title: "Day", group: "Period" },
                  { value: "week", title: "Week", group: "Period" },
                  { value: "core", title: "Core", group: "Module" },
                  { value: "forms", title: "Forms", group: "Module" },
                ]}
                accessibilityLabel="Period"
              />
            </StateCell>
            <StateCell label="Small" note="Compact trigger">
              <NativeSelect
                size="sm"
                options={[
                  { value: "day", title: "Day" },
                  { value: "week", title: "Week" },
                ]}
                accessibilityLabel="Small period"
              />
            </StateCell>
            <StateCell label="Disabled" note="Current value visible">
              <NativeSelect
                value="locked"
                disabled
                options={[{ value: "locked", title: "Locked" }]}
                accessibilityLabel="Locked module"
              />
            </StateCell>
            <StateCell label="Invalid" note="Destructive border">
              <NativeSelect
                invalid
                options={[{ value: "required", title: "Select a target" }]}
                accessibilityLabel="Invalid target"
              />
            </StateCell>
          </View>
        </View>
      );
    case "RadioGroup":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Vertical group" note="Controlled">
            <RadioGroup
              value={radioChoice()}
              orientation="vertical"
              accessibilityLabel="Interface type"
              onValueChange={(event) => radioChoice.set(event.value)}
            >
              <View class="gap-3">
                <Radio value="pixel" label="Pixel terminal" />
                <Radio value="paper" label="Printed system" />
                <Radio value="game" label="8-bit console" />
              </View>
            </RadioGroup>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Horizontal" note="Compact choice row">
              <RadioGroup defaultValue="day" orientation="horizontal" accessibilityLabel="Period">
                <View class="flex-row flex-wrap gap-4">
                  <Radio value="day" label="Day" />
                  <Radio value="week" label="Week" />
                  <Radio value="month" label="Month" />
                </View>
              </RadioGroup>
            </StateCell>
            <StateCell label="Disabled" note="Readable but inert">
              <RadioGroup value="auto" accessibilityLabel="Sync mode">
                <View class="gap-3">
                  <Radio value="auto" label="Automatic" />
                  <Radio value="manual" label="Manual" disabled />
                </View>
              </RadioGroup>
            </StateCell>
          </View>
        </View>
      );
    case "Slider":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Demo" note={`Value ${slider()} / step 4`}>
            <View class="w-full max-w-[560px] gap-3">
              <Slider
                value={slider()}
                min={0}
                max={100}
                step={4}
                accessibilityLabel="Density"
                onChange={(event) => {
                  if (typeof event.value === "number") slider.set(event.value);
                }}
              />
            </View>
          </MatrixPanel>
          <MatrixPanel title="Discrete steps" note="Tick marks, step labels and current-value bubble">
            <View class="w-full max-w-[420px]" testID="effort-slider">
              <Slider
                value={effort()}
                min={0}
                max={6}
                step={1}
                stepLabels={["AUTO", "LIGHT", "MEDIUM", "HIGH", "EXTRA HIGH", "MAX", "ULTRA"]}
                accessibilityLabel={`Reasoning effort ${["AUTO", "LIGHT", "MEDIUM", "HIGH", "EXTRA HIGH", "MAX", "ULTRA"][effort()]}`}
                onChange={(event) => {
                  if (typeof event.value === "number") effort.set(event.value);
                }}
              />
            </View>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Range" note="Two thumbs">
              <Slider defaultValue={[25, 75]} accessibilityLabel="Range" />
            </StateCell>
            <StateCell label="Disabled" note="Value stays visible">
              <Slider defaultValue={66} disabled accessibilityLabel="Locked density" />
            </StateCell>
          </View>
          <View class="h-48 flex-row items-end gap-8 border-t border-border pt-4">
            <Slider orientation="vertical" defaultValue={50} accessibilityLabel="Vertical volume" />
            <Slider orientation="vertical" defaultValue={[20, 80]} accessibilityLabel="Vertical range" />
          </View>
        </View>
      );
    case "Switch":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Demo" note="Press to change">
            <Switch
              label="Cursor blink"
              checked={switchOn()}
              onCheckedChange={(event) => switchOn.set(event.checked)}
            />
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Sizes" note="Sm / md">
              <View class="gap-3">
                <Switch label="Small off" size="sm" />
                <Switch label="Small on" size="sm" defaultChecked />
                <Switch label="Airplane mode" />
              </View>
            </StateCell>
            <StateCell label="Disabled" note="Still readable">
              <Switch label="Locked setting" defaultChecked disabled />
            </StateCell>
          </View>
        </View>
      );
    case "Textarea":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Default" note={`${notes().length} CHARS`}>
            <View class="w-full max-w-[560px]">
              <Textarea
                value={notes()}
                placeholder="Add implementation notes"
                submitBehavior="submit"
                autoCorrect={false}
                onChange={(event) => notes.set(event.value)}
                onSubmit={(event) => submittedNotes.set(event.value)}
                accessibilityLabel="Implementation notes"
              />
              <Text class="mt-2 font-mono text-[11px] text-muted-foreground">
                {`SUBMITTED / ${submittedNotes()}`}
              </Text>
            </View>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Disabled" note="Still readable">
              <Textarea defaultValue="Locked by policy" disabled accessibilityLabel="Disabled notes" />
            </StateCell>
            <StateCell label="Invalid" note="Error styling">
              <Textarea defaultValue="Draft without owner" invalid accessibilityLabel="Invalid notes" />
            </StateCell>
          </View>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="With label" note="Associated field">
              <Field label="Notes">
                <Textarea defaultValue="Release approved." accessibilityLabel="Release notes" />
              </Field>
            </StateCell>
            <StateCell label="With text" note="Help copy">
              <View class="gap-2">
                <Textarea defaultValue="Build report" accessibilityLabel="Build report" />
                <Muted>Your message will be copied to the support team.</Muted>
              </View>
            </StateCell>
            <StateCell label="Read only" note="Selectable text">
              <Textarea defaultValue={"Release approved.\nNo further changes."} readonly accessibilityLabel="Read only notes" />
            </StateCell>
          </View>
          <MatrixPanel title="With button" note="Composed action">
            <View class="w-full max-w-[560px] gap-2">
              <Composer
                defaultValue="Please review the release notes."
                placeholder="Message"
                hint="Enter sends / Shift+Enter adds a line"
                onSubmit={() => showToast("Message sent", "Release notes draft dispatched.", "success")}
              />
            </View>
          </MatrixPanel>
        </View>
      );
    default:
      return null;
  }
}

function OverlayDemo(props: { kind: string }) {
  const terminal = platform.idiom === "terminal";
  switch (props.kind) {
    case "DialogBody":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Scrollable body" note="Bounded height / header and footer stay visible">
            <Dialog trigger={<Button label="Open scrollable body" variant="outline" />}>
              <DialogContent>
                <DialogHeader>
                  <DialogTitle text="Runner configuration" />
                  <DialogDescription text="Twelve settings fit inside a bounded scroll region." />
                </DialogHeader>
                <DialogBody size="sm" gutter accessibilityLabel="Runner settings">
                  {[
                    "Concurrency",
                    "Timeout",
                    "Retry count",
                    "Working directory",
                    "Environment",
                    "Network access",
                    "Cache policy",
                    "Output retention",
                  ].map((label, index) => (
                    <Field label={label}>
                      <Input
                        defaultValue={`value ${String(index + 1).padStart(2, "0")}`}
                        accessibilityLabel={label}
                      />
                    </Field>
                  ))}
                </DialogBody>
                <DialogFooter>
                  <DialogClose button={<Button label="Cancel" variant="outline" size="sm" />} />
                  <DialogClose button={<Button label="Save runner" size="sm" />} />
                </DialogFooter>
              </DialogContent>
            </Dialog>
          </MatrixPanel>
        </View>
      );
    case "Dialog":
      return (
        <View class={terminal ? "w-full gap-3" : "w-full gap-4"}>
          <MatrixPanel title="Edit profile" note="Form / focus containment">
            <Dialog>
              <DialogTrigger label="Open dialog" />
              <DialogContent>
                <DialogHeader>
                  <DialogTitle text="Edit profile" />
                  <DialogDescription text="Make changes to your profile here. Click save when you're done." />
                </DialogHeader>
                <DialogBody accessibilityLabel="Profile fields">
                  <Field label="Name">
                    <Input defaultValue="Pedro Duarte" accessibilityLabel="Name" />
                  </Field>
                  <Field label="Username">
                    <Input defaultValue="@peduarte" accessibilityLabel="Username" />
                  </Field>
                </DialogBody>
                <DialogFooter>
                  <DialogClose button={<Button label="Cancel" variant="outline" size="sm" />} />
                  <DialogClose button={<Button label="Save changes" size="sm" />} />
                </DialogFooter>
              </DialogContent>
            </Dialog>
          </MatrixPanel>
          <MatrixPanel title="Confirmation" note="Explicit outcome">
            <Dialog trigger={<Button label="Archive build" variant="outline" />}>
              <DialogContent>
                <DialogHeader>
                  <DialogTitle text="Archive build" />
                  <DialogDescription text="The build stays available in local history." />
                </DialogHeader>
                <DialogFooter>
                  <DialogClose button={<Button label="Cancel" variant="outline" size="sm" />} />
                  <DialogClose button={<Button label="Archive" size="sm" />} />
                </DialogFooter>
              </DialogContent>
            </Dialog>
          </MatrixPanel>
          <MatrixPanel title="Scrollable body" note="Header and footer stay visible">
            <Dialog trigger={<Button label="Open long dialog" variant="outline" />}>
              <DialogContent>
                <DialogHeader>
                  <DialogTitle text="Runner configuration" />
                  <DialogDescription text="Twelve settings fit inside a bounded scroll region." />
                </DialogHeader>
                <DialogBody size="sm" gutter accessibilityLabel="Runner settings">
                  {[
                    "Concurrency",
                    "Timeout",
                    "Retry count",
                    "Working directory",
                    "Environment",
                    "Network access",
                    "Cache policy",
                    "Output retention",
                    "Log level",
                    "Resource class",
                    "Artifact rule",
                    "Approval gate",
                  ].map((label, index) => (
                    <Field label={label}>
                      <Input
                        defaultValue={`value ${String(index + 1).padStart(2, "0")}`}
                        accessibilityLabel={label}
                      />
                    </Field>
                  ))}
                </DialogBody>
                <DialogFooter>
                  <DialogClose button={<Button label="Cancel" variant="outline" size="sm" />} />
                  <DialogClose button={<Button label="Save runner" size="sm" />} />
                </DialogFooter>
              </DialogContent>
            </Dialog>
          </MatrixPanel>
        </View>
      );
    case "AlertDialog":
      return (
        <View class={terminal ? "w-full gap-3" : "w-full gap-4"}>
          <MatrixPanel title="Destructive confirmation" note="One clear choice">
            <AlertDialog trigger={<Button label="Show dialog" variant="destructive" />}>
              <AlertDialogContent>
                <AlertDialogHeader>
                  <AlertDialogTitle text="Are you absolutely sure?" />
                  <AlertDialogDescription text="This action cannot be undone. It will permanently delete your account and remove your data from our servers." />
                </AlertDialogHeader>
                <AlertDialogFooter>
                  <AlertDialogCancel label="Cancel" />
                  <AlertDialogAction label="Continue" variant="destructive" />
                </AlertDialogFooter>
              </AlertDialogContent>
            </AlertDialog>
          </MatrixPanel>
          <MatrixPanel title="Reset settings" note="Alert role">
            <AlertDialog trigger={<Button label="Reset settings" variant="outline" />}>
              <AlertDialogContent>
                <AlertDialogHeader>
                  <AlertDialogTitle text="Reset settings" />
                  <AlertDialogDescription text="Local preferences return to their defaults." />
                </AlertDialogHeader>
                <AlertDialogFooter>
                  <AlertDialogCancel label="Keep" />
                  <AlertDialogAction label="Reset" />
                </AlertDialogFooter>
              </AlertDialogContent>
            </AlertDialog>
          </MatrixPanel>
        </View>
      );
    case "Sheet":
      return (
        <View class={terminal ? "w-full gap-3" : "w-full gap-4"}>
          <MatrixPanel title="Edit profile" note="Right edge / form">
            <View class="flex-row flex-wrap gap-2">
              <Sheet trigger={<Button label="Open" variant="outline" />}>
                <SheetContent side="right">
                  <SheetHeader>
                    <SheetTitle text="Edit profile" />
                    <SheetDescription text="Make changes to your profile here. Click save when you're done." />
                  </SheetHeader>
                  <View class="flex-1 gap-4 px-4">
                    <Field label="Name">
                      <Input defaultValue="Pedro Duarte" accessibilityLabel="Name" />
                    </Field>
                    <Field label="Username">
                      <Input defaultValue="@peduarte" accessibilityLabel="Username" />
                    </Field>
                  </View>
                  <SheetFooter>
                    <Button label="Save changes" size="sm" />
                    <SheetClose button={<Button label="Close" size="sm" variant="outline" />} />
                  </SheetFooter>
                </SheetContent>
              </Sheet>
            </View>
          </MatrixPanel>
          <MatrixPanel title="Four edges" note="Top / right / bottom / left">
            <View class="flex-row flex-wrap gap-2">
              {(["top", "right", "bottom", "left"] as const).map((side) => (
                <Sheet trigger={<Button label={side} variant="outline" size="sm" />}>
                  <SheetContent side={side}>
                    <SheetHeader>
                      <SheetTitle text={`Edit profile / ${side}`} />
                      <SheetDescription text="The same form, anchored to another edge." />
                    </SheetHeader>
                    <View class="flex-1 gap-4 px-4">
                      <Field label="Name">
                        <Input defaultValue="Pedro Duarte" accessibilityLabel={`${side} name`} />
                      </Field>
                      <Field label="Username">
                        <Input defaultValue="@peduarte" accessibilityLabel={`${side} username`} />
                      </Field>
                    </View>
                    <SheetFooter>
                      <SheetClose button={<Button label="Save changes" size="sm" />} />
                    </SheetFooter>
                  </SheetContent>
                </Sheet>
              ))}
            </View>
          </MatrixPanel>
        </View>
      );
    case "Drawer":
      return (
        <View class={terminal ? "w-full gap-3" : "w-full gap-4"}>
          <MatrixPanel title="Move goal" note="Controlled value / bars">
            <Drawer trigger={<Button label="Open drawer" variant="outline" />}>
              <DrawerContent direction="bottom">
                <View class="mx-auto w-full max-w-[420px]">
                  <DrawerHeader>
                    <DrawerTitle text="Move goal" />
                    <DrawerDescription text="Set your daily activity goal." />
                  </DrawerHeader>
                  <View class="gap-4 p-4">
                    <View class="flex-row items-center justify-center gap-4">
                      <Button label="-" size="sm" variant="outline" />
                      <View class="flex-1 items-center gap-1">
                        <Text class="font-mono text-5xl font-bold tracking-tighter">350</Text>
                        <Text class="text-[11px] text-muted-foreground">Calories/day</Text>
                      </View>
                      <Button label="+" size="sm" variant="outline" />
                    </View>
                    <View class="h-[120px] flex-row items-end gap-1 border-b border-border p-1">
                      {[40, 46, 38, 52, 42, 48, 36, 44, 50, 40, 46, 38, 54].map((height) => (
                        <View class="flex-1 items-center">
                          <View class={`w-[80%] bg-foreground`} style={{ height: `${height}%` }} />
                        </View>
                      ))}
                    </View>
                  </View>
                  <DrawerFooter>
                    <Button label="Submit" size="sm" />
                    <DrawerClose button={<Button label="Cancel" size="sm" variant="outline" />} />
                  </DrawerFooter>
                </View>
              </DrawerContent>
            </Drawer>
          </MatrixPanel>
          <MatrixPanel title="Right drawer" note="Dense secondary work">
            <Drawer trigger={<Button label="Open right drawer" variant="outline" />}>
              <DrawerContent direction="right">
                <DrawerHeader>
                  <DrawerTitle text="Drawer / right" />
                  <DrawerDescription text="A narrow edge surface for context." />
                </DrawerHeader>
                <DrawerFooter>
                  <DrawerClose button={<Button label="Close" size="sm" />} />
                </DrawerFooter>
              </DrawerContent>
            </Drawer>
          </MatrixPanel>
        </View>
      );
    case "Popover":
      return (
        <View class={terminal ? "w-full gap-3" : "w-full gap-4"}>
          <MatrixPanel title="Dimensions" note="Anchored form / non-modal">
            <Popover>
              <PopoverTrigger label="Open popover" />
              <PopoverContent>
                <PopoverHeader>
                  <PopoverTitle text="Dimensions" />
                  <PopoverDescription text="Set the dimensions for the layer." />
                </PopoverHeader>
                <View class="gap-3">
                  <View class="flex-row items-center gap-3">
                    <Text class="w-[90px] text-xs text-muted-foreground">Width</Text>
                    <View class="flex-1">
                      <Input defaultValue="100%" accessibilityLabel="Width" />
                    </View>
                  </View>
                  <View class="flex-row items-center gap-3">
                    <Text class="w-[90px] text-xs text-muted-foreground">Max. width</Text>
                    <View class="flex-1">
                      <Input defaultValue="300px" accessibilityLabel="Max width" />
                    </View>
                  </View>
                  <View class="flex-row items-center gap-3">
                    <Text class="w-[90px] text-xs text-muted-foreground">Height</Text>
                    <View class="flex-1">
                      <Input defaultValue="25px" accessibilityLabel="Height" />
                    </View>
                  </View>
                  <View class="flex-row items-center gap-3">
                    <Text class="w-[90px] text-xs text-muted-foreground">Max. height</Text>
                    <View class="flex-1">
                      <Input defaultValue="none" accessibilityLabel="Max height" />
                    </View>
                  </View>
                </View>
              </PopoverContent>
            </Popover>
          </MatrixPanel>
          <MatrixPanel title="Compact popover" note="One action">
            <Popover>
              <PopoverTrigger label="Build options" />
              <PopoverContent>
                <View class="gap-3">
                  <Text class="font-mono text-xs font-bold">Quick actions</Text>
                  <Button label="Rebuild" size="sm" />
                </View>
              </PopoverContent>
            </Popover>
          </MatrixPanel>
        </View>
      );
    case "Tooltip":
      return (
        <View class={terminal ? "w-full gap-3" : "w-full gap-4"}>
          <MatrixPanel title="Hover + focus" note="Short hint">
            <Tooltip trigger={<Button label="Hover tooltip" variant="ghost" />}>
              <TooltipContent text="Short native hint" />
            </Tooltip>
          </MatrixPanel>
          <MatrixPanel title="Action tooltip" note="Icon-only button">
            <Tooltip trigger={<Button label="?" variant="outline" size="sm" />}>
              <TooltipContent text="Open keyboard reference" />
            </Tooltip>
          </MatrixPanel>
        </View>
      );
    case "HoverCard":
      return (
        <View class={terminal ? "w-full gap-3" : "w-full gap-4"}>
          <MatrixPanel title="Profile preview" note="Hover or focus">
            <HoverCard trigger={<Button label="@nextjs" variant="link" />}>
              <HoverCardContent>
                <View class="flex-row gap-4">
                  <Avatar fallback="VC" alt="@nextjs" />
                  <View class="flex-1 gap-1">
                    <Text class="text-sm font-bold">@nextjs</Text>
                    <Muted>The React Framework, created and maintained by @vercel.</Muted>
                    <Text class="text-xs text-muted-foreground">Joined December 2021</Text>
                  </View>
                </View>
              </HoverCardContent>
            </HoverCard>
          </MatrixPanel>
          <MatrixPanel title="Team member" note="More than a tooltip">
            <HoverCard trigger={<Button label="Reviewer profile" variant="outline" />}>
              <HoverCardContent>
                <HoverCardHeader>
                  <HoverCardTitle text="Mira chen" />
                  <HoverCardDescription text="Reviewer / native runtime and gallery." />
                </HoverCardHeader>
                <Badge label="online" variant="accent" />
              </HoverCardContent>
            </HoverCard>
          </MatrixPanel>
        </View>
      );
    case "Toast":
      return (
        <View class="w-full flex-col gap-4">
          <MatrixPanel title="Toast types" note="Default / success / info / warning / error">
            <View class="flex-row flex-wrap items-center gap-2">
              <Button
                label="Default"
                variant="outline"
                size="sm"
                onPress={() => showToast("Event has been created.")}
              />
              <Button
                label="Success"
                variant="outline"
                size="sm"
                onPress={() => showToast("Event has been created.", null, "success")}
              />
              <Button
                label="Info"
                variant="outline"
                size="sm"
                onPress={() =>
                  showToast("Be at the area 10 minutes before the event time.", null, "info")
                }
              />
              <Button
                label="Warning"
                variant="outline"
                size="sm"
                onPress={() =>
                  showToast("Event start time cannot be earlier than 8am.", null, "warning")
                }
              />
              <Button
                label="Error"
                variant="outline"
                size="sm"
                onPress={() => showToast("Event has not been created.", null, "danger")}
              />
            </View>
          </MatrixPanel>
          <MatrixPanel title="With action" note="Timer / action / dismiss">
            <View class="flex-row flex-wrap items-center gap-2">
              <Button
                label="Show with undo"
                size="sm"
                onPress={() => {
                  showToast(
                    "Event has been created",
                    "Sunday, December 03, 2023 at 9:00 AM",
                    "success",
                    6000,
                    "Undo",
                    () => showToast("Undone", "The event was removed.", "info"),
                  );
                }}
              />
              <Button
                label="Show action"
                variant="outline"
                size="sm"
                onPress={() => {
                  showToast(
                    "Update available",
                    "Restart to apply the new runtime.",
                    "warning",
                    0,
                    "Restart",
                    () => showToast("Restarted", "The new runtime is active.", "success"),
                  );
                }}
              />
              <Button
                label="Dismiss all"
                variant="ghost"
                size="sm"
                onPress={() => {
                  dismissAllToasts();
                }}
              />
              <Button
                label="Controlled toast"
                variant="outline"
                size="sm"
                onPress={() => toastDemoOpen.set(true)}
              />
            </View>
            <Mono>GLOBAL STORE / 4000MS / TIMER PAUSES WHILE THE STACK IS EXPANDED</Mono>
          </MatrixPanel>
          <MatrixPanel
            title="Stack, replacement and pause"
            note="At most 3 visible · same id replaces · hover or focus pauses the remaining time"
          >
            <View class="flex-row flex-wrap items-center gap-2">
              <Button
                label="Push 4 toasts"
                size="sm"
                variant="outline"
                onPress={() => {
                  showToast("Build 1", "Queued result one.", "info", 8000);
                  showToast("Build 2", "Queued result two.", "info", 8000);
                  showToast("Build 3", "Queued result three.", "info", 8000);
                  showToast("Build 4", "Newest result pushes the oldest out.", "success", 8000);
                }}
              />
              <Button
                label="Replace same id"
                size="sm"
                variant="outline"
                onPress={() => {
                  toastReplaceId = showToast(
                    "Draft saved",
                    "Saved at 14:02.",
                    "success",
                    8000,
                  );
                  updateToast(
                    toastReplaceId,
                    "Draft updated",
                    "Saved at 14:03 in place.",
                    "success",
                    8000,
                  );
                }}
              />
              <Button
                label="Hover pause 10s"
                size="sm"
                variant="outline"
                onPress={() =>
                  showToast(
                    "Needs your attention",
                    "Hover or focus here to pause the 10 second timer.",
                    "warning",
                    10000,
                  )
                }
              />
              <Button
                label="Dismiss stack"
                size="sm"
                variant="ghost"
                onPress={() => dismissAllToasts()}
              />
            </View>
            <Mono>{"STACK MAX 3 · REPLACE BY ID · HOVER/FOCUS PAUSES · ACTION DOES NOT BUBBLE"}</Mono>
          </MatrixPanel>
          {toastDemoOpen() ? (
            <ToastHost placement="bottomRight">
              <Toast
                title="Controlled toast"
                description="This one is mounted explicitly by the app."
                tone="info"
                duration={4000}
                onTimeout={() => toastDemoOpen.set(false)}
                onClose={() => toastDemoOpen.set(false)}
              />
            </ToastHost>
          ) : null}
        </View>
      );
    default:
      return null;
  }
}

function MenuDemo(props: { kind: string }) {
  const accountOpen = signal(false);
  const accountSelection = signal("None");
  const viewOpen = signal(false);
  const showGrid = signal(true);
  const snapToPixels = signal(false);
  const density = signal("Comfortable");

  switch (props.kind) {
    case "ComboboxChips":
    case "ComboboxChip":
    case "ComboboxContent":
    case "ComboboxItem":
    case "ComboboxTrigger":
    case "ComboboxGroup":
    case "ComboboxLabel":
    case "ComboboxEmpty":
    case "ComboboxOption":
    case "ComboboxGroupLabel":
      return renderDemo("Combobox");
    case "CommandRow":
    case "CommandHeading":
    case "CommandEmpty":
    case "CommandShortcut":
    case "CommandSeparator":
      return renderDemo("Command");
    case "DropdownMenu":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Account menu" note="Labels / shortcuts / submenu">
            <View class="flex-row flex-wrap items-start gap-4">
              <DropdownMenu
                onOpenChange={(event) => accountOpen.set(event.open)}
                trigger={<DropdownMenuTrigger label="Open account menu" />}
              >
                <DropdownMenuLabel label="My account" />
                <DropdownMenuItem
                  label="Profile"
                  shortcut="Shift+CMD+P"
                  onSelect={() => accountSelection.set("Profile")}
                />
                <DropdownMenuItem
                  label="Billing"
                  shortcut="CMD+B"
                  onSelect={() => accountSelection.set("Billing")}
                />
                <DropdownMenuItem
                  label="Settings"
                  shortcut="CMD+S"
                  onSelect={() => accountSelection.set("Settings")}
                />
                <DropdownMenuItem
                  label="Keyboard shortcuts"
                  shortcut="CMD+K"
                  onSelect={() => accountSelection.set("Keyboard shortcuts")}
                />
                <DropdownMenuSeparator />
                <DropdownMenuItem label="Team" onSelect={() => accountSelection.set("Team")} />
                <DropdownMenuSub label="Invite users">
                  <DropdownMenuItem label="Email" />
                  <DropdownMenuItem label="Message" />
                  <DropdownMenuSeparator />
                  <DropdownMenuItem label="More..." />
                </DropdownMenuSub>
                <DropdownMenuItem
                  label="New Team"
                  shortcut="CMD+T"
                  onSelect={() => accountSelection.set("New team")}
                />
                <DropdownMenuSeparator />
                <DropdownMenuItem label="GitHub" />
                <DropdownMenuItem label="Support" />
                <DropdownMenuItem label="API" disabled />
                <DropdownMenuSeparator />
                <DropdownMenuItem label="Log out" shortcut="Shift+CMD+Q" />
              </DropdownMenu>
              <View class="min-w-[220px] flex-1 gap-2">
                <Eyebrow>State</Eyebrow>
                <Mono>{`Selected / ${accountSelection()}`}</Mono>
                <Mono>{`Menu / ${accountOpen() ? "Open" : "Closed"}`}</Mono>
              </View>
            </View>
          </MatrixPanel>
          <MatrixPanel title="States" note="Checks / radio / destructive">
            <View class="flex-row flex-wrap items-start gap-4">
              <DropdownMenu
                onOpenChange={(event) => viewOpen.set(event.open)}
                trigger={<DropdownMenuTrigger label="More" />}
              >
                <DropdownMenuLabel label="View" />
                <DropdownMenuCheckboxItem
                  label="Show grid"
                  checked={showGrid()}
                  onCheckedChange={(event) => showGrid.set(event.checked)}
                />
                <DropdownMenuCheckboxItem
                  label="Snap to pixels"
                  checked={snapToPixels()}
                  onCheckedChange={(event) => snapToPixels.set(event.checked)}
                />
                <DropdownMenuSeparator />
                <DropdownMenuRadioItem
                  label="Comfortable"
                  checked={density() === "Comfortable"}
                  onSelect={() => density.set("Comfortable")}
                />
                <DropdownMenuRadioItem
                  label="Compact"
                  checked={density() === "Compact"}
                  onSelect={() => density.set("Compact")}
                />
                <DropdownMenuSeparator />
                <DropdownMenuItem label="Duplicate" />
                <DropdownMenuItem label="Export" />
                <DropdownMenuSeparator />
                <DropdownMenuItem label="Archive" disabled />
                <DropdownMenuItem label="Delete" destructive />
              </DropdownMenu>
              <View class="min-w-[220px] flex-1 gap-2">
                <Eyebrow>TRIGGER</Eyebrow>
                <Mono>{`Grid / ${showGrid() ? "On" : "Off"}`}</Mono>
                <Mono>{`Snap / ${snapToPixels() ? "On" : "Off"}`}</Mono>
                <Mono>{`Density / ${density()}`}</Mono>
              </View>
            </View>
          </MatrixPanel>
        </View>
      );
    case "ContextMenu":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Editor context" note="Right click / long press">
            <View class="w-full flex-col gap-3">
              <ContextMenu
                trigger={<ContextMenuTrigger label="Right click the editor" />}
              >
                <ContextMenuItem label="Back" shortcut="CMD+[" />
                <ContextMenuItem label="Forward" shortcut="CMD+]" disabled />
                <ContextMenuItem label="Reload" shortcut="CMD+R" />
                <ContextMenuSub label="More tools">
                  <ContextMenuItem label="Save page..." />
                  <ContextMenuItem label="Create shortcut..." />
                  <ContextMenuItem label="Name window..." />
                  <ContextMenuSeparator />
                  <ContextMenuItem label="Developer tools" />
                  <ContextMenuSeparator />
                  <ContextMenuItem label="Delete" destructive />
                </ContextMenuSub>
                <ContextMenuSeparator />
                <ContextMenuCheckboxItem label="Show bookmarks" checked />
                <ContextMenuCheckboxItem label="Show full URLs" />
                <ContextMenuSeparator />
                <ContextMenuLabel label="People" />
                <ContextMenuRadioItem label="Pedro Duarte" checked />
                <ContextMenuRadioItem label="Colm Tuite" />
              </ContextMenu>
              <Mono>Destructive rows keep the same keyboard routing.</Mono>
            </View>
          </MatrixPanel>
          <MatrixPanel title="Row context" note="Actions for one record">
            <ContextMenu trigger={<ContextMenuTrigger label="Right click record" />}>
              <ContextMenuItem label="Open record" />
              <ContextMenuItem label="Duplicate" />
              <ContextMenuSeparator />
              <ContextMenuItem label="Inspect" shortcut="CMD+I" />
              <ContextMenuSeparator />
              <ContextMenuItem label="Remove" destructive />
            </ContextMenu>
          </MatrixPanel>
        </View>
      );
    case "Menubar":
      return (
        <View class="w-full flex-col gap-3">
          <Menubar accessibilityLabel="Application menu">
          <MenubarMenu
            label="File"
            onOpenChange={(event) => menuOpen.set(event.open)}
          >
            <MenubarItem label="New Tab" shortcut="CMD+T" onSelect={() => menuSelection.set("New tab")} />
            <MenubarItem label="New Window" shortcut="CMD+N" />
            <MenubarItem label="New Incognito Window" disabled />
            <MenubarSeparator />
            <MenubarSub label="Share">
              <MenubarItem label="Email link" />
              <MenubarItem label="Messages" />
              <MenubarItem label="Notes" />
            </MenubarSub>
            <MenubarSeparator />
            <MenubarItem label="Print..." shortcut="CMD+P" />
          </MenubarMenu>
          <MenubarMenu label="Edit">
            <MenubarItem label="Undo" shortcut="CMD+Z" />
            <MenubarItem label="Redo" shortcut="Shift+CMD+Z" />
            <MenubarSeparator />
            <MenubarSub label="Find">
              <MenubarItem label="Search the web" />
              <MenubarSeparator />
              <MenubarItem label="Find..." />
              <MenubarItem label="Find next" />
              <MenubarItem label="Find previous" />
            </MenubarSub>
            <MenubarSeparator />
            <MenubarItem label="Cut" />
            <MenubarItem label="Copy" />
            <MenubarItem label="Paste" />
          </MenubarMenu>
          <MenubarMenu label="View">
            <MenubarCheckboxItem label="Always show bookmarks bar" />
            <MenubarCheckboxItem label="Always show full URLs" checked />
            <MenubarSeparator />
            <MenubarItem label="Reload" inset shortcut="CMD+R" />
            <MenubarItem label="Force reload" inset disabled shortcut="Shift+CMD+R" />
            <MenubarSeparator />
            <MenubarItem label="Toggle fullscreen" inset />
            <MenubarItem label="Hide sidebar" inset />
          </MenubarMenu>
          <MenubarMenu label="Profiles">
            <MenubarRadioItem label="Andy" />
            <MenubarRadioItem label="Benoit" checked />
            <MenubarRadioItem label="Luis" />
            <MenubarSeparator />
            <MenubarItem label="Edit..." />
            <MenubarSeparator />
            <MenubarItem label="Add profile..." />
          </MenubarMenu>
          </Menubar>
          <Text class="font-mono text-xs text-muted-foreground">
            {`Menu / ${menuOpen() ? "Open" : "Closed"} / action / ${menuSelection().toLowerCase()}`}
          </Text>
        </View>
      );
    case "ApplicationMenuBar":
      return (
        <View class="w-full flex-col gap-3">
          <ApplicationMenuBar />
          <View class="border border-border bg-card p-4">
            <Text class="font-mono text-xs font-bold text-foreground">
              File   Edit   View   Window   Help
            </Text>
            <Text class="mt-2 font-mono text-[11px] leading-4 text-muted-foreground">
              The platform's application menu is the source of truth. NSH draws this ASCII bar where the
              desktop does not provide one; macOS keeps its system menu bar.
            </Text>
          </View>
        </View>
      );
    case "Select":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Controlled" note={`Value / ${selectValue()}`}>
            <View class="w-full max-w-[420px]">
              <Select
                value={selectValue()}
                placeholder="Choose a family"
                onValueChange={(event) => selectValue.set(event.value ?? "")}
              >
                <SelectTrigger accessibilityLabel="Component family">
                  <SelectValue placeholder="Choose a family" />
                </SelectTrigger>
                <SelectContent>
                  <SelectGroup>
                    <SelectLabel label="Families" />
                    <SelectItem value="core" title="Core" />
                    <SelectItem value="forms" title="Forms" />
                    <SelectItem value="overlays" title="Overlays" />
                  </SelectGroup>
                </SelectContent>
              </Select>
            </View>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Default" note="First option">
              <Select defaultValue="day" placeholder="Period">
                <SelectTrigger accessibilityLabel="Period">
                  <SelectValue placeholder="Period" />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="day" title="Day" />
                  <SelectItem value="week" title="Week" />
                  <SelectItem value="month" title="Month" />
                </SelectContent>
              </Select>
            </StateCell>
            <StateCell label="Disabled" note="Current value visible">
              <Select value="locked" disabled>
                <SelectTrigger accessibilityLabel="Locked select">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="locked" title="Locked" />
                </SelectContent>
              </Select>
            </StateCell>
          </View>
        </View>
      );
    case "Combobox": {
      const singleCombo = signal<string[]>([]);
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Multi-select" note={`${comboValue().length} SELECTED`}>
            <View class="w-full max-w-[420px]">
              <Combobox
                multiple
                value={comboValue()}
                placeholder="Select families"
                accessibilityLabel="Families"
                onValueChange={(event) => comboValue.set(event.value)}
              >
                <ComboboxChips />
                <ComboboxTrigger />
                <ComboboxContent>
                  <ComboboxItem value="core" title="Core" />
                  <ComboboxItem value="forms" title="Forms" />
                  <ComboboxItem value="overlays" title="Overlays" />
                  <ComboboxEmpty label="No matching family" />
                </ComboboxContent>
              </Combobox>
            </View>
          </MatrixPanel>
          <View class="w-full flex-col gap-4 md:flex-row">
            <StateCell label="Single" note={`Value / ${singleCombo()[0] ?? "None"}`}>
              <Combobox
                value={singleCombo()}
                placeholder="Select a theme"
                accessibilityLabel="Theme tone"
                onValueChange={(event) => singleCombo.set(event.value)}
              >
                <ComboboxTrigger />
                <ComboboxContent>
                  <ComboboxItem value="paper" title="Paper" />
                  <ComboboxItem value="ink" title="Ink" />
                  <ComboboxItem value="acid" title="Acid" />
                  <ComboboxEmpty label="No matching theme" />
                </ComboboxContent>
              </Combobox>
            </StateCell>
            <StateCell label="Disabled" note="Readable value">
              <Combobox value={["locked"]} multiple disabled accessibilityLabel="Locked combobox">
                <ComboboxChips />
                <ComboboxTrigger />
                <ComboboxContent>
                  <ComboboxItem value="locked" title="Locked" />
                </ComboboxContent>
              </Combobox>
            </StateCell>
          </View>
        </View>
      );
    }
    case "Command":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Command palette" note="Filter + keyboard">
            <Command
              items={[
                { id: "run", label: "Run build", shortcut: "mod+r", group: "Build" },
                { id: "test", label: "Test components", shortcut: "mod+t", group: "Build" },
                { id: "docs", label: "Open docs", group: "Reference", keywords: ["manual"] },
              ]}
              placeholder="Search commands..."
              accessibilityLabel="Command palette"
            />
          </MatrixPanel>
          <MatrixPanel title="Parts" note="Row, heading, empty">
            <Command
              items={[
                { id: "run", label: "Run build", group: "Build" },
                { id: "test", label: "Test components", group: "Build" },
              ]}
              placeholder="Search commands..."
              accessibilityLabel="Parts command palette"
              renderItem={(entry) => <CommandRow entry={entry} />}
              renderGroup={(group) => <CommandHeading group={group} />}
            />
          </MatrixPanel>
          <MatrixPanel title="Prefix trigger + meta" note="Recent / source badges / detail / footer">
            <View class="w-full max-w-[560px]">
              <Command
                trigger="/"
                items={[
                  { id: "review", label: "review", shortcut: "mod+shift+r", group: "Recent" },
                  { id: "compact", label: "compact", shortcut: "mod+shift+c", group: "Session" },
                  { id: "new", label: "new", group: "Session", keywords: ["reset", "chat"] },
                  { id: "deploy", label: "deploy", group: "Project" },
                ]}
                meta={[
                  {
                    id: "review",
                    description: "Review working tree changes",
                    source: "project",
                    recent: true,
                  },
                  {
                    id: "compact",
                    description: "Summarize and free context",
                    source: "builtin",
                    recent: true,
                  },
                  {
                    id: "new",
                    description: "Start a fresh conversation",
                    source: "builtin",
                  },
                  {
                    id: "deploy",
                    description: "Run the release pipeline",
                    source: "skill",
                  },
                ]}
                showRecent
                showDetail
                showFooterHints
                empty="No matching command"
                emptySuggestion="/review or /compact"
                placeholder="Type a slash command..."
                accessibilityLabel="Slash command palette"
                onSelect={(event) => commandLog.set(`COMMAND / ${event.id}`)}
                onCancel={() => commandLog.set("COMMAND / cancelled")}
              />
              <Mono>{commandLog()}</Mono>
            </View>
          </MatrixPanel>
        </View>
      );
    case "NavigationMenu":
      return (
        <View class="w-full flex-col gap-3">
          <NavigationMenu
            accessibilityLabel="Product sections"
            open={navigationOpen()}
            onOpenChange={(event) => navigationOpen.set(event.open)}
            onSelect={(event) => navigationSelection.set(event.id)}
            items={[
              {
                label: "Components",
                items: [
                  { value: "controls", title: "Controls" },
                  { value: "forms", title: "Forms" },
                  { value: "overlays", title: "Overlays" },
                ],
              },
              {
                label: "Reference",
                items: [
                  { value: "tokens", title: "Tokens" },
                  { value: "patterns", title: "Patterns" },
                ],
              },
            ]}
          />
          <Text class="font-mono text-xs text-muted-foreground">
            {`Viewport / ${navigationOpen() ? "Open" : "Closed"} / select / ${navigationSelection()}`}
          </Text>
        </View>
      );
    default:
      return null;
  }
}

function NavigationDemo(props: { kind: string }) {
  switch (props.kind) {
    case "Accordion":
      return (
        <View class="w-full max-w-[720px]">
          <Accordion collapsible defaultValue={["item-1"]}>
            <AccordionItem value="item-1">
              <AccordionTrigger label="Product information" />
              <AccordionContent>
                <View class="gap-3">
                  <Muted>
                    Our flagship product combines cutting-edge technology with a sleek design. Built
                    with premium materials, it offers reliable performance and an intuitive interface.
                  </Muted>
                  <Muted>
                    Key features include advanced processing capabilities and a workflow designed for
                    beginners and experts alike.
                  </Muted>
                </View>
              </AccordionContent>
            </AccordionItem>
            <AccordionItem value="item-2">
              <AccordionTrigger label="Shipping details" />
              <AccordionContent>
                <View class="gap-3">
                  <Muted>Worldwide shipping through trusted courier partners.</Muted>
                  <Muted>Standard delivery takes 3-5 days. Express delivery takes 1-2 days.</Muted>
                </View>
              </AccordionContent>
            </AccordionItem>
            <AccordionItem value="item-3">
              <AccordionTrigger label="Return policy" />
              <AccordionContent>
                <View class="gap-3">
                  <Muted>A 30-day return policy applies to every purchase.</Muted>
                  <Muted>Returns include free shipping and refunds within 48 hours.</Muted>
                </View>
              </AccordionContent>
            </AccordionItem>
          </Accordion>
        </View>
      );
    case "Calendar":
      return (
        <View class="w-full gap-4">
          <View class="w-full flex-col gap-4 xl:flex-row xl:items-start">
            <View class="min-w-0 flex-1">
              <MatrixPanel title="Single" note="One selected date">
                <Calendar
                  mode="single"
                  defaultSelected="2026-12-12"
                  previousAccessibilityLabel="Previous month, single"
                  nextAccessibilityLabel="Next month, single"
                  onSelect={(event) => lastCommand.set(String(event.value ?? ""))}
                />
              </MatrixPanel>
            </View>
            <View class="min-w-0 flex-1">
              <MatrixPanel title="Range" note="Inclusive endpoints">
                <View class="gap-2">
                  <Calendar
                    mode="range"
                    defaultSelected={["2026-12-08", "2026-12-12"]}
                    previousAccessibilityLabel="Previous month, range"
                    nextAccessibilityLabel="Next month, range"
                  />
                  <Text class="font-mono text-[11px] text-muted-foreground">Two endpoints / inclusive range</Text>
                </View>
              </MatrixPanel>
            </View>
          </View>
          <MatrixPanel title="Outside days + disabled dates" note="Context and constraints">
            <View class="w-full flex-col gap-4 xl:flex-row xl:items-start">
              <View class="gap-2">
                <Calendar
                  mode="single"
                  defaultSelected="2026-12-03"
                  showOutsideDays
                  previousAccessibilityLabel="Previous month, outside"
                  nextAccessibilityLabel="Next month, outside"
                />
                <Text class="font-mono text-[11px] text-muted-foreground">Adjacent month days keep context</Text>
              </View>
              <View class="gap-2">
                <Calendar
                  mode="single"
                  defaultSelected="2026-12-15"
                  disabledMatcher={{ before: "2026-12-12" }}
                  previousAccessibilityLabel="Previous month, disabled"
                  nextAccessibilityLabel="Next month, disabled"
                />
                <Text class="font-mono text-[11px] text-muted-foreground">Dates before Dec 12 are disabled</Text>
              </View>
            </View>
          </MatrixPanel>
        </View>
      );
    case "Carousel":
      return (
        <View class="w-full gap-5" testID="core-carousel">
          <View class="w-full flex-col gap-5 lg:flex-row lg:items-start">
            <View class="min-w-0 flex-1">
            <MatrixPanel title="Horizontal" note="Swipe / previous / next">
              <View class="w-full max-w-[380px]">
                <Carousel accessibilityLabel="Release notes">
                  <CarouselContent>
                    {[1, 2, 3, 4, 5].map((index) => (
                      <CarouselItem accessibilityLabel={`Release slide ${index}`}>
                        <View class="border border-border bg-card p-2">
                          <View class="h-[180px] items-center justify-center border border-border bg-muted">
                            <Text class="font-mono text-4xl font-bold tracking-widest text-accent-foreground">
                              {String(index)}
                            </Text>
                          </View>
                        </View>
                      </CarouselItem>
                    ))}
                  </CarouselContent>
                  <View class="mt-3 flex-row items-center justify-between">
                    <CarouselPrevious>
                      <Text>{"<"}</Text>
                    </CarouselPrevious>
                    <CarouselPagination accessibilityLabel="Release slides">
                      {[0, 1, 2, 3, 4].map((index) => (
                        <CarouselPaginationItem index={index}>
                          <Text>{String(index + 1)}</Text>
                        </CarouselPaginationItem>
                      ))}
                    </CarouselPagination>
                    <CarouselNext>
                      <Text>{">"}</Text>
                    </CarouselNext>
                  </View>
                </Carousel>
              </View>
            </MatrixPanel>
            </View>
            <View class="min-w-0 flex-1">
            <MatrixPanel title="Vertical" note="Up / down">
              <View class="w-full max-w-[380px]">
                <Carousel orientation="vertical" accessibilityLabel="Vertical examples">
                  <CarouselContent contentClass="h-[172px]">
                    {["Alpha", "Beta", "Gamma"].map((label) => (
                      <CarouselItem accessibilityLabel={`Vertical slide ${label}`}>
                        <View class="h-[140px] items-center justify-center border border-border bg-card p-4">
                          <Text class="font-mono text-lg font-bold tracking-widest">{label}</Text>
                          <Muted>Native vertical movement</Muted>
                        </View>
                      </CarouselItem>
                    ))}
                  </CarouselContent>
                  <View class="mt-3 flex-row items-center justify-between">
                    <CarouselPrevious>
                      <Text>{"^"}</Text>
                    </CarouselPrevious>
                    <CarouselNext>
                      <Text>{"v"}</Text>
                    </CarouselNext>
                  </View>
                </Carousel>
              </View>
            </MatrixPanel>
            </View>
          </View>
          <MatrixPanel title="Paginated" note="One of three">
            <View class="w-full max-w-[520px]">
              <Carousel accessibilityLabel="Component families">
                <CarouselContent>
                  <CarouselItem accessibilityLabel="Foundations">
                    <Card eyebrow="Slide / 01" title="Foundations">
                      <Muted>Pixel primitives, dense controls and native form behavior.</Muted>
                    </Card>
                  </CarouselItem>
                  <CarouselItem accessibilityLabel="Overlays">
                    <Card eyebrow="Slide / 02" title="Overlays">
                      <Muted>Modal shells, popovers and transient feedback.</Muted>
                    </Card>
                  </CarouselItem>
                  <CarouselItem accessibilityLabel="Data">
                    <Card eyebrow="Slide / 03" title="Data">
                      <Muted>Tables, charts, trees and terminal recipes.</Muted>
                    </Card>
                  </CarouselItem>
                </CarouselContent>
                <View class="mt-3 flex-row items-center justify-between">
                  <CarouselPrevious>
                    <Text>{"<"}</Text>
                  </CarouselPrevious>
                  <CarouselPagination accessibilityLabel="Family slides">
                    <CarouselPaginationItem index={0}>
                      <Text>1</Text>
                    </CarouselPaginationItem>
                    <CarouselPaginationItem index={1}>
                      <Text>2</Text>
                    </CarouselPaginationItem>
                    <CarouselPaginationItem index={2}>
                      <Text>3</Text>
                    </CarouselPaginationItem>
                  </CarouselPagination>
                  <CarouselNext>
                    <Text>{">"}</Text>
                  </CarouselNext>
                </View>
              </Carousel>
            </View>
          </MatrixPanel>
        </View>
      );
    case "Collapsible":
      return (
        <View class="w-full max-w-[460px]">
          <Collapsible>
            <View class="flex-row items-center justify-between gap-4 px-1">
              <Text class="text-sm font-bold">@nsh-glyph starred 3 repositories</Text>
              <CollapsibleTrigger label="Toggle repositories" />
            </View>
            <View class="gap-2 pt-2">
              <View class="border border-border px-4 py-2">
                <Mono>@nsh-glyph/primitives</Mono>
              </View>
              <CollapsibleContent>
                <View class="gap-2">
                  <View class="border border-border px-4 py-2">
                    <Mono>@nsh-glyph/tokens</Mono>
                  </View>
                  <View class="border border-border px-4 py-2">
                    <Mono>@nsh-glyph/cli</Mono>
                  </View>
                </View>
              </CollapsibleContent>
            </View>
          </Collapsible>
        </View>
      );
    case "Tabs":
      return (
        <View class="w-full flex-col gap-5 lg:flex-row lg:items-start">
          <View class="w-full max-w-[420px]">
            <Tabs defaultValue="account">
              <TabsList accessibilityLabel="Account tabs">
                <TabsTrigger value="account" label="Account" />
                <TabsTrigger value="password" label="Password" />
              </TabsList>
              <TabsContent value="account">
                <Card class="w-full">
                  <CardHeader>
                    <CardTitle text="Account" />
                    <CardDescription text="Make changes to your account here. Click save when done." />
                  </CardHeader>
                  <CardContent>
                    <View class="gap-4">
                      <Field label="Name">
                        <Input defaultValue="Pedro Duarte" accessibilityLabel="Name" />
                      </Field>
                      <Field label="Username">
                        <Input defaultValue="@peduarte" accessibilityLabel="Username" />
                      </Field>
                    </View>
                  </CardContent>
                  <CardFooter>
                    <Button
                      label="Save changes"
                      size="sm"
                      onPress={() => showToast("Account saved", "Profile settings updated.", "success")}
                    />
                  </CardFooter>
                </Card>
              </TabsContent>
              <TabsContent value="password">
                <Card class="w-full">
                  <CardHeader>
                    <CardTitle text="Password" />
                    <CardDescription text="Change your password here. After saving you will be logged out." />
                  </CardHeader>
                  <CardContent>
                    <View class="gap-4">
                      <Field label="Current password">
                        <Input defaultValue="nsh-glyph" masked accessibilityLabel="Current password" />
                      </Field>
                      <Field label="New password">
                        <Input defaultValue="pixel-grid" masked accessibilityLabel="New password" />
                      </Field>
                    </View>
                  </CardContent>
                  <CardFooter>
                    <Button label="Save password" size="sm" />
                  </CardFooter>
                </Card>
              </TabsContent>
            </Tabs>
          </View>
          <View class="min-w-0 flex-1 gap-5">
            <MatrixPanel title="Line" note="Underline without a track">
              <Tabs defaultValue="overview">
                <TabsList variant="line" accessibilityLabel="Line tabs">
                  <TabsTrigger value="overview" label="Overview" />
                  <TabsTrigger value="analytics" label="Analytics" />
                  <TabsTrigger value="reports" label="Reports" />
                </TabsList>
                <TabsContent value="overview">
                  <Mono>Overview / summary panel</Mono>
                </TabsContent>
                <TabsContent value="analytics">
                  <Mono>ANALYTICS / TRAFFIC PANEL</Mono>
                </TabsContent>
                <TabsContent value="reports">
                  <Mono>REPORTS / EXPORT PANEL</Mono>
                </TabsContent>
              </Tabs>
            </MatrixPanel>
            <MatrixPanel title="Vertical" note="Side rail / disabled item">
              <Tabs defaultValue="general" orientation="vertical">
                <TabsList accessibilityLabel="Settings tabs">
                  <TabsTrigger value="general" label="General" />
                  <TabsTrigger value="security" label="Security" />
                  <TabsTrigger value="billing" label="Billing" disabled />
                </TabsList>
                <TabsContent value="general">
                  <Mono>General / profile and locale</Mono>
                </TabsContent>
                <TabsContent value="security">
                  <Mono>SECURITY / SESSIONS AND KEYS</Mono>
                </TabsContent>
                <TabsContent value="billing">
                  <Mono>BILLING / UNAVAILABLE</Mono>
                </TabsContent>
              </Tabs>
            </MatrixPanel>
            <MatrixPanel
              title="Session tabs"
              note="Closable · unread/running glyphs · 6 inline + overflow menu · drag or Alt+←→ reorder"
            >
              <View class="w-full gap-3">
                <Tabs
                  value={gallerySessionTab()}
                  reorderable
                  onValueChange={(event) => {
                    gallerySessionTab.set(event.value);
                    gallerySessionLog.set(`SESSIONS / ${event.value}`);
                  }}
                  onClose={(event) => {
                    const closing = gallerySessionTabs().find((tab) => tab.id === event.value);
                    if (!closing) return;
                    const remaining = gallerySessionTabs().filter((tab) => tab.id !== event.value);
                    gallerySessionTabs.set(remaining);
                    galleryClosedSessions = [closing, ...galleryClosedSessions];
                    if (gallerySessionTab() === event.value) {
                      gallerySessionTab.set(remaining[0]?.id ?? "");
                    }
                    gallerySessionLog.set(
                      `CLOSE / ${closing.label} · ${remaining.length} open · reopen available`,
                    );
                  }}
                  onReorder={(event) => {
                    const ordered = event.order
                      .map((id) => gallerySessionTabs().find((tab) => tab.id === id))
                      .filter((tab): tab is GallerySessionTab => Boolean(tab));
                    gallerySessionTabs.set(ordered);
                    gallerySessionLog.set(`REORDER / ${event.order.join(" < ")}`);
                  }}
                >
                  <TabsList maxVisible={6} accessibilityLabel="Session tabs">
                    {gallerySessionTabs().map((tab) => (
                      <TabsTrigger
                        value={tab.id}
                        label={tab.label}
                        closable
                        unread={tab.unread}
                        running={tab.running}
                        badge={tab.badge}
                      />
                    ))}
                  </TabsList>
                  {gallerySessionTabs().map((tab) => (
                    <TabsContent value={tab.id}>
                      <Mono>{`${tab.label} transcript · ${
                        tab.running ? "running" : tab.unread ? "unread" : "idle"
                      }`}</Mono>
                    </TabsContent>
                  ))}
                </Tabs>
                <View class="flex-row flex-wrap items-center gap-2">
                  <Button
                    label="New session"
                    size="xs"
                    variant="outline"
                    onPress={() => {
                      const next = gallerySessionTabs().length + 1;
                      const tab: GallerySessionTab = {
                        id: `s${next}-${gallerySessionTabs().length}`,
                        label: `session ${next}`,
                      };
                      gallerySessionTabs.set([...gallerySessionTabs(), tab]);
                      gallerySessionTab.set(tab.id);
                      gallerySessionLog.set(`NEW / ${tab.label} · overflow +${Math.max(0, gallerySessionTabs().length - 6)}`);
                    }}
                  />
                  <Button
                    label="Reopen last closed"
                    size="xs"
                    variant="outline"
                    onPress={() => {
                      const last = galleryClosedSessions.shift();
                      if (!last) {
                        gallerySessionLog.set("REOPEN / nothing closed");
                        return;
                      }
                      gallerySessionTabs.set([...gallerySessionTabs(), last]);
                      gallerySessionTab.set(last.id);
                      gallerySessionLog.set(`REOPEN / ${last.label}`);
                    }}
                  />
                  <Button
                    label="Reset sessions"
                    size="xs"
                    variant="ghost"
                    onPress={() => {
                      gallerySessionTabs.set([
                        { id: "s1", label: "auth", unread: true },
                        { id: "s2", label: "scroll", running: true, badge: "1" },
                        { id: "s3", label: "gallery" },
                        { id: "s4", label: "docs" },
                        { id: "s5", label: "settings" },
                        { id: "s6", label: "tabs", badge: "0" },
                        { id: "s7", label: "queue", unread: true },
                        { id: "s8", label: "theme" },
                        { id: "s9", label: "release" },
                      ]);
                      gallerySessionTab.set("s1");
                      galleryClosedSessions = [];
                      gallerySessionLog.set("SESSIONS / reset · 9 open");
                    }}
                  />
                </View>
                <Mono>{gallerySessionLog()}</Mono>
              </View>
            </MatrixPanel>
            <MatrixPanel
              title="File tab strip"
              note="Close tab only · 5 inline + overflow · 12 max · drag or Alt+←→ reorder"
            >
              <View class="w-full gap-3">
                <Tabs
                  value={galleryFileSelected()}
                  reorderable
                  onValueChange={(event) => {
                    const current = galleryFileTabs();
                    const selectedTab = current.find((tab) => tab.id === event.value);
                    galleryFileTabs.set(
                      current.map((tab) =>
                        tab.id === event.value ? { ...tab, unread: false } : tab,
                      ),
                    );
                    galleryFileSelected.set(event.value);
                    galleryFileLog.set(
                      `SELECT / ${selectedTab?.label ?? event.value} · remembered ${
                        selectedTab?.view.mode ?? "source"
                      } @ ${selectedTab?.view.scroll ?? 0}px`,
                    );
                  }}
                  onClose={(event) => {
                    const closing = galleryFileTabs().find((tab) => tab.id === event.value);
                    if (!closing) return;
                    const remaining = galleryFileTabs().filter((tab) => tab.id !== event.value);
                    galleryFileTabs.set(remaining);
                    galleryFileClosed.set([closing, ...galleryFileClosed()]);
                    if (galleryFileSelected() === event.value) {
                      galleryFileSelected.set(remaining[0]?.id ?? "");
                    }
                    galleryFileLog.set(
                      `CLOSE / ${closing.label} tab only · file untouched · ${remaining.length} open`,
                    );
                  }}
                  onAdd={() => {
                    const tab = addGalleryFile();
                    galleryFileLog.set(
                      tab
                        ? `ADD / ${tab.label} · ${galleryFileTabs().length} open`
                        : "[!] Max 12 tabs · close one before adding another",
                    );
                  }}
                  onReorder={(event) => {
                    const ordered = event.order
                      .map((id) => galleryFileTabs().find((tab) => tab.id === id))
                      .filter((tab): tab is GalleryFileTab => Boolean(tab));
                    galleryFileTabs.set(ordered);
                    galleryFileLog.set(`REORDER / ${event.order.join(" < ")}`);
                  }}
                >
                  <TabsList
                    accessibilityLabel="Preview file tabs"
                    maxVisible={5}
                    addable
                    maxTabs={12}
                  >
                    {galleryFileTabs().map((tab) => (
                      <TabsTrigger
                        value={tab.id}
                        label={tab.label}
                        closable
                        unread={tab.unread}
                        running={tab.running}
                      />
                    ))}
                  </TabsList>
                  {galleryFileTabs().map((tab) => (
                    <TabsContent value={tab.id}>
                      <View class="w-full flex-col gap-2 border border-border bg-background p-3">
                        <View class="flex-row flex-wrap items-center justify-between gap-2">
                          <Text class="font-mono text-xs font-bold text-foreground">
                            {tab.path}
                          </Text>
                          <Badge
                            label={`${
                              tab.view.mode === "source" ? "Source" : "Rendered"
                            } · scroll ${tab.view.scroll}px`}
                            variant="outline"
                          />
                        </View>
                        <Text class="font-mono text-[11px] text-muted-foreground">
                          Host remembers view per tab · closing only removes the tab, never the file
                        </Text>
                      </View>
                    </TabsContent>
                  ))}
                </Tabs>
                {galleryFileTabs().length === 0 ? (
                  <Text class="font-mono text-[11px] text-muted-foreground">
                    [i] No open tabs · use + or Reopen to restore a preview.
                  </Text>
                ) : null}
                <View class="flex-row flex-wrap items-center gap-2">
                  <Button
                    label="Add file"
                    size="xs"
                    variant="outline"
                    onPress={() => {
                      const tab = addGalleryFile();
                      galleryFileLog.set(
                        tab
                          ? `ADD / ${tab.label} · ${galleryFileTabs().length} open`
                          : "[!] Max 12 tabs · close one before adding another",
                      );
                    }}
                  />
                  <Button
                    label="Fill to 12"
                    size="xs"
                    variant="outline"
                    onPress={() => {
                      let added = 0;
                      while (addGalleryFile()) added += 1;
                      galleryFileLog.set(
                        added > 0
                          ? `FILL / +${added} tabs · ${galleryFileTabs().length}/12 open · + disabled`
                          : "[!] Max 12 tabs already open",
                      );
                    }}
                  />
                  <Button
                    label="Single tab"
                    size="xs"
                    variant="outline"
                    onPress={() => {
                      const first = galleryFileInitial()[0];
                      galleryFileTabs.set([first]);
                      galleryFileSelected.set(first.id);
                      galleryFileLog.set("SINGLE / 1 open tab · no overflow");
                    }}
                  />
                  <Button
                    label="Reopen closed"
                    size="xs"
                    variant="outline"
                    onPress={() => {
                      const [last, ...rest] = galleryFileClosed();
                      if (!last) {
                        galleryFileLog.set("REOPEN / nothing closed");
                        return;
                      }
                      if (galleryFileTabs().length >= 12) {
                        galleryFileLog.set("[!] Max 12 tabs · close one before reopening");
                        return;
                      }
                      galleryFileClosed.set(rest);
                      galleryFileTabs.set([...galleryFileTabs(), last]);
                      galleryFileSelected.set(last.id);
                      galleryFileLog.set(
                        `REOPEN / ${last.label} · view ${
                          last.view.mode === "source" ? "Source" : "Rendered"
                        } @ ${last.view.scroll}px`,
                      );
                    }}
                  />
                  <Button
                    label="Scroll +40"
                    size="xs"
                    variant="ghost"
                    onPress={() => {
                      const current = galleryFileTabs().find(
                        (tab) => tab.id === galleryFileSelected(),
                      );
                      if (!current) {
                        galleryFileLog.set("[i] No selected tab");
                        return;
                      }
                      const scroll = current.view.scroll + 40;
                      updateGalleryFileView(current.id, { scroll });
                      galleryFileLog.set(
                        `SCROLL / ${current.label} remembered at ${scroll}px`,
                      );
                    }}
                  />
                  <Button
                    label={
                      galleryFileTabs().find((tab) => tab.id === galleryFileSelected())?.view.mode ===
                      "source"
                        ? "Switch to rendered"
                        : "Switch to source"
                    }
                    size="xs"
                    variant="ghost"
                    onPress={() => {
                      const current = galleryFileTabs().find(
                        (tab) => tab.id === galleryFileSelected(),
                      );
                      if (!current) {
                        galleryFileLog.set("[i] No selected tab");
                        return;
                      }
                      const mode = current.view.mode === "source" ? "rendered" : "source";
                      updateGalleryFileView(current.id, { mode });
                      galleryFileLog.set(
                        `VIEW / ${current.label} → ${
                          mode === "source" ? "Source" : "Rendered"
                        } · remembered`,
                      );
                    }}
                  />
                  <Button
                    label="Reset tabs"
                    size="xs"
                    variant="ghost"
                    onPress={resetGalleryFiles}
                  />
                </View>
                <Mono>{galleryFileLog()}</Mono>
              </View>
            </MatrixPanel>
            <MatrixPanel
              title="Order probe"
              note="Middle insert · 6 inline + overflow · Alt+←→ reorder"
            >
              <View class="w-full gap-3">
                <Tabs
                  value={galleryTabOrderSelected()}
                  reorderable
                  onValueChange={(event) => galleryTabOrderSelected.set(event.value)}
                  onReorder={(event) => {
                    galleryTabOrderProbe.set(event.order);
                    galleryTabOrderLog.set(`PROBE REORDER / ${event.order.join(" < ")}`);
                  }}
                >
                  <TabsList maxVisible={6} accessibilityLabel="Order probe tabs">
                    {galleryTabOrderProbe().map((id) => (
                      <TabsTrigger
                        value={id}
                        label={id}
                        focusable={id === galleryTabOrderSelected()}
                        ref={(node) => {
                          galleryTabOrderRefs.set(id, node);
                        }}
                      />
                    ))}
                  </TabsList>
                  {galleryTabOrderProbe().map((id) => (
                    <TabsContent value={id}>
                      <Mono>{`PROBE PANEL / ${id}`}</Mono>
                    </TabsContent>
                  ))}
                </Tabs>
                <View class="flex-row flex-wrap items-center gap-2">
                  <Button
                    label="Insert mid"
                    size="xs"
                    variant="outline"
                    onPress={() => {
                      const current = galleryTabOrderProbe();
                      if (current.includes("x")) return;
                      const next = [current[0], "x", ...current.slice(1)];
                      galleryTabOrderProbe.set(next);
                      galleryTabOrderLog.set(`PROBE / insert x → ${next.join(" ")}`);
                    }}
                  />
                  <Button
                    label="Reset probe"
                    size="xs"
                    variant="ghost"
                    onPress={() => {
                      galleryTabOrderProbe.set(["a", "b", "c", "d", "e", "f", "g"]);
                      galleryTabOrderSelected.set("a");
                      galleryTabOrderLog.set("PROBE / reset · 7 tabs");
                    }}
                  />
                  <Button
                    label="Focus selected tab"
                    size="xs"
                    variant="ghost"
                    onPress={() => {
                      galleryTabOrderRefs.get(galleryTabOrderSelected())?.focus();
                    }}
                  />
                </View>
                <Mono>{galleryTabOrderLog()}</Mono>
              </View>
            </MatrixPanel>
          </View>
        </View>
      );
    case "Stepper":
      return (
        <View class="gap-5">
          <Stepper steps={["Plan", "Build", "Verify", "Ship"]} current={step()} />
          <View class="flex-row gap-2">
            <Button label="Back" size="sm" variant="outline" onPress={() => step.update((value) => Math.max(0, value - 1))} />
            <Button label="Advance" size="sm" onPress={() => step.update((value) => Math.min(4, value + 1))} />
          </View>
        </View>
      );
    case "Toolbar": {
      const lastAction = signal("None");
      const fire = (name: string) => () => {
        lastAction.set(name);
        showToast("Toolbar", `Action: ${name}`, "info");
      };
      return (
        <View class="w-full gap-4" testID="core-toolbar">
          <MatrixPanel title="Horizontal" note={`LAST / ${lastAction()}`}>
            <Toolbar accessibilityLabel="Document actions">
              <View class="w-full flex-row flex-wrap items-center gap-2">
                <ToolbarGroup accessibilityLabel="History">
                  <Button label="Back" variant="outline" size="sm" onPress={fire("Back")} />
                  <Button label="Forward" variant="outline" size="sm" onPress={fire("Forward")} />
                </ToolbarGroup>
                <ToolbarSeparator />
                <ToolbarGroup accessibilityLabel="Document">
                  <Button label="Open" variant="ghost" size="sm" onPress={fire("Open")} />
                  <Button label="Save" size="sm" onPress={fire("Save")} />
                </ToolbarGroup>
              </View>
            </Toolbar>
          </MatrixPanel>
          <MatrixPanel title="Publish" note="Accent action">
            <View class="flex-row flex-wrap items-center gap-2">
              <Button label="Preview" variant="outline" size="sm" onPress={fire("Preview")} />
              <Button label="Ship" variant="ascii" size="sm" onPress={fire("Ship")} />
            </View>
          </MatrixPanel>
          <MatrixPanel title="Vertical" note="Side-rail">
            <View class="w-fit">
              <Toolbar orientation="vertical" accessibilityLabel="Vertical document actions">
                <ToolbarGroup accessibilityLabel="History">
                  <Button label="Back" variant="outline" size="sm" onPress={fire("Back")} />
                  <Button label="Forward" variant="outline" size="sm" onPress={fire("Forward")} />
                </ToolbarGroup>
                <ToolbarSeparator orientation="vertical" />
                <ToolbarGroup accessibilityLabel="Document">
                  <Button label="Open" variant="ghost" size="sm" onPress={fire("Open")} />
                  <Button label="Save" size="sm" onPress={fire("Save")} />
                </ToolbarGroup>
              </Toolbar>
            </View>
          </MatrixPanel>
        </View>
      );
    }
    case "Resizable":
      return (
        <View class="w-full gap-5">
          <MatrixPanel title="Nested split" note="Drag the dividers">
            <ResizablePanelGroup
              orientation="horizontal"
              handleAccessibilityLabel="Resize panels"
              class="h-[260px] w-full max-w-[560px]"
            >
              <ResizablePanel size={220} minSize={140}>
                <View class="h-full items-center justify-center gap-2 bg-card p-4">
                  <Eyebrow>01 / SOURCE</Eyebrow>
                  <Mono>{"> source tree"}</Mono>
                </View>
              </ResizablePanel>
              <ResizablePanel size={300} minSize={160}>
                <ResizablePanelGroup
                  orientation="vertical"
                  handleAccessibilityLabel="Resize rows"
                  class="h-full w-full"
                >
                  <ResizablePanel size={130} minSize={80}>
                    <View class="h-full items-center justify-center gap-2 bg-background p-4">
                      <Eyebrow>02 / INSPECTOR</Eyebrow>
                      <Mono>{"> properties"}</Mono>
                    </View>
                  </ResizablePanel>
                  <ResizablePanel size={130} minSize={80}>
                    <View class="h-full items-center justify-center gap-2 bg-card p-4">
                      <Eyebrow>03 / PREVIEW</Eyebrow>
                      <Mono>{"> live output"}</Mono>
                    </View>
                  </ResizablePanel>
                </ResizablePanelGroup>
              </ResizablePanel>
            </ResizablePanelGroup>
          </MatrixPanel>
          <MatrixPanel title="With handle" note="Matrix dot grip / hover accent">
            <ResizablePanelGroup
              orientation="horizontal"
              withHandle
              handleAccessibilityLabel="Resize workspace"
              class="h-[220px] w-full max-w-[560px]"
            >
              <ResizablePanel size={180} minSize={120}>
                <View class="h-full items-start justify-start gap-2 bg-background p-4">
                  <Eyebrow>SIDEBAR</Eyebrow>
                  <Mono>{"> navigation"}</Mono>
                </View>
              </ResizablePanel>
              <ResizablePanel size={320} minSize={160}>
                <View class="h-full items-start justify-start gap-2 bg-card p-4">
                  <Eyebrow>CONTENT</Eyebrow>
                  <Mono>{"> workspace"}</Mono>
                </View>
              </ResizablePanel>
            </ResizablePanelGroup>
          </MatrixPanel>
          <MatrixPanel
            title="Live handle readout"
            note="Default readout and renderHandle receive live sizes while dragging"
          >
            <View class="w-full flex-col gap-4">
              <View class="w-[501px]">
                <ResizablePanelGroup
                  orientation="horizontal"
                  withHandle
                  handleAccessibilityLabel="Resize live panels"
                  class="h-[140px] w-full"
                >
                  <ResizablePanel size={200} minSize={100}>
                    <View class="h-full items-start justify-start bg-background p-4">
                      <Mono>{"> left / 200"}</Mono>
                    </View>
                  </ResizablePanel>
                  <ResizablePanel size={300} minSize={100}>
                    <View class="h-full items-start justify-start bg-card p-4">
                      <Mono>{"> right / 300"}</Mono>
                    </View>
                  </ResizablePanel>
                </ResizablePanelGroup>
              </View>
              <View class="w-[501px]">
                <ResizablePanelGroup
                  orientation="horizontal"
                  handleAccessibilityLabel="Resize custom handle"
                  renderHandle={(context) => (
                    <Text class="whitespace-nowrap border border-primary bg-background px-1 font-mono text-[11px] font-bold tabular-nums text-accent-foreground">
                      {context.dragging
                        ? `⟨ ${Math.round(context.sizes[context.index + 1] ?? 0)}px ⟩`
                        : "···"}
                    </Text>
                  )}
                  class="h-[140px] w-full"
                >
                  <ResizablePanel size={220} minSize={100}>
                    <View class="h-full items-start justify-start bg-background p-4">
                      <Mono>{"> left / 220"}</Mono>
                    </View>
                  </ResizablePanel>
                  <ResizablePanel size={280} minSize={100}>
                    <View class="h-full items-start justify-start bg-card p-4">
                      <Mono>{"> right / 280"}</Mono>
                    </View>
                  </ResizablePanel>
                </ResizablePanelGroup>
              </View>
            </View>
          </MatrixPanel>
          <MatrixPanel
            title="Step / reset / collapse"
            note="step 20 / double-click reset / collapsible rail / remember key"
          >
            <ResizablePanelGroup
              orientation="horizontal"
              withHandle
              step={20}
              resetOnDoubleClick
              rememberKey="gallery-resizable-step"
              handleAccessibilityLabel="Resize stepped panels"
              class="h-[220px] w-full max-w-[560px]"
            >
              <ResizablePanel
                size={180}
                minSize={120}
                collapsible
                title="Files"
                rememberKey="gallery-resizable-step-files"
              >
                <View class="h-full items-start justify-start gap-2 bg-background p-4">
                  <Eyebrow>FILES</Eyebrow>
                  <Mono>{"> collapse rail / drag / keyboard"}</Mono>
                </View>
              </ResizablePanel>
              <ResizablePanel size={320} minSize={160}>
                <View class="h-full items-start justify-start gap-2 bg-card p-4">
                  <Eyebrow>DETAIL</Eyebrow>
                  <Mono>{"> Arrow steps 20px / Home/End limits"}</Mono>
                </View>
              </ResizablePanel>
            </ResizablePanelGroup>
          </MatrixPanel>
        </View>
      );
    case "ScrollArea":
      return (
        <View class="w-full flex-col gap-4 lg:flex-row lg:items-start">
          <View class="min-w-0 flex-1">
            <MatrixPanel title="Vertical" note="Tags / 50 rows">
              <ScrollArea class="h-[280px] w-full max-w-[240px]">
                <View class="gap-2 p-4">
                  <Text class="text-sm font-bold">Tags</Text>
                  {Array.from({ length: 50 }, (_, index) => (
                    <View class="gap-1">
                      <Mono>{`v1.2.0-beta.${50 - index}`}</Mono>
                      <View class="h-px w-full bg-border" />
                    </View>
                  ))}
                </View>
              </ScrollArea>
            </MatrixPanel>
          </View>
          <View class="min-w-0 flex-1">
            <MatrixPanel title="Horizontal" note="Artwork strip">
              <ScrollArea orientation="horizontal" class="w-full max-w-[520px]">
                <View class="flex w-max flex-row gap-3 p-4">
                  {["Ornella binni", "Tom byrom", "Vladimir malyavko"].map((artist, index) => (
                    <View class="w-[220px] shrink-0 gap-2">
                      <View class="h-[180px] items-center justify-center border border-border bg-muted">
                        <Text class="font-mono text-3xl font-bold tracking-widest text-accent-foreground">
                          {`0${index + 1}`}
                        </Text>
                      </View>
                      <Mono>{`PHOTO BY ${artist}`}</Mono>
                    </View>
                  ))}
                </View>
              </ScrollArea>
            </MatrixPanel>
          </View>
        </View>
      );
    case "Sidebar":
      return (
        <View class="h-[520px] w-full border border-border">
          <Sidebar class="h-[520px] max-w-[260px]">
            <SidebarHeader>
              <Text class="font-mono text-sm font-bold tracking-widest">NSH://</Text>
            </SidebarHeader>
            <SidebarContent>
              <SidebarGroup>
                <SidebarGroupLabel label="Workspace" />
                <SidebarMenu>
                  <SidebarMenuItem>
                    <SidebarMenuButton label="Overview" selected />
                  </SidebarMenuItem>
                  <SidebarMenuItem>
                    <SidebarMenuButton label="Components" />
                  </SidebarMenuItem>
                  <SidebarMenuItem>
                    <SidebarMenuButton label="Settings" />
                  </SidebarMenuItem>
                </SidebarMenu>
              </SidebarGroup>
              <SidebarSeparator />
              <SidebarGroup>
                <SidebarGroupLabel label="Library" />
                <SidebarMenu>
                  <SidebarMenuItem>
                    <SidebarMenuButton label="Buttons" />
                  </SidebarMenuItem>
                  <SidebarMenuItem>
                    <SidebarMenuButton label="Forms" />
                  </SidebarMenuItem>
                  <SidebarMenuItem>
                    <SidebarMenuButton label="Charts" />
                  </SidebarMenuItem>
                </SidebarMenu>
              </SidebarGroup>
            </SidebarContent>
            <SidebarFooter>
              <Text class="font-mono text-[11px] text-muted-foreground">BUILD 0001</Text>
            </SidebarFooter>
          </Sidebar>
          <View class="min-w-0 flex-1 gap-4 p-5">
            <View class="flex-row items-center gap-2">
              <SidebarTrigger />
              <Text class="text-sm text-muted-foreground">Dashboard</Text>
            </View>
            <View class="flex-row gap-3">
              <View class="h-24 flex-1 border border-border bg-muted" />
              <View class="h-24 flex-1 border border-border bg-muted" />
              <View class="h-24 flex-1 border border-border bg-muted" />
            </View>
            <View class="min-h-[220px] flex-1 border border-border bg-card p-4">
              <Eyebrow>INSET</Eyebrow>
              <Muted>The sidebar inset holds the routed workspace content.</Muted>
            </View>
          </View>
        </View>
      );
    default:
      return null;
  }
}

function EmojiPickerDemo() {
  return (
    <View class="w-full max-w-[560px] gap-3">
      <View class="flex-row items-center justify-between gap-3">
        <Eyebrow>PICKER / GROUPS + RECENTS</Eyebrow>
        <Text class="font-mono text-xs font-bold">{`PICKED / ${pickedEmoji()}`}</Text>
      </View>
      <EmojiPicker
        accessibilityLabel="Choose an emoji"
        placeholder="Search emoji"
        recent={["🎉", "🚀", "👀", "👍"]}
        class="flex h-[360px] w-full flex-col border border-border bg-card"
        listClass="h-[260px]"
        itemClass="size-9 items-center justify-center border border-border hover:bg-secondary focus:bg-secondary"
        onSelect={(event) => pickedEmoji.set(event.emoji)}
      />
    </View>
  );
}

function DataDemo(props: { kind: string }) {
  const chartConfig = [
    { key: "builds", label: "Builds", color: "chart-2", tone: "accent" as const },
    { key: "errors", label: "Errors", color: "destructive", tone: "danger" as const },
  ];
  const chartRows = [
    { builds: 3, errors: 0 },
    { builds: 5, errors: 1 },
    { builds: 4, errors: 0 },
    { builds: 8, errors: 2 },
    { builds: 6, errors: 0 },
    { builds: 10, errors: 1 },
    { builds: 9, errors: 0 },
    { builds: 12, errors: 0 },
  ];
  const sparklineSeries = [
    { label: "builds", values: [3, 5, 4, 8, 6, 10, 9, 12], tone: "accent" as const },
    { label: "errors", values: [0, 1, 0, 2, 0, 1, 0, 0], tone: "danger" as const },
  ];
  switch (props.kind) {
    case "Chart":
      return (
        <View class="w-full flex-col gap-3">
          <Chart
            config={chartConfig}
            data={chartRows}
            labels={["12:01", "12:02", "12:03", "12:04", "12:05", "12:06", "12:07", "12:08"]}
            xAxisLabels={["01", "02", "03", "04", "05", "06", "07", "08"]}
            xScale={{ type: "band", paddingInner: 0.1, paddingOuter: 0.05, groupPadding: 0.04 }}
            yScale={{ type: "linear", domain: [0, 12] }}
            grid={[0, 4, 8, 12]}
            legend
            accessibilityLabel="Build throughput and errors"
          >
            <ChartArea dataKey="builds" />
            <ChartLine dataKey="builds" dot />
            <ChartBar dataKey="errors" />
          </Chart>
          <View class="border border-border bg-card p-3">
            <Text class="mb-2 font-mono text-[11px] font-bold text-muted-foreground">
              NATIVE MINI CHART / PLOT
            </Text>
            <Sparkline accessibilityLabel="Build throughput mini chart" series={sparklineSeries} />
          </View>
        </View>
      );
    case "Plot":
      return <PlotDemo />;
    case "ChartLegend":
      return <ChartLegend config={chartConfig} align="bottom" accessibilityLabel="Build series" />;
    case "ChartTooltip":
      return (
        <View class="max-w-[360px]">
          <ChartTooltip
            label="12:04"
            items={[
              { name: "Builds", value: 12, color: "chart-2", tone: "accent" },
              { name: "Errors", value: 0, color: "destructive", tone: "danger" },
            ]}
            indicator="dashed"
          />
        </View>
      );
    case "DataTable":
      return (
        <View class="w-full flex-col gap-3">
          <DataTable
            ref={(node) => {
              dataTableRef = node as unknown as typeof dataTableRef;
            }}
            accessibilityLabel="Component inventory"
            rowSelectable
            columnSelectable
            cellSelectable
            cellRangeSelectable
            resizableColumns
            movableColumns
            stripe
            selection={dataTableSelection()}
            sort={dataTableSort()}
            onSelectionChange={(event) => {
              dataTableSelection.set(event.selection);
              dataTableStatus.set(
                event.selection
                  ? `SELECT / row ${event.selection.row ?? "-"} / col ${event.selection.column ?? "-"}`
                  : "SELECT / none",
              );
            }}
            onSortChange={(event) => {
              dataTableSort.set(event.sort);
              dataTableStatus.set(
                event.sort ? `SORT / ${event.sort.key} ${event.sort.direction}` : "SORT / none",
              );
            }}
            onRowActivate={(event) => dataTableStatus.set(`ACTIVATE / row ${event.row}`)}
            groups={[
              [
                { label: "Package", span: 2 },
                { label: "Verification", span: 2 },
              ],
            ]}
            columns={[
              {
                key: "component",
                title: "Component",
                width: 180,
                minWidth: 120,
                fixed: "left",
                sortable: true,
              },
              { key: "family", title: "Family", width: 130, sortable: true },
              { key: "state", title: "State", width: 120, selectable: false },
              { key: "coverage", title: "Coverage", width: 100, align: "end", grow: 1 },
            ]}
            data={[
              { component: "Button", family: "actions", state: "ready", coverage: "100%" },
              { component: "Dialog", family: "overlays", state: "ready", coverage: "100%" },
              { component: "DataTable", family: "data", state: "ready", coverage: "100%" },
              { component: "Sidebar", family: "layout", state: "ready", coverage: "100%" },
              { component: "Terminal", family: "workspace", state: "ready", coverage: "100%" },
              { component: "Chart", family: "data", state: "ready", coverage: "100%" },
            ]}
          />
          <View class="flex-row flex-wrap items-center gap-2 border-t border-border pt-3">
            <Button
              label="Fit coverage"
              size="sm"
              variant="outline"
              onPress={() => {
                void dataTableRef?.fitColumn("coverage").then((width) => {
                  dataTableStatus.set(`FIT / coverage ${width}pt`);
                });
              }}
            />
            <Button
              label="Dump rows"
              size="sm"
              variant="outline"
              onPress={() => {
                void dataTableRef?.dump().then((dump) => {
                  dataTableStatus.set(
                    dump ? `DUMP / ${dump.headers.length} cols / ${dump.rows.length} rows` : "DUMP / none",
                  );
                });
              }}
            />
            <Button
              label="Scroll row 6"
              size="sm"
              variant="outline"
              onPress={() => dataTableRef?.scrollToRow(5, true)}
            />
            <Button
              label="Clear selection"
              size="sm"
              variant="ghost"
              onPress={() => dataTableSelection.set(null)}
            />
            <Text class="font-mono text-[11px] font-bold text-muted-foreground">
              {dataTableStatus()}
            </Text>
          </View>
        </View>
      );
    case "Tree":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Project files" note="Expand / collapse / select">
            <View class="w-full max-w-[420px]">
              <Tree
                accessibilityLabel="Project source tree"
                defaultExpanded={["src", "ui", "data"]}
                defaultSelected="tree"
                items={[
                  {
                    id: "src",
                    label: "src",
                    children: [
                      {
                        id: "ui",
                        label: "ui",
                        children: [
                          {
                            id: "data",
                            label: "data",
                            children: [
                              { id: "tree", label: "tree.rs" },
                              { id: "data-table", label: "data_table.rs" },
                            ],
                          },
                          { id: "display", label: "display" },
                        ],
                      },
                      { id: "lib", label: "lib.rs" },
                    ],
                  },
                  {
                    id: "docs",
                    label: "docs",
                    children: [
                      { id: "readme", label: "README.md" },
                      { id: "design", label: "DESIGN.md" },
                    ],
                  },
                  { id: "tests", label: "tests" },
                ]}
              />
            </View>
          </MatrixPanel>
          <MatrixPanel
            title="File review mode"
            note="M/A/D + counts / reviewed marks / filter / search / lazy folder"
          >
            <View class="w-full flex-col gap-4 lg:flex-row lg:items-start">
              <View class="w-full max-w-[460px] gap-2">
                <Tree
                  accessibilityLabel="Changed files tree"
                  fileMode
                  showReviewed
                  defaultExpanded={["src", "src/ui"]}
                  defaultSelected="src/ui/composer.rs"
                  items={treeFileItems}
                  fileMeta={treeFileMeta}
                  onLoadChildren={(event) => treeLog.set(`LOAD CHILDREN / ${event.id}`)}
                  onContextMenu={(event) => treeLog.set(`CONTEXT MENU / ${event.id}`)}
                  onAction={(event) => treeLog.set(`OPEN / ${event.id}`)}
                />
                <Mono>{treeLog()}</Mono>
              </View>
              <View class="w-full max-w-[360px] gap-4">
                <View class="w-full gap-2">
                  <Mono>{"FILTER / modified only"}</Mono>
                  <Tree
                    accessibilityLabel="Modified files only"
                    fileMode
                    fileFilter="modified"
                    showReviewed
                    defaultExpanded={["src", "src/ui"]}
                    items={treeFileItems}
                    fileMeta={treeFileMeta}
                  />
                </View>
                <View class="w-full gap-2">
                  <Mono>{"SEARCH / composer"}</Mono>
                  <Tree
                    accessibilityLabel="Files matching composer"
                    fileMode
                    fileQuery="composer"
                    showReviewed
                    defaultExpanded={["src", "src/ui"]}
                    items={treeFileItems}
                    fileMeta={treeFileMeta}
                  />
                </View>
              </View>
            </View>
          </MatrixPanel>
        </View>
      );
    default:
      return null;
  }
}

function ChatDemo(props: { kind: string }) {
  switch (props.kind) {
    case "Attachment":
      return (
        <View class="w-full gap-4">
          <View class="w-full flex-col gap-4 lg:flex-row lg:items-start">
            <View class="min-w-0 flex-1">
            <MatrixPanel title="File states" note="Ready / uploading / error">
              <View class="w-full max-w-[420px] gap-2">
                <Attachment name="selected-file.pdf" meta="PDF / 2.4 MB" glyph="PDF" status="ready" />
                <Attachment name="design-system.zip" meta="Uploading / 64%" glyph="Zip" status="uploading" />
                <Attachment name="financial-model.xlsx" meta="Upload failed / retry" glyph="Xls" status="error">
                  <Button
                    label="Retry"
                    size="sm"
                    variant="outline"
                    onPress={() => showToast("Retry queued", "Re-uploading financial-model.xlsx.", "info")}
                  />
                </Attachment>
              </View>
            </MatrixPanel>
            </View>
            <View class="min-w-0 flex-1">
            <MatrixPanel title="Structured file" note="Media / content / action">
              <View class="w-full max-w-[420px] gap-2">
                <Attachment
                  accessibilityLabel="sales-dashboard.pdf"
                  body={
                    <View class="w-full flex-row items-center gap-3">
                      <AttachmentMedia glyph="Txt" />
                      <AttachmentContent>
                        <AttachmentTitle text="sales-dashboard.pdf" />
                        <AttachmentDescription text="PDF / 2.4 MB" />
                      </AttachmentContent>
                      <AttachmentActions>
                        <Button
                          label="Get"
                          size="sm"
                          variant="secondary"
                          onPress={() => showToast("Download", "Fetching sales-dashboard.pdf (2.4 MB).", "info")}
                        />
                      </AttachmentActions>
                    </View>
                  }
                />
                <Attachment
                  size="sm"
                  accessibilityLabel="message-renderer.tsx"
                  body={
                    <View class="w-full flex-row items-center gap-2">
                      <AttachmentMedia glyph="TSX" />
                      <AttachmentContent>
                        <AttachmentTitle text="message-renderer.tsx" />
                        <AttachmentDescription text="TypeScript / 12 KB" />
                      </AttachmentContent>
                    </View>
                  }
                />
              </View>
            </MatrixPanel>
            </View>
          </View>
          <MatrixPanel title="Media group" note="Vertical tiles / horizontal scroll">
            <AttachmentGroup>
              <Attachment
                orientation="vertical"
                accessibilityLabel="workspace.png"
                body={
                  <View class="w-full gap-1">
                    <AttachmentMedia glyph="Img" />
                    <AttachmentContent>
                      <AttachmentTitle text="workspace.png" />
                      <AttachmentDescription text="PNG / 820 KB" />
                    </AttachmentContent>
                  </View>
                }
              />
              <Attachment
                orientation="vertical"
                accessibilityLabel="desk-reference.jpg"
                body={
                  <View class="w-full gap-1">
                    <AttachmentMedia glyph="JPG" />
                    <AttachmentContent>
                      <AttachmentTitle text="desk-reference.jpg" />
                      <AttachmentDescription text="JPG / 1.1 MB" />
                    </AttachmentContent>
                  </View>
                }
              />
              <Attachment
                orientation="vertical"
                accessibilityLabel="office-reference.jpg"
                body={
                  <View class="w-full gap-1">
                    <AttachmentMedia glyph="JPG" />
                    <AttachmentContent>
                      <AttachmentTitle text="office-reference.jpg" />
                      <AttachmentDescription text="JPG / 940 KB" />
                    </AttachmentContent>
                  </View>
                }
              />
            </AttachmentGroup>
          </MatrixPanel>
        </View>
      );
    case "Bubble":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Conversation" note="Grouped / reactions / delivery">
            <View class="w-full max-w-[560px] gap-3">
              <Bubble align="end">
                <BubbleContent>
                  <Text class="text-sm">Hey there. What is up?</Text>
                </BubbleContent>
              </Bubble>
              <BubbleGroup>
                <Bubble variant="muted">
                  <BubbleContent>
                    <Text class="text-sm">Want to see chat bubbles?</Text>
                  </BubbleContent>
                </Bubble>
                <Bubble variant="muted">
                  <BubbleContent>
                    <Text class="text-sm">I can group messages, switch sides, and keep the thread easy to scan. A longer reply should continue onto as many rows as it needs while the bubble itself stays aligned with the conversation column.</Text>
                  </BubbleContent>
                  <BubbleReactions>
                    <Text class="text-xs">[+1]</Text>
                  </BubbleReactions>
                </Bubble>
              </BubbleGroup>
              <Bubble align="end">
                <BubbleContent>
                  <Text class="text-sm">Sure. Hit me with the best demo.</Text>
                </BubbleContent>
              </Bubble>
            </View>
          </MatrixPanel>
          <MatrixPanel title="Variants" note="Default / secondary / muted / tinted / outline / ghost / danger">
            <View class="w-full flex-col gap-2">
              <Bubble>
                <BubbleContent>
                  <Text class="text-sm">Default bubble</Text>
                </BubbleContent>
              </Bubble>
              <Bubble variant="secondary" align="end">
                <BubbleContent>
                  <Text class="text-sm">Secondary bubble</Text>
                </BubbleContent>
              </Bubble>
              <Bubble variant="muted">
                <BubbleContent>
                  <Text class="text-sm">Muted bubble</Text>
                </BubbleContent>
              </Bubble>
              <Bubble variant="tinted" align="end">
                <BubbleContent>
                  <Text class="text-sm">Tinted bubble</Text>
                </BubbleContent>
              </Bubble>
              <Bubble variant="outline">
                <BubbleContent>
                  <Text class="text-sm">Outline bubble</Text>
                </BubbleContent>
              </Bubble>
              <Bubble variant="ghost">
                <BubbleContent>
                  <Text class="text-sm">Ghost bubble for assistant text without a frame.</Text>
                </BubbleContent>
              </Bubble>
              <Bubble variant="destructive" align="end">
                <BubbleContent>
                  <Text class="text-sm">Destructive bubble</Text>
                </BubbleContent>
                <BubbleReactions>
                  <Text class="text-xs">[!]</Text>
                </BubbleReactions>
              </Bubble>
            </View>
          </MatrixPanel>
        </View>
      );
    case "Marker":
      return (
        <View class="w-full gap-4">
          <View class="w-full flex-col gap-4 lg:flex-row lg:items-start">
            <View class="min-w-0 flex-1">
              <MatrixPanel title="Default" note="Icon / status / separator">
                <View class="w-full max-w-[560px] gap-4">
                  <Marker>
                    <MarkerIcon icon="git-branch" />
                    <MarkerContent text="Switched to a new branch" />
                  </Marker>
                  <Marker>
                    <MarkerIcon icon="loader" />
                    <MarkerContent text="Thinking..." />
                  </Marker>
                  <Marker variant="separator">
                    <MarkerContent text="Conversation compacted" />
                  </Marker>
                  <Marker>
                    <MarkerIcon icon="search" />
                    <MarkerContent text="Explored 4 files" />
                  </Marker>
                  <Marker>
                    <MarkerContent text="A default marker for inline notes." />
                  </Marker>
                  <Marker variant="border">
                    <MarkerContent text="A border marker for row boundaries." />
                  </Marker>
                </View>
              </MatrixPanel>
            </View>
            <View class="min-w-0 flex-1">
              <MatrixPanel title="States" note="Border / link / pressable">
                <View class="w-full max-w-[560px] gap-3">
                  <Marker variant="border">
                    <MarkerIcon icon="git-branch" />
                    <MarkerContent text="Switched to release-candidate" />
                  </Marker>
                  <Marker variant="border">
                    <MarkerIcon icon="search" />
                    <MarkerContent text="Reviewed 8 related files" />
                  </Marker>
                  <Marker variant="border">
                    <MarkerIcon icon="file-text" />
                    <MarkerContent text="Opened implementation notes" />
                  </Marker>
                  <Marker link onPress={() => lastCommand.set("Marker / link")}>
                    <MarkerIcon icon="git-branch" />
                    <MarkerContent text="View the pull request" />
                  </Marker>
                  <Marker pressable onPress={() => lastCommand.set("Marker / revert")}>
                    <MarkerIcon icon="undo" />
                    <MarkerContent text="Revert this change" />
                  </Marker>
                  <Marker variant="separator">
                    <MarkerContent text="Today" />
                  </Marker>
                </View>
              </MatrixPanel>
            </View>
          </View>
        </View>
      );
    case "Message":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Full conversation" note="Avatar / bubble / footer">
            <View class="w-full gap-4">
              <Message align="end">
                <MessageAvatar><Avatar fallback="ME" alt="Me" /></MessageAvatar>
                <MessageContent><Bubble align="end">
                      <BubbleContent>
                        <Text class="text-sm">Deploying to production now.</Text>
                      </BubbleContent>
                    </Bubble></MessageContent>
              </Message>
              <Message align="start">
                <MessageAvatar><Avatar fallback="R" alt="R" /></MessageAvatar>
                <MessageContent><Bubble variant="muted">
                      <BubbleContent>
                        <Text class="text-sm">It is 4:55 PM. On a Friday.</Text>
                      </BubbleContent>
                    </Bubble></MessageContent>
              </Message>
              <Message align="end">
                <MessageAvatar><Avatar fallback="ME" alt="Me" /></MessageAvatar>
                <MessageContent><Bubble align="end">
                      <BubbleContent>
                        <Text class="text-sm">It is a one-line change.</Text>
                      </BubbleContent>
                    </Bubble>
                  <MessageFooter text="delivered" />
                </MessageContent>
              </Message>
              <Message align="start">
                <MessageAvatar><Avatar fallback="R" alt="R" /></MessageAvatar>
                <MessageContent><BubbleGroup>
                      <Bubble variant="muted">
                        <BubbleContent>
                          <Text class="text-sm">It is always a one-line change.</Text>
                        </BubbleContent>
                      </Bubble>
                      <Bubble variant="muted">
                        <BubbleContent>
                          <Text class="text-sm">Alright, let me take a look.</Text>
                        </BubbleContent>
                        <BubbleReactions>
                          <Text class="text-xs">[+1]</Text>
                        </BubbleReactions>
                      </Bubble>
                    </BubbleGroup></MessageContent>
              </Message>
            </View>
          </MatrixPanel>
          <MatrixPanel title="With attachment" note="Media + file + delivery">
            <View class="w-full gap-4">
              <Message align="end">
                <MessageAvatar><Avatar fallback="ME" alt="Me" /></MessageAvatar>
                <MessageContent><Bubble align="end">
                      <BubbleContent>
                        <Text class="text-sm">Here is the image. Add it to the PDF cover.</Text>
                      </BubbleContent>
                    </Bubble></MessageContent>
              </Message>
              <Message align="start">
                <MessageAvatar><Avatar fallback="R" alt="R" /></MessageAvatar>
                <MessageContent><Bubble variant="muted">
                      <BubbleContent>
                        <Text class="text-sm">Done. Here is the PDF with the image added.</Text>
                      </BubbleContent>
                    </Bubble>
                  <Attachment
                    accessibilityLabel="sales-dashboard.pdf"
                    body={
                      <View class="w-full flex-row items-center gap-3">
                        <AttachmentMedia glyph="PDF" />
                        <AttachmentContent>
                          <AttachmentTitle text="sales-dashboard.pdf" />
                          <AttachmentDescription text="PDF / 2.4 MB" />
                        </AttachmentContent>
                        <AttachmentActions>
                          <Button label="Get" size="sm" variant="secondary" />
                        </AttachmentActions>
                      </View>
                    }
                  />
                </MessageContent>
              </Message>
            </View>
          </MatrixPanel>
        </View>
      );
    case "MessageScroller":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Custom parts" note="Off-bottom jump control · new count · highlight latest">
            <MessageScrollerProvider
              follow={transcriptFollow()}
              highlightLatest
              onFollowChange={(event) => transcriptFollow.set(event.follow)}
              ref={(node) => {
                transcriptRef = node;
              }}
            >
              <View class="h-[340px] w-full flex-col overflow-hidden border border-border bg-card">
            <View class="flex-row items-start gap-3 border-b border-border px-4 py-3">
              <View class="flex-1 gap-1">
                <Text class="font-mono text-sm font-bold">New chat</Text>
                <Text class="text-xs text-muted-foreground">How can I help you today?</Text>
              </View>
              <Badge label="7 turns" variant="outline" />
            </View>
            <MessageScrollerViewport accessibilityLabel="Build chat" class="flex-1">
              <MessageScrollerContent>
              <View class="w-full gap-4">
                <Direction direction="system">
                  <Marker variant="separator"><MarkerContent text="Today" /></Marker>
                </Direction>
                <MessageScrollerItem>
                  <Message align="end">
                    <MessageAvatar><Avatar fallback="ME" alt="Me" /></MessageAvatar>
                    <MessageContent><Bubble align="end">
                          <BubbleContent>
                            <Text class="text-sm">
                              Every time a reply streams, the whole thread jumps around.
                            </Text>
                          </BubbleContent>
                        </Bubble></MessageContent>
                  </Message>
                </MessageScrollerItem>
                <MessageScrollerItem>
                  <Message align="start">
                    <MessageAvatar><Avatar fallback="AI" alt="AI" /></MessageAvatar>
                    <MessageContent><BubbleGroup>
                          <Bubble variant="muted">
                            <BubbleContent>
                              <Text class="text-sm">
                                That is the classic streaming scroll problem. Pin the viewport to the bottom.
                              </Text>
                            </BubbleContent>
                          </Bubble>
                          <Bubble variant="muted">
                            <BubbleContent>
                              <Text class="text-sm">
                                Auto-scroll only runs while you are already at the end, so scrolling up is a deliberate opt-out.
                              </Text>
                            </BubbleContent>
                          </Bubble>
                        </BubbleGroup>
                      <MessageFooter text="streaming" />
                    </MessageContent>
                  </Message>
                </MessageScrollerItem>
                <MessageScrollerItem>
                  <Message align="end">
                    <MessageAvatar><Avatar fallback="ME" alt="Me" /></MessageAvatar>
                    <MessageContent><Bubble align="end">
                          <BubbleContent>
                            <Text class="text-sm">And assistive tech?</Text>
                          </BubbleContent>
                        </Bubble></MessageContent>
                  </Message>
                </MessageScrollerItem>
                <MessageScrollerItem>
                  <Message align="start">
                    <MessageAvatar><Avatar fallback="AI" alt="AI" /></MessageAvatar>
                    <MessageContent><Bubble variant="muted">
                          <BubbleContent>
                            <Text class="text-sm">
                              The content is a live region, and the jump button is a real button, disabled at the end.
                            </Text>
                          </BubbleContent>
                        </Bubble>
                      <MessageFooter text="delivered" />
                    </MessageContent>
                  </Message>
                </MessageScrollerItem>
                <MessageScrollerItem>
                  <Message align="end">
                    <MessageAvatar><Avatar fallback="ME" alt="Me" /></MessageAvatar>
                    <MessageContent><Bubble align="end">
                          <BubbleContent>
                            <Text class="text-sm">Does the button show a new-message count?</Text>
                          </BubbleContent>
                        </Bubble></MessageContent>
                  </Message>
                </MessageScrollerItem>
                <MessageScrollerItem>
                  <Message align="start">
                    <MessageAvatar><Avatar fallback="AI" alt="AI" /></MessageAvatar>
                    <MessageContent><Bubble variant="muted">
                          <BubbleContent>
                            <Text class="text-sm">
                              Only while you are off the bottom. Jumping back highlights the latest edge briefly.
                            </Text>
                          </BubbleContent>
                        </Bubble>
                      <MessageFooter text="delivered" />
                    </MessageContent>
                  </Message>
                </MessageScrollerItem>
                <MessageScrollerItem>
                  <Message align="end">
                    <MessageAvatar><Avatar fallback="ME" alt="Me" /></MessageAvatar>
                    <MessageContent><Bubble align="end">
                          <BubbleContent>
                            <Text class="text-sm">And End jumps back too?</Text>
                          </BubbleContent>
                        </Bubble></MessageContent>
                  </Message>
                </MessageScrollerItem>
              </View>
              </MessageScrollerContent>
            </MessageScrollerViewport>
            <View class="flex-row items-center gap-2 border-t border-border px-4 py-3">
              <Text class="flex-1 font-mono text-[11px] text-muted-foreground">
                {`FOLLOW / ${transcriptFollow() ? "ON" : "PAUSED"}`}
              </Text>
              <Text class="font-mono text-[11px] text-muted-foreground">
                {`UNREAD ${transcriptUnread()}`}
              </Text>
              <Button
                label="Jump via ref"
                size="xs"
                variant="ghost"
                onPress={() => transcriptRef?.scrollToEnd(false)}
              />
              <Button
                label="3 new"
                size="xs"
                variant="outline"
                onPress={() => transcriptUnread.set(3)}
              />
              <Button
                label="Clear new"
                size="xs"
                variant="ghost"
                onPress={() => transcriptUnread.set(0)}
              />
              {transcriptFollow() ? null : (
                <MessageScrollerButton
                  scrollToBottomLabel="Return to latest"
                  newMessageCount={transcriptUnread()}
                >
                  <Text class="font-mono text-[11px] font-bold">[ RETURN TO LATEST ]</Text>
                </MessageScrollerButton>
              )}
            </View>
              </View>
            </MessageScrollerProvider>
          </MatrixPanel>
          <MatrixPanel
            title="Built-in jump control"
            note="Starts off the bottom with 3 new · click or press End to jump · highlight fades"
          >
            <View class="h-[240px] w-full max-w-[620px] overflow-hidden border border-border bg-card">
              <MessageScroller
                accessibilityLabel="Compact transcript"
                initialScrollAtEnd={false}
                newMessageCount={3}
                highlightLatest
                scrollToBottomLabel="Return to latest"
              >
                <MessageScrollerContent>
                  <View class="w-full gap-3">
                    {[
                      "Pinned transcript items stay mounted.",
                      "Off-bottom shows the jump control.",
                      "The count is displayed beside the label.",
                      "Jumping back flashes the latest edge.",
                      "End returns to the bottom.",
                      "The control hides immediately at the end.",
                    ].map((line, index) => (
                      <MessageScrollerItem>
                        <View class="w-full border-l-2 border-l-border bg-secondary px-3 py-2">
                          <Text class="font-mono text-xs text-foreground">{`${index + 1}. ${line}`}</Text>
                        </View>
                      </MessageScrollerItem>
                    ))}
                  </View>
                </MessageScrollerContent>
              </MessageScroller>
            </View>
          </MatrixPanel>
        </View>
      );
    case "Direction":
      return (
        <View class="w-full gap-4">
          <View class="w-full flex-col gap-4 xl:flex-row">
            <MatrixPanel title="LTR" note="Default exchange">
              <DirectionProvider direction="ltr">
                <View class="w-full max-w-[420px] gap-4">
                  <Message align="end">
                    <MessageAvatar><Avatar fallback="ME" alt="Me" /></MessageAvatar>
                    <MessageContent><Bubble align="end">
                          <BubbleContent>
                            <Text class="text-sm">Can you summarize the release notes?</Text>
                          </BubbleContent>
                        </Bubble></MessageContent>
                  </Message>
                  <Message align="start">
                    <MessageAvatar><Avatar fallback="AI" alt="AI" /></MessageAvatar>
                    <MessageContent><Bubble variant="muted">
                          <BubbleContent>
                            <Text class="text-sm">Sure. Three fixes and one new feature.</Text>
                          </BubbleContent>
                        </Bubble>
                      <MessageFooter text="12:04" />
                    </MessageContent>
                  </Message>
                  <Marker><MarkerIcon icon="git-branch" /><MarkerContent text="Switched to a new branch" /></Marker>
                </View>
              </DirectionProvider>
            </MatrixPanel>
            <MatrixPanel title="RTL" note="Mirrored exchange">
              <DirectionProvider direction="rtl">
                <View class="w-full max-w-[420px] gap-4">
                  <Message align="end">
                    <MessageAvatar><Avatar fallback="ME" alt="Me" /></MessageAvatar>
                    <MessageContent><Bubble align="end">
                          <BubbleContent>
                            <Text class="text-sm">هل يمكنك تلخيص ملاحظات الإصدار؟</Text>
                          </BubbleContent>
                        </Bubble></MessageContent>
                  </Message>
                  <Message align="start">
                    <MessageAvatar><Avatar fallback="AI" alt="AI" /></MessageAvatar>
                    <MessageContent><Bubble variant="muted">
                          <BubbleContent>
                            <Text class="text-sm">بالتأكيد. ثلاثة إصلاحات وميزة جديدة.</Text>
                          </BubbleContent>
                        </Bubble>
                      <MessageFooter text="12:04" />
                    </MessageContent>
                  </Message>
                  <Marker><MarkerContent text="تم التبديل إلى فرع جديد" /></Marker>
                </View>
              </DirectionProvider>
            </MatrixPanel>
          </View>
          <MatrixPanel title="Inline direction" note="Message alignment">
            <View class="w-full max-w-[560px] gap-3">
              <Direction direction="incoming">
                <Mono>{"> incoming message"}</Mono>
              </Direction>
              <Direction direction="outgoing">
                <Mono>{"> outgoing message"}</Mono>
              </Direction>
              <Direction direction="system">
                <Mono>[ SYSTEM / TRANSCRIPT OPENED ]</Mono>
              </Direction>
            </View>
          </MatrixPanel>
        </View>
      );
    default:
      return null;
  }
}

function SortableListDemo() {
  const reorder = (event: { order: string[]; from: number; to: number }) => {
    const current = sortableRack();
    const next = event.order
      .map((id) => current.find((item) => item.id === id))
      .filter((item) => item !== undefined);
    sortableRack.set(next);
    sortableRackLog.set(
      `Moved ${String(event.from + 1).padStart(2, "0")} -> ${String(event.to + 1).padStart(2, "0")} / ${event.order.join(" ")}`,
    );
  };
  return (
    <View class="w-full gap-4" testID="sortable-list-demo">
      <MatrixPanel title="Rack modules" note="Drag a row / or use the move buttons">
        <View class="w-full flex-col gap-5 md:flex-row">
          <View class="min-w-0 flex-1 gap-3">
            <SortableList
              items={sortableRack()}
              accessibilityLabel="Rack modules"
              onReorder={reorder}
            />
            <Text class="font-mono text-[11px] text-muted-foreground">{`> ${sortableRackLog()}`}</Text>
          </View>
          <View class="w-full gap-3 md:w-60">
            <StateCell label="Order" note="01 Based">
              {sortableRack().map((item, index) => (
                <View class="flex-row items-baseline gap-2">
                  <Text class="w-5 font-mono text-[11px] font-bold text-muted-foreground">
                    {String(index + 1).padStart(2, "0")}
                  </Text>
                  <Text class="font-mono text-xs text-foreground">{item.label}</Text>
                </View>
              ))}
            </StateCell>
          </View>
        </View>
      </MatrixPanel>
      <MatrixPanel title="Locked list" note="Drag and move buttons off">
        <SortableList
          items={[
            { id: "power", label: "Power rail", detail: "12V / 4A supply" },
            { id: "clock", label: "Clock divider", detail: "÷8 / 100 ppm" },
          ]}
          disabled
          accessibilityLabel="Locked rack modules"
        />
      </MatrixPanel>
    </View>
  );
}

function PatchBayDemo() {
  const route = (zone: string) => (event: { value: unknown; x: number; y: number; width: number; height: number }) => {
    const value = event.value as { id?: string; kind?: string } | null;
    if (!value || typeof value.id !== "string") return;
    patchRoutes.set({ ...patchRoutes(), [value.id]: zone });
    patchLog.set(
      `${value.id} -> ${zone} / ${Math.round(event.x)}px`,
    );
  };
  const chip = (item: (typeof patchSignals)[number]) => (
    <DragDrop value={{ kind: "signal", id: item.id }} preview={item.label}>
      <View class="flex-row items-center gap-2 border border-border bg-background px-2 py-1.5 hover:border-foreground">
        <Text class="font-mono text-[11px] font-bold text-foreground">
          {item.label}
        </Text>
        <Text class="font-mono text-[11px] text-muted-foreground">{item.detail}</Text>
      </View>
    </DragDrop>
  );
  const routed = (zone: string) => patchSignals.filter((item) => patchRoutes()[item.id] === zone);
  const zone = (id: string, label: string) => (
    <DragDrop
      accept="signal"
      label={label}
      accessibilityLabel={`${label} drop zone`}
      onDrop={route(id)}
      class="min-h-32"
    >
      {routed(id).length > 0 ? (
        <View class="w-full flex-row flex-wrap justify-center gap-2">
          {routed(id).map((item) => chip(item))}
        </View>
      ) : (
        <Text class="font-mono text-[11px] font-bold text-muted-foreground">
          {`[ ${label} ]`}
        </Text>
      )}
    </DragDrop>
  );
  return (
    <View class="w-full gap-4" testID="patch-bay-demo">
      <MatrixPanel title="Routing buses" note="Drag a signal chip between buses">
        <View class="w-full flex-col gap-4">
          <View class="w-full flex-col gap-3 md:flex-row">
            <View class="min-w-0 flex-1">{zone("a", "Route A")}</View>
            <View class="min-w-0 flex-1">{zone("b", "Route B")}</View>
            <View class="min-w-0 flex-1">
              <DragDrop
                accept="control"
                label="Control only"
                accessibilityLabel="Control drop zone"
                onDrop={route("control")}
                class="min-h-32"
              />
            </View>
          </View>
          <Text class="font-mono text-[11px] text-muted-foreground">{`> ${patchLog()}`}</Text>
        </View>
      </MatrixPanel>
      <MatrixPanel title="Inert source" note="Disabled / not draggable">
        <DragDrop value={{ kind: "signal", id: "sig-off" }} preview="SIG-OFF" disabled>
          <View class="w-fit flex-row items-center gap-2 border border-dashed border-border bg-background px-2 py-1.5 opacity-50">
            <Text class="font-mono text-[11px] font-bold text-foreground">
              SIG-OFF
            </Text>
            <Text class="font-mono text-[11px] text-muted-foreground">LOCKED</Text>
          </View>
        </DragDrop>
      </MatrixPanel>
    </View>
  );
}

function DragDropDemo(props: { kind: string }) {
  if (props.kind === "SortableList") return <SortableListDemo />;
  return <PatchBayDemo />;
}

function renderDemo(name: string) {
  switch (name) {
    case "PixelMotion":
      return <PixelMotionDemo />;
    case "DragDrop":
    case "SortableList":
      return <DragDropDemo kind={name} />;
    case "AsciiRule":
      return <AsciiPrimitiveDemo kind="rule" />;
    case "PixelGrid":
      return <AsciiPrimitiveDemo kind="grid" />;
    case "DitherSurface":
      return <AsciiPrimitiveDemo kind="dither" />;
    case "DotMatrix":
      return <AsciiPrimitiveDemo kind="dots" />;
    case "DotDigits":
      return (
        <View class="w-full gap-4">
          <MatrixPanel title="Dot digits / 5x7 matrix readouts" note="LED + Braille + unicode">
            <View class="flex-col gap-5">
              <View class="gap-2">
                <Eyebrow>LED / ACCENT TELEMETRY</Eyebrow>
                <View class="flex-row flex-wrap items-center gap-6">
                  <DotDigits value="98.4%" style="led" tone="accent" size="md" />
                  <DotDigits value="12:48" style="led" size="lg" />
                  <DotDigits value="-04" style="led" tone="danger" size="sm" />
                </View>
              </View>
              <View class="gap-2">
                <Eyebrow>BRAILLE 2x4 / COMPACT TEXT</Eyebrow>
                <View class="flex-row flex-wrap items-center gap-6">
                  <DotDigits value="2026" style="braille" tone="accent" size="lg" />
                  <DotDigits value="OK 99%" style="braille" size="md" />
                </View>
              </View>
              <View class="gap-2">
                <Eyebrow>UNICODE BLOCK GRID</Eyebrow>
                <DotDigits value="42ms" style="unicode" size="sm" />
              </View>
            </View>
          </MatrixPanel>
        </View>
      );
    case "Cursor":
      return <AsciiPrimitiveDemo kind="cursor" />;
    case "PixelIcon":
      return (
        <View class="gap-5">
          <View class="flex-row flex-wrap items-center gap-4 border border-border bg-card p-5">
            {["home", "terminal", "search", "wifi", "cpu", "sliders", "settings", "lock", "bell", "play", "sun", "moon", "check"].map(
              (iconName) => (
                <View class="w-[84px] items-center gap-2 border border-border bg-background p-3">
                  <PixelIcon name={iconName} size="lg" />
                  <Text class="font-mono text-[10px] text-muted-foreground">{iconName}</Text>
                </View>
              ),
            )}
          </View>
          <View class="flex-row flex-wrap items-center gap-4 border border-border bg-card p-4">
            <PixelIcon name="terminal" size="xs" />
            <PixelIcon name="terminal" size="sm" />
            <PixelIcon name="terminal" size="md" />
            <PixelIcon name="terminal" size="lg" tone="primary" />
            <PixelIcon name="warning-diamond" size="xl" tone="danger" />
            <Text class="font-mono text-xs text-muted-foreground">
              Pixelarticons (704 icons) · Gerrit Halfmann · MIT License · Open the Icons page to browse all
            </Text>
          </View>
        </View>
      );
    case "FileIcon":
      return (
        <View class="gap-5">
          <View class="flex-row flex-wrap items-center gap-4 border border-border bg-card p-5">
            {[
              "src/main.rs",
              "src/App.tsx",
              "package.json",
              "README.md",
              "styles.css",
              "index.html",
              "scripts/run.sh",
              "app.py",
              "main.go",
              "photo.png",
              "report.pdf",
              "data.csv",
              "bundle.zip",
              "Dockerfile",
              "LICENSE",
            ].map((path) => (
              <View class="flex flex-row items-center gap-2 border border-border bg-background px-2 py-1">
                <FileIcon path={path} size="sm" tone="muted" />
                <Text class="font-mono text-[11px] text-foreground">{path}</Text>
              </View>
            ))}
          </View>
          <View class="flex-row flex-wrap items-center gap-4 border border-border bg-card p-4">
            <View class="flex flex-row items-center gap-2">
              <FileIcon path="src" directory size="md" tone="primary" />
              <Text class="font-mono text-[11px] text-muted-foreground">directory</Text>
            </View>
            <View class="flex flex-row items-center gap-2">
              <FileIcon path="src/main.rs" size="lg" />
              <Text class="font-mono text-[11px] text-muted-foreground">code</Text>
            </View>
            <View class="flex flex-row items-center gap-2">
              <FileIcon path="photo.png" size="lg" />
              <Text class="font-mono text-[11px] text-muted-foreground">image</Text>
            </View>
          </View>
        </View>
      );
    case "Button":
      return <ButtonDemo />;
    case "Composer":
      return <ComposerDemo />;
    case "RefChip":
    case "AttachmentStrip":
    case "QueueList":
    case "Checklist":
    case "DecisionCard":
    case "QuestionForm":
    case "ElapsedTimer":
    case "ShimmerLabel":
    case "NoticeBanner":
    case "ErrorState":
    case "ReconnectBar":
    case "SecretField":
    case "ListPicker":
    case "ReviewFileList":
      return <AgentP0Demo name={name} />;
    case "HintNote":
    case "PasteChip":
    case "ImageAttachmentCard":
    case "DraftChip":
    case "StepGroup":
    case "KeyValueList":
    case "CommentThread":
    case "ChangeSummary":
    case "FilterBar":
    case "ViewToolbar":
    case "FindBar":
    case "AnchorRail":
    case "SettingsList":
    case "ThemeSwatches":
    case "PermissionCard":
    case "CommandMeta":
      return <AgentP1Demo name={name} />;
    case "HistorySearchPopover":
    case "VoiceButton":
    case "ChecksList":
    case "LayoutSwitcher":
    case "ShortcutRecorder":
    case "DensitySwitch":
    case "BrowserBar":
    case "AnnotatedScreenshot":
      return <AgentP2Demo name={name} />;
    case "CodeText":
      return <CodeTextDemo />;
    case "ToolCall":
    case "ToolCallHeader":
    case "ToolCallCommand":
    case "ToolCallChanges":
    case "ToolCallFile":
    case "ToolCallOutput":
      return <ToolCallDemo />;
    case "Stat":
    case "RefreshIndicator":
    case "ImageViewer":
    case "CollapsingHeader":
    case "Trace":
    case "CodeBlock":
      return <NewComponentDemo kind={name} />;
    case "ButtonGroup":
      return <ButtonGroupDemo />;
    case "Toggle":
      return <ToggleDemo group={false} />;
    case "ToggleGroup":
      return <ToggleDemo group />;
    case "Alert":
    case "AlertAction":
    case "AspectRatio":
    case "Avatar":
    case "Badge":
    case "Breadcrumb":
    case "Card":
    case "Empty":
    case "Item":
    case "Kbd":
    case "Label":
    case "Pagination":
    case "Progress":
    case "AsciiMeter":
    case "Separator":
    case "Skeleton":
    case "Spinner":
    case "Table":
    case "StatusLine":
      return name === "Empty" ? (
        <EmptyDemo />
      ) : (
        <DisplayBasicDemo kind={name} />
      );
    case "Checkbox":
    case "Field":
    case "Input":
    case "InputGroup":
    case "InputOtp":
    case "NativeSelect":
    case "RadioGroup":
    case "Slider":
    case "Switch":
    case "Textarea":
      return <FormDemo kind={name} />;
    case "NumberInput":
    case "DatePicker":
    case "TimeField":
    case "ColorPicker":
      return <NewFormDemo kind={name} />;
    case "Accordion":
    case "Calendar":
    case "Carousel":
    case "Collapsible":
    case "Tabs":
    case "Stepper":
    case "Toolbar":
    case "Resizable":
    case "ScrollArea":
    case "Sidebar":
      return <NavigationDemo kind={name} />;
    case "Scrollbar":
      return <ScrollbarDemo />;
    case "SplitView":
      return <SplitViewDemo />;
    case "NavStack":
      return <NavStackDemo />;
    case "NavPage":
      return <NavPageDemo />;
    case "TitleBar":
      return <TitleBarDemo />;
    case "Dialog":
    case "DialogBody":
    case "AlertDialog":
    case "Sheet":
    case "Drawer":
    case "Popover":
    case "Tooltip":
    case "HoverCard":
    case "Toast":
      return <OverlayDemo kind={name} />;
    case "DropdownMenu":
    case "ContextMenu":
    case "Menubar":
    case "ApplicationMenuBar":
    case "Select":
    case "Combobox":
    case "Command":
    case "NavigationMenu":
    case "ComboboxChips":
    case "ComboboxChip":
    case "ComboboxContent":
    case "ComboboxItem":
    case "ComboboxTrigger":
    case "ComboboxGroup":
    case "ComboboxLabel":
    case "ComboboxEmpty":
    case "ComboboxOption":
    case "ComboboxGroupLabel":
    case "CommandRow":
    case "CommandHeading":
    case "CommandEmpty":
    case "CommandShortcut":
    case "CommandSeparator":
      return <MenuDemo kind={name} />;
    case "MenuButton":
      return <MenuButtonDemo />;
    case "Submenu":
      return <SubmenuDemo />;
    case "EmojiPicker":
      return <EmojiPickerDemo />;
    case "Chart":
    case "ChartLegend":
    case "ChartTooltip":
    case "Plot":
    case "DataTable":
    case "Tree":
      return name === "Plot" ? <PlotDemo /> : <DataDemo kind={name} />;
    case "Attachment":
    case "Bubble":
    case "Marker":
    case "Message":
    case "MessageScroller":
    case "Direction":
      return <ChatDemo kind={name} />;
    case "DiffView":
    case "Editor":
    case "RichEditor":
    case "TextView":
    case "DockArea":
    case "Terminal":
      return <DocumentDemo kind={name} />;
    default:
      return <Muted>{`No demo registered for ${name}.`}</Muted>;
  }
}

export function ComponentDemo(props: { name: () => string }) {
  const terminal = platform.idiom === "terminal";
  return <View class={terminal ? "gap-3" : "gap-5"}>{() => renderDemo(props.name())}</View>;
}
