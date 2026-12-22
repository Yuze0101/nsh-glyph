import type { JSX } from "nsh";
import { platform, Text, View } from "nsh";
import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
  Alert,
  AlertDescription,
  AlertTitle,
  AnchorRail,
  AnnotatedScreenshot,
  Area,
  AsciiFrame,
  AsciiRule,
  AspectRatio,
  Attachment,
  AttachmentStrip,
  Avatar,
  AvatarBadge,
  Badge,
  BrowserBar,
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
  Bubble,
  BubbleContent,
  Button,
  ButtonGroup,
  Card,
  Carousel,
  CarouselContent,
  CarouselItem,
  CarouselNext,
  CarouselPrevious,
  Checkbox,
  ChecksList,
  Checklist,
  ChangeSummary,
  CommandMeta,
  CommentThread,
  CodeBlockContent,
  CodeBlockHeader,
  CodeBlockTitle,
  CodeBlockView,
  CollapsingHeader,
  CollapsingHeaderBar,
  CollapsingHeaderTitle,
  Combobox,
  ComboboxContent,
  ComboboxItem,
  ComboboxTrigger,
  Cursor,
  DataTable,
  DatePicker,
  DecisionCard,
  DensitySwitch,
  DiffView,
  DitherSurface,
  DraftChip,
  DotDigits,
  DotMatrix,
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
  ElapsedTimer,
  ErrorState,
  Field,
  FilterBar,
  FindBar,
  HintNote,
  HistorySearchPopover,
  ImageAttachmentCard,
  Input,
  InputGroup,
  InputGroupAddon,
  InputGroupInput,
  InputGroupText,
  InputOtp,
  Kbd,
  KeyValueList,
  Label,
  LayoutSwitcher,
  Line,
  ListPicker,
  Marker,
  MarkerContent,
  MarkerIcon,
  MenuButton,
  Menubar,
  MenubarItem,
  MenubarMenu,
  Message,
  MessageAvatar,
  MessageContent,
  NativeSelect,
  NoticeBanner,
  NumberInput,
  PasteChip,
  FileIcon,
  PixelGrid,
  PixelIcon,
  PixelMotion,
  Plot,
  PermissionCard,
  Progress,
  QuestionForm,
  QueueList,
  Radio,
  RadioGroup,
  ReconnectBar,
  RefreshIndicator,
  RefChip,
  ResizablePanel,
  ResizablePanelGroup,
  ScrollArea,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
  Separator,
  SecretField,
  ShortcutRecorder,
  Sidebar,
  SidebarContent,
  SidebarGroup,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  Skeleton,
  Slider,
  ShimmerLabel,
  SettingsList,
  Spinner,
  Stat,
  StatusLine,
  Stepper,
  StepGroup,
  Switch,
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
  Tabs,
  TabsContent,
  TabsList,
  TabsTrigger,
  Textarea,
  TextView,
  TimeField,
  Toast,
  Toggle,
  ToggleGroup,
  ToggleGroupItem,
  Toolbar,
  Trace,
  TraceDescription,
  TraceIcon,
  TraceLine,
  TraceTitle,
  TitleBar,
  ReviewFileList,
  ThemeSwatches,
  ViewToolbar,
  VoiceButton,
} from "nsh-glyph";
import siteIcon from "../icon.png";
import type { CatalogEntry, Family } from "./catalog";

const FAMILY_GLYPH: Record<Family, string> = {
  Actions: "▸",
  "Drag & Drop": "⠿",
  Basics: "◇",
  Forms: "▰",
  Overlays: "▣",
  Menus: "≡",
  Layout: "▦",
  Chat: "◫",
  Data: "▥",
  Documents: "¶",
  Workspace: "⊞",
  ASCII: "█",
  Motion: "⠿",
};

const FAMILY_BACKDROP: Record<Family, string> = {
  Actions: [
    "▸ ▸ ▸ ▸ ▸ ▸ ▸ ▸ ▸ ▸ ▸ ▸ ▸ ▸ ▸ ▸ ▸ ▸ ▸ ▸",
    "[Execute] [cancel] [save] [run] [stop] [copy]",
    "┌──────┐ ┌──────┐ ┌──────┐ ┌──────┐",
    "│ ░░░░ │ │ ▒▒▒▒ │ │ ▓▓▓▓ │ │ ████ │",
    "└──────┘ └──────┘ └──────┘ └──────┘",
  ].join("\n"),
  "Drag & Drop": [
    "┌──────────────┐   ┌──────────────┐",
    "│ [01] POWER ⠿ │ → │ [▼] ROUTE A  │",
    "├──────────────┤   ├──────────────┤",
    "│ [02] CLOCK ⠿ │   │ [DROP HERE]  │",
    "└──────────────┘   └──────────────┘",
  ].join("\n"),
  Basics: [
    "┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐",
    "│ ░ CARD │ │ ▒ ITEM │ │ ▓ KBD  │ │ █ BADGE│",
    "├────────┤ ├────────┤ ├────────┤ ├────────┤",
    "│ [OPEN] │ │ [READ] │ │ [⌘K]   │ │ [NEW]  │",
    "└────────┘ └────────┘ └────────┘ └────────┘",
  ].join("\n"),
  Forms: [
    "[x] Enable  [ ] debug  [o] pixel  ( ) paper",
    "> Input_______________________________",
    "▰▰▰▰▰▰▱▱▱▱ 60%   ▰▰▰▰▰▰▰▰▱▱ 80%",
    "┌──────────┐ ┌──────────┐ [ENTER]",
    "> nsh-glyph_ > password_ > value____",
  ].join("\n"),
  Overlays: [
    "┌─ MODAL ───────────┐ ┌─ POPOVER ─────────┐",
    "│   ░░ FOCUS ░░     │ │  ▒▒▒▒ FILTER ▒▒▒▒ │",
    "│   [CANCEL] [OK]   │ │  [x]  [ ]  [x]    │",
    "└───────────────────┘ └───────────────────┘",
    "   ESC / ENTER / BACKDROP       ░░░░░░░░░░",
  ].join("\n"),
  Menus: [
    "┌────────┬────────┬────────┬────────┬────────┐",
    "│  FILE  │  EDIT  │  VIEW  │  RUN   │  HELP  │",
    "├────────┴────────┴────────┴────────┴────────┤",
    "│ ▸ OPEN        > SAVE        > EXPORT     │",
    "│   CLOSE         COPY           MORE ▸    │",
  ].join("\n"),
  Layout: [
    "┌──────────┬──────────┬──────────┬──────────┐",
    "│ ░░ NAV   │ ▒▒ LIST  │ ▓▓ PANE  │ ██ VIEW  │",
    "├──────────┼──────────┼──────────┼──────────┤",
    "│ ◫ TAB    │ ◫ TAB    │ ◫ TAB    │ ◫ TAB    │",
    "├──────────┴──────────┴──────────┴──────────┤",
    "│ ◫  ◫  ◫  ◫  ◫  ◫  ◫  ◫  ◫  ◫  ◫  ◫  ◫  ◫ │",
  ].join("\n"),
  Chat: [
    "╭──────────────────────╮  ╭──────────────────────╮",
    "│ > outgoing message_  │  │ ░░ incoming reply    │",
    "╰──────────────────────╯  ╰──────────────────────╯",
    "  [12:04] [Delivered]      [op] [avatar] [react]",
    "╭──────╮ ╭──────╮ ╭──────╮ ╭──────╮ ╭──────╮",
    "│ FILE │ │ PDF  │ │ IMG  │ │ NOTE │ │ [OK] │",
    "╰──────╯ ╰──────╯ ╰──────╯ ╰──────╯ ╰──────╯",
  ].join("\n"),
  Data: [
    "┌─────┬────────┬────────┬────────┬────────┐",
    "│  #  │ ░░ A   │ ▒▒ B   │ ▓▓ C   │ ██ D   │",
    "├─────┼────────┼────────┼────────┼────────┤",
    "│ 001 │ 82.4%  │ 64.0%  │ 92.8%  │ 12.6%  │",
    "│ 002 │ 48.2%  │ 76.5%  │ 53.1%  │ 88.0%  │",
    "└─────┴────────┴────────┴────────┴────────┘",
  ].join("\n"),
  Documents: [
    "01 ┌──────────────────────────────────────┐",
    "02 │ fn main() {                          │",
    "03 │     ░░░░░░░░  ▒▒▒▒▒▒▒▒  ▓▓▓▓▓▓▓▓    │",
    "04 │     ████████  ░░░░░░░░  ▒▒▒▒▒▒▒▒    │",
    "05 │ }                                    │",
    "06 └──────────────────────────────────────┘",
  ].join("\n"),
  Workspace: [
    "┌──────────┬─────────────────────────────┐",
    "│ ░ FILES  │ ▒ EDITOR / MAIN.RS          │",
    "├──────────┼─────────────────────────────┤",
    "│ > src    │ 01 fn main() {              │",
    "│ > ui     │ 02     ░░░░░  ▒▒▒▒▒▒       │",
    "├──────────┴─────────────────────────────┤",
    "│ > TERMINAL_                             │",
    "└────────────────────────────────────────┘",
  ].join("\n"),
  ASCII: [
    "╔═════╦═════╦═════╦═════╦═════╦═════╗",
    "║ ░░░ ║ ▒▒▒ ║ ▓▓▓ ║ ███ ║ ░▒▓ ║ ██░ ║",
    "╚═════╩═════╩═════╩═════╩═════╩═════╝",
    "⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏  ▖▘▝▗▖▘▝▗  +----+",
    "> prompt_  ┃  ░▒▓█  ┃  [ OK ]  ┃  END",
  ].join("\n"),
  Motion: [
    "⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏  ▖ ▘ ▝ ▗ ▖ ▘ ▝ ▗",
    "░ ▒ ▓ █ ░ ▒ ▓ █ ░ ▒  ▓ █ ░ ▒ ▓ █ ░ ▒",
    "┌─────┐ ┌─────┐ ┌─────┐ ┌─────┐",
    "│  ●  │ │  ○  │ │  ●  │ │  ○  │",
    "└─────┘ └─────┘ └─────┘ └─────┘",
  ].join("\n"),
};

const PLOT_ROWS = [{ v: 3 }, { v: 5 }, { v: 4 }, { v: 8 }, { v: 6 }, { v: 10 }, { v: 9 }, { v: 12 }];
const DOT_VALUES = Array.from({ length: 28 * 8 }, (_, index) => {
  const x = index % 28;
  const y = Math.floor(index / 28);
  return Math.max(0, 1 - Math.abs(y / 7 - (Math.sin((x / 27) * Math.PI * 2) * 0.35 + 0.5)) * 2.4);
});
const WEEK = ["S", "M", "T", "W", "T", "F", "S"];
const SHORT_DATES = [14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27];
function Caption(props: { children: string }) {
  return <Text class="font-mono text-[11px] text-muted-foreground">{props.children}</Text>;
}

function PreviewBody(props: { name: string }): JSX.Element {
  const terminal = platform.idiom === "terminal";
  switch (props.name) {
    case "Button":
      return (
        <View class="w-full items-center gap-2">
          <View class="flex-row items-center gap-2">
            <Button label="Execute" size="sm" />
            <Button label="Cancel" size="sm" variant="outline" />
            <Button label="Run_" size="sm" variant="ascii" />
          </View>
          <Caption>DEFAULT / OUTLINE / ASCII</Caption>
        </View>
      );
    case "ButtonGroup":
      return (
        <View class="w-full items-center gap-2">
          <ButtonGroup accessibilityLabel="Preview actions">
            <Button label="Back" variant="outline" size="sm" />
            <Button label="Save" variant="outline" size="sm" />
            <Button label="Run" variant="outline" size="sm" />
          </ButtonGroup>
          <Caption>JOINED OUTLINE SEGMENTS</Caption>
        </View>
      );
    case "Badge":
      return (
        <View class="w-full items-center gap-2">
          <View class="flex-row flex-wrap items-center justify-center gap-2">
            <Badge label="new" dot />
            <Badge label="live" variant="secondary" />
            <Badge label="err" variant="destructive" />
          </View>
          <Caption>DEFAULT / SECONDARY / ERROR</Caption>
        </View>
      );
    case "Card":
      return (
        <Card title="Build 042" class="w-full">
          <View class="flex-row items-center justify-between gap-2">
            <Badge label="ready" variant="accent" />
            <Text class="font-mono text-[11px] text-muted-foreground">14.9 MB</Text>
          </View>
        </Card>
      );
    case "Separator":
      return (
        <View class="w-full gap-2">
          <Text class="font-mono text-[11px] text-muted-foreground">ABOVE</Text>
          <Separator />
          <Text class="font-mono text-[11px] text-muted-foreground">BELOW</Text>
        </View>
      );
    case "Label":
      return (
        <View class="w-full gap-1.5">
          <Label label="Project name" required />
          <Input defaultValue="nsh-glyph" accessibilityLabel="Project name" />
        </View>
      );
    case "Kbd":
      return (
        <View class="w-full items-center gap-2">
          <View class="flex-row items-center gap-2">
            <Kbd label="CMD" />
            <Kbd label="K" />
            <Text class="font-mono text-[11px] text-muted-foreground">/</Text>
            <Kbd label="ESC" />
          </View>
          <Caption>SHORTCUT / SEQUENCE / KEY CAP</Caption>
        </View>
      );
    case "Skeleton":
      return (
        <View class="w-full flex-row items-center gap-3">
          <Skeleton class="h-10 w-10 shrink-0" />
          <View class="flex-1 gap-2">
            <Skeleton class="h-3 w-full" />
            <Skeleton class="h-3 w-3/4" />
          </View>
        </View>
      );
    case "Spinner":
      return (
        <View class="w-full items-center gap-3">
          <View class="flex-row items-center gap-3">
            <Spinner animated={false} />
            <Spinner variant="matrix" animated={false} />
            <Spinner variant="dots" animated={false} />
            <Spinner variant="led" animated={false} />
            <Spinner variant="ascii" animated={false} />
          </View>
          <Caption>BRAILLE / MATRIX / DOTS / LED / ASCII</Caption>
        </View>
      );
    case "Alert":
      return (
        <Alert title="Build ready" tone="success" class="w-full">
          <AlertTitle title="Native runtime ready" />
          <AlertDescription description="25 tests passed." />
        </Alert>
      );
    case "Avatar":
      return (
        <View class="w-full items-center gap-2">
          <View class="flex-row items-end gap-3">
            <Avatar fallback="CN" size="sm" />
            <Avatar fallback="AY" />
            <Avatar fallback="ER" size="lg">
              <AvatarBadge icon="plus" />
            </Avatar>
          </View>
          <Caption>SM 24 / MD 32 / LG 40</Caption>
        </View>
      );
    case "AspectRatio":
      return (
        <AspectRatio ratio={16 / 9} class="w-[172px]">
          <View class="h-full w-full items-center justify-center border border-border bg-muted">
            <Text class="font-mono text-lg font-bold tracking-widest text-primary">16:9</Text>
          </View>
        </AspectRatio>
      );
    case "Empty":
      return (
        <Empty class="w-full gap-1 p-2 md:p-2">
          <EmptyHeader class="gap-1">
            <EmptyMedia variant="icon" icon="inbox" class="mb-0" />
            <EmptyTitle title="No builds" />
            <EmptyDescription description="Nothing here yet." />
          </EmptyHeader>
        </Empty>
      );
    case "Item":
      return (
        <View class="w-full flex-row items-center gap-2 border border-border bg-card px-2 py-2">
          <PixelIcon name="box" size="sm" tone="primary" />
          <View class="min-w-0 flex-1 gap-0.5">
            <Text class="font-mono text-[11px] font-bold">Core</Text>
            <Text class="font-mono text-[11px] text-muted-foreground">web runtime</Text>
          </View>
          <Badge label="ready" variant="accent" />
        </View>
      );
    case "Breadcrumb":
      return (
        <Breadcrumb>
          <BreadcrumbList>
            <BreadcrumbItem>
              <BreadcrumbLink label="docs" href="/components" />
            </BreadcrumbItem>
            <BreadcrumbItem>
              <BreadcrumbSeparator symbol="::" />
            </BreadcrumbItem>
            <BreadcrumbItem>
              <BreadcrumbLink label="components" href="/components" />
            </BreadcrumbItem>
            <BreadcrumbItem>
              <BreadcrumbSeparator />
            </BreadcrumbItem>
            <BreadcrumbItem>
              <BreadcrumbPage label="Button" />
            </BreadcrumbItem>
          </BreadcrumbList>
        </Breadcrumb>
      );
    case "Pagination":
      return (
        <View class="w-full items-center gap-2">
          <View class="flex-row items-center gap-2">
            <Button icon="chevron-left" size="icon-sm" variant="outline" accessibilityLabel="Previous page" />
            <Button label="2" size="sm" />
            <Button icon="chevron-right" size="icon-sm" variant="outline" accessibilityLabel="Next page" />
          </View>
          <Caption>PREVIOUS / CURRENT / NEXT</Caption>
        </View>
      );
    case "Progress":
      return (
        <View class="w-full gap-3">
          <Progress
            used={12.4}
            limit={20}
            formatValue="${value}"
            accessibilityLabel="Budget"
          />
          <Progress
            used={18.4}
            limit={20}
            formatValue="${value}"
            accessibilityLabel="Budget near limit"
          />
        </View>
      );
    case "Table":
      return (
        <Table accessibilityLabel="Build table preview" class="w-full">
          <TableHeader>
            <TableRow>
              <TableHead text="Module" class="px-2 py-1" />
              <TableHead text="State" class="px-2 py-1" />
            </TableRow>
          </TableHeader>
          <TableBody>
            <TableRow>
              <TableCell class="px-2 py-1">
                <Text class="font-mono text-[11px] font-bold">core</Text>
              </TableCell>
              <TableCell class="px-2 py-1">
                <Badge label="ready" variant="accent" />
              </TableCell>
            </TableRow>
            <TableRow>
              <TableCell class="px-2 py-1">
                <Text class="font-mono text-[11px] font-bold">forms</Text>
              </TableCell>
              <TableCell class="px-2 py-1">
                <Badge label="running" variant="outline" />
              </TableCell>
            </TableRow>
          </TableBody>
        </Table>
      );
    case "Input":
      return (
        <View class="w-full gap-2">
          <Input defaultValue="nsh-glyph" accessibilityLabel="Package name" />
          <Caption>FOCUS / INVALID / DISABLED</Caption>
        </View>
      );
    case "InputGroup":
      return (
        <View class="w-full items-center gap-2">
          <InputGroup>
            <InputGroupAddon>
              <PixelIcon name="search" size="sm" tone="muted" />
            </InputGroupAddon>
            <InputGroupInput placeholder="Search..." accessibilityLabel="Search components" />
            <InputGroupAddon align="inlineEnd">
              <InputGroupText label="12 results" />
            </InputGroupAddon>
          </InputGroup>
          <Caption>ICON / CONTROL / RESULTS</Caption>
        </View>
      );
    case "Textarea":
      return (
        <Textarea
          defaultValue={"Release ready.\nNo blockers."}
          accessibilityLabel="Release notes"
          class="w-full"
        />
      );
    case "Checkbox":
      return (
        <View class="w-full gap-3">
          <Checkbox label="Enable telemetry" defaultChecked />
          <Checkbox label="Publish preview" />
        </View>
      );
    case "RadioGroup":
      return (
        <RadioGroup value="pixel" accessibilityLabel="Theme direction">
          <Radio value="pixel" label="Pixel terminal" />
          <Radio value="paper" label="Printed system" />
        </RadioGroup>
      );
    case "Switch":
      return (
        <View class="w-full gap-3">
          <Switch label="Auto deploy" defaultChecked />
          <Switch label="Preview builds" />
        </View>
      );
    case "Slider":
      return (
        <View class="w-full gap-3">
          <Slider defaultValue={68} accessibilityLabel="Output density" />
          <View class="flex-row items-center justify-between">
            <Caption>DENSITY</Caption>
            <Text class="font-mono text-[11px] font-bold">68</Text>
          </View>
        </View>
      );
    case "NativeSelect":
      return (
        <View class="w-full">
          <NativeSelect
            options={[
              { value: "core", title: "Core" },
              { value: "forms", title: "Forms" },
              { value: "overlays", title: "Overlays" },
            ]}
            defaultValue="forms"
            accessibilityLabel="Component family"
          />
        </View>
      );
    case "InputOtp":
      return (
        <InputOtp
          length={6}
          groups={3}
          defaultValue="A7k9q2"
          compact
          separators
          accessibilityLabel="One-time code"
        />
      );
    case "Field":
      return (
        <View class="w-full">
          <Field label="Email" description="Build notifications">
            <Input defaultValue="dev@nsh.dev" accessibilityLabel="Email" />
          </Field>
        </View>
      );
    case "RefreshIndicator":
      return (
        <View class="w-full items-center gap-2">
          <View class="relative h-7 w-full items-center justify-center">
            <RefreshIndicator label="Syncing" refreshing />
          </View>
          <Caption>PULL / SYNC / READY</Caption>
        </View>
      );
    case "Stat":
      return (
        <Stat
          label="Uptime"
          value="99"
          unit="%"
          display="matrix"
          tone="accent"
          note="30d window"
        />
      );
    case "StatusLine":
      return (
        <View class="w-full gap-1.5">
          <StatusLine label="Engine" value="Ready" tone="success" />
          <StatusLine label="Queue" value="03 Jobs" tone="warning" />
          <StatusLine label="Assets" value="Local" tone="muted" />
        </View>
      );
    case "Toggle":
      return (
        <View class="w-full items-center gap-2">
          <View class="flex-row items-center gap-2">
            <Toggle icon="bookmark" label="Bookmark" size="sm" defaultPressed />
            <Toggle icon="heart" variant="outline" size="sm" accessibilityLabel="Heart" />
          </View>
          <Caption>ICON + LABEL / ICON ONLY</Caption>
        </View>
      );
    case "NumberInput":
      return (
        <View class="w-full gap-2">
          <NumberInput defaultValue={4} min={0} max={12} accessibilityLabel="Worker count" />
          <Caption>MIN 0 / MAX 12 / STEP 1</Caption>
        </View>
      );
    case "DatePicker":
      return (
        <View class="w-full">
          <DatePicker label="Start" defaultValue="2026-12-15" />
        </View>
      );
    case "TimeField":
      return (
        <View class="w-full">
          <TimeField label="Alarm" defaultValue="09:30" hourCycle="h12" />
        </View>
      );
    case "ColorPicker":
      return (
        <View class="w-full gap-2 border border-border bg-card p-2">
          <View class="flex-row items-center justify-between">
            <Text class="font-mono text-[11px] font-bold text-muted-foreground">
              SURFACE
            </Text>
            <Text class="font-mono text-[11px] font-bold">#22261C</Text>
          </View>
          <View class="h-8 w-full flex-row">
            <View class="flex-1 bg-primary" />
            <View class="flex-1 bg-foreground" />
            <View class="flex-1 bg-muted" />
            <View class="flex-1 bg-secondary" />
            <View class="flex-1 bg-destructive" />
          </View>
          <View class="flex-row items-center gap-2">
            <Progress value={64} accessibilityLabel="Hue" class="flex-1" />
            <PixelIcon name="eyedropper" size="sm" tone="muted" />
          </View>
        </View>
      );
    case "Dialog":
      return (
        <AsciiFrame title="Archive build" class="w-full">
          <View class="gap-2 p-2">
            <Text class="font-mono text-[11px] text-muted-foreground">Ship this release?</Text>
            <View class="flex-row justify-end gap-1.5">
              <Button label="Cancel" size="sm" variant="outline" />
              <Button label="Confirm" size="sm" />
            </View>
          </View>
        </AsciiFrame>
      );
    case "Popover":
      return (
        <View class="w-full items-center gap-1.5">
          <AsciiFrame title="Filters" style="brackets" class="w-full">
            <View class="flex-row items-center gap-3 px-2 pb-2">
              <Checkbox label="Grid" defaultChecked />
              <Checkbox label="Snap" />
            </View>
          </AsciiFrame>
        </View>
      );
    case "Toast":
      return (
        <Toast
          title="Build ready"
          description="Web bundle compiled."
          tone="success"
          duration={0}
          closable={false}
          class="w-full"
        />
      );
    case "ImageViewer":
      return (
        <View class={`${terminal ? "w-full gap-1 border border-border bg-card p-2" : "h-[84px] w-full flex-row overflow-hidden border border-border bg-muted"}`}>
          <View class={`${terminal ? "hidden" : "h-full w-[96px] items-center justify-center bg-card"}`}>
            <PixelIcon name="image" size="xl" tone="muted" />
          </View>
          <View class={`min-w-0 flex-1 gap-1 ${terminal ? "" : "p-2"}`}>
            <View class="flex-row items-center justify-between gap-2">
              <Text class="font-mono text-[11px] font-bold">{terminal ? "[IMG] COVER.PNG" : "COVER.PNG"}</Text>
              <Badge label="1 / 3" variant="outline" />
            </View>
            <Text class="font-mono text-[11px] text-muted-foreground">{terminal ? "1200x800 · asset:/cover.png · fit contain · Esc closes" : "1200 x 800"}</Text>
          </View>
        </View>
      );
    case "DropdownMenu":
      return (
        <View class="w-full gap-1.5">
          <View class="flex-row items-center justify-between gap-2">
            <Button label="Actions" size="sm" variant="outline" />
            <Badge label="Open" variant="accent" />
          </View>
          <View class="w-full gap-1 border border-border bg-card p-1.5">
            <View class="flex-row items-center justify-between">
              <Text class="font-mono text-[11px] font-bold">{"> Run build"}</Text>
              <Kbd label="CMD R" />
            </View>
            <View class="flex-row items-center justify-between">
              <Text class="font-mono text-[11px] text-muted-foreground">  Save</Text>
              <Kbd label="CMD S" />
            </View>
          </View>
        </View>
      );
    case "Menubar":
      return (
        <View class="w-full items-center gap-2">
          <Menubar accessibilityLabel="Menubar preview" class="w-full">
            <MenubarMenu label="File">
              <MenubarItem label="New tab" shortcut="CMD+T" />
            </MenubarMenu>
            <MenubarMenu label="Edit">
              <MenubarItem label="Undo" shortcut="CMD+Z" />
            </MenubarMenu>
            <MenubarMenu label="View">
              <MenubarItem label="Reload" shortcut="CMD+R" />
            </MenubarMenu>
          </Menubar>
          <Caption>FILE / EDIT / VIEW</Caption>
        </View>
      );
    case "Select":
      return (
        <View class="w-full">
          <Select defaultValue="forms" placeholder="Choose a family">
            <SelectTrigger accessibilityLabel="Component family">
              <SelectValue placeholder="Choose a family" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="core" title="Core" />
              <SelectItem value="forms" title="Forms" />
              <SelectItem value="overlays" title="Overlays" />
            </SelectContent>
          </Select>
        </View>
      );
    case "Combobox":
      return (
        <View class="w-full">
          <Combobox
            defaultValue={["forms"]}
            placeholder="Select a family"
            accessibilityLabel="Component family"
          >
            <ComboboxTrigger />
            <ComboboxContent>
              <ComboboxItem value="core" title="Core" />
              <ComboboxItem value="forms" title="Forms" />
              <ComboboxItem value="overlays" title="Overlays" />
            </ComboboxContent>
          </Combobox>
        </View>
      );
    case "Command":
      return (
        <View class="w-full gap-1 border border-border bg-popover p-1.5">
          <Input placeholder="Search commands..." accessibilityLabel="Search commands" />
          <View class="flex-row items-center justify-between px-1">
            <Text class="font-mono text-[11px] font-bold">{"> Run build"}</Text>
            <Kbd label="CMD R" />
          </View>
          <View class="flex-row items-center justify-between px-1">
            <Text class="font-mono text-[11px] text-muted-foreground">  Open docs</Text>
            <Kbd label="Enter" />
          </View>
        </View>
      );
    case "NavigationMenu":
      return (
        <View class="w-full gap-2">
          <View class="flex-row items-center gap-1 border-b border-border pb-1.5">
            <Button label="Components v" size="sm" variant="ghost" />
            <Button label="Reference v" size="sm" variant="ghost" />
          </View>
          <View class="gap-1 border border-border bg-card p-1.5">
            <Text class="font-mono text-[11px] font-bold">{"> Components"}</Text>
            <Text class="font-mono text-[11px] text-muted-foreground">Forms / Overlays</Text>
          </View>
        </View>
      );
    case "EmojiPicker":
      return (
        <View class="w-full gap-2 border border-border bg-card p-2">
          <Input placeholder="Search emoji" accessibilityLabel="Search emoji" />
          <View class="flex-row items-center justify-between gap-1">
            <Button label="🎉" size="sm" variant="ghost" />
            <Button label="🚀" size="sm" variant="ghost" />
            <Button label="👀" size="sm" variant="ghost" />
            <Button label="👍" size="sm" variant="ghost" />
          </View>
        </View>
      );
    case "MenuButton":
      return (
        <View class="w-full items-center gap-2">
          <MenuButton
            label="Actions"
            accessibilityLabel="Actions menu"
            items={[
              { id: "run", label: "Run" },
              { id: "save", label: "Save" },
            ]}
          />
          <Caption>SYSTEM MENU / NATIVE / ITEMS</Caption>
        </View>
      );
    case "Tabs":
      return (
        <Tabs defaultValue="preview" class="w-full">
          <TabsList accessibilityLabel="Preview tabs" addable maxTabs={12}>
            <TabsTrigger value="preview" label="Preview" closable unread />
            <TabsTrigger value="api" label="API" closable />
          </TabsList>
          <TabsContent value="preview">
            <View class="pt-2">
              <Text class="font-mono text-[11px] font-bold">LIVE COMPONENT PANEL</Text>
            </View>
          </TabsContent>
          <TabsContent value="api">
            <View class="pt-2">
              <Text class="font-mono text-[11px] font-bold">PROPS / EVENTS</Text>
            </View>
          </TabsContent>
        </Tabs>
      );
    case "Accordion":
      return (
        <Accordion collapsible defaultValue={["one"]} class="w-full">
          <AccordionItem value="one">
            <AccordionTrigger label="Build details" />
            <AccordionContent>
              <Text class="font-mono text-[11px] text-muted-foreground">25 tests passed.</Text>
            </AccordionContent>
          </AccordionItem>
          <AccordionItem value="two">
            <AccordionTrigger label="Release notes" />
          </AccordionItem>
        </Accordion>
      );
    case "ScrollArea":
      return (
        <ScrollArea class="h-[88px] w-full border border-border p-2">
          <View class="gap-1">
            <Text class="font-mono text-[11px] font-bold">{"> row 01 / native"}</Text>
            <Text class="font-mono text-[11px] text-muted-foreground">{"> row 02 / pixel"}</Text>
            <Text class="font-mono text-[11px] text-muted-foreground">{"> row 03 / matrix"}</Text>
            <Text class="font-mono text-[11px] text-muted-foreground">{"> row 04 / ascii"}</Text>
            <Text class="font-mono text-[11px] text-muted-foreground">{"> row 05 / scroll"}</Text>
          </View>
        </ScrollArea>
      );
    case "Resizable":
      return (
        <View class="h-[88px] w-full overflow-hidden border border-border">
          <ResizablePanelGroup orientation="horizontal" withHandle handleAccessibilityLabel="Resize preview">
            <ResizablePanel size={82} minSize={52}>
              <View class="h-full gap-1 bg-card p-2">
                <Text class="font-mono text-[11px] font-bold">SRC</Text>
                <Text class="font-mono text-[11px] text-muted-foreground">ui/</Text>
              </View>
            </ResizablePanel>
            <ResizablePanel size={104} minSize={60}>
              <View class="h-full gap-1 bg-background p-2">
                <Text class="font-mono text-[11px] font-bold">VIEW</Text>
                <Text class="font-mono text-[11px] text-muted-foreground">ready</Text>
              </View>
            </ResizablePanel>
          </ResizablePanelGroup>
        </View>
      );
    case "Sidebar":
      return (
        <View class="h-[88px] w-full flex-row overflow-hidden border border-border">
          <Sidebar class="h-full w-[108px] border-r border-sidebar-border">
            <SidebarContent>
              <SidebarGroup>
                <SidebarMenu>
                  <SidebarMenuItem>
                    <SidebarMenuButton label="Overview" selected />
                  </SidebarMenuItem>
                  <SidebarMenuItem>
                    <SidebarMenuButton label="Components" />
                  </SidebarMenuItem>
                </SidebarMenu>
              </SidebarGroup>
            </SidebarContent>
          </Sidebar>
          <View class="min-w-0 flex-1 gap-1 p-2">
            <Text class="font-mono text-[11px] font-bold">DASHBOARD</Text>
            <Text class="font-mono text-[11px] text-muted-foreground">{"> workspace"}</Text>
          </View>
        </View>
      );
    case "Carousel":
      return (
        <Carousel accessibilityLabel="Carousel preview" class="w-full">
          <CarouselContent>
            <CarouselItem accessibilityLabel="Slide 1">
              <View class="h-[54px] w-full items-center justify-center border border-border bg-card">
                <Text class="font-display text-xl font-bold">01</Text>
              </View>
            </CarouselItem>
            <CarouselItem accessibilityLabel="Slide 2">
              <View class="h-[54px] w-full items-center justify-center border border-border bg-card">
                <Text class="font-display text-xl font-bold">02</Text>
              </View>
            </CarouselItem>
          </CarouselContent>
          <View class="mt-1 flex-row items-center justify-between">
            <CarouselPrevious>
              <Text class="font-mono text-[11px]">{"<"}</Text>
            </CarouselPrevious>
            <Caption>1 / 3</Caption>
            <CarouselNext>
              <Text class="font-mono text-[11px]">{">"}</Text>
            </CarouselNext>
          </View>
        </Carousel>
      );
    case "Calendar":
      return (
        <View class="w-full gap-1.5">
          <View class="flex-row items-center justify-between">
            <Text class="font-mono text-[11px] font-bold">DEC 2026</Text>
            <View class="flex-row items-center gap-2">
              <PixelIcon name="chevron-left" size="xs" tone="muted" />
              <PixelIcon name="chevron-right" size="xs" tone="muted" />
            </View>
          </View>
          <View class="w-full flex-row">
            {WEEK.map((day) => (
              <View class="w-[14.28%] items-center">
                <Text class="font-mono text-[11px] font-bold text-muted-foreground">{day}</Text>
              </View>
            ))}
          </View>
          <View class="w-full flex-row flex-wrap">
            {SHORT_DATES.map((day) => (
              <View class="w-[14.28%] items-center py-0.5">
                <View class={`h-5 w-5 items-center justify-center ${day === 15 ? "bg-primary" : ""}`}>
                  <Text
                    class={`font-mono text-[11px] font-bold ${
                      day === 15 ? "text-primary-foreground" : "text-foreground"
                    }`}
                  >
                    {String(day)}
                  </Text>
                </View>
              </View>
            ))}
          </View>
        </View>
      );
    case "NavStack":
      return (
        <View class="w-full gap-1.5">
          <View class="w-full overflow-hidden border border-border bg-card">
            <TitleBar title="Root" status="01" />
          </View>
          <View class="w-full border border-border bg-card px-2 py-1.5">
            <Text class="font-mono text-[11px] font-bold">{"> Detail"}</Text>
          </View>
          <View class="flex-row items-center gap-2">
            <Badge label="Push" variant="outline" />
            <Caption>2 PAGES / STACK</Caption>
          </View>
        </View>
      );
    case "NavPage":
      return (
        <View class="w-full overflow-hidden border border-border bg-card">
          <TitleBar title="Release" status="Live" />
          <View class="gap-1 p-2">
            <Text class="font-mono text-[11px] font-bold">{"> Overview"}</Text>
            <Text class="font-mono text-[11px] text-muted-foreground">native page content</Text>
          </View>
        </View>
      );
    case "Stepper":
      return (
        <View class="w-full items-center gap-2">
          <Stepper steps={["Plan", "Build", "Ship"]} current={2} />
          <Caption>STEP 02 / 03</Caption>
        </View>
      );
    case "Toolbar":
      return (
        <Toolbar accessibilityLabel="Toolbar preview" class="w-full">
          <View class="w-full flex-row items-center justify-between gap-2">
            <Button label="Back" size="sm" variant="outline" />
            <Button label="Forward" size="sm" variant="ghost" />
            <Button label="Save" size="sm" />
          </View>
        </Toolbar>
      );
    case "TitleBar":
      return (
        <View class="w-full overflow-hidden border border-border bg-card">
          <TitleBar
            title="Workspace"
            status="Ready"
            trailing={<Badge label="3" variant="outline" />}
          />
        </View>
      );
    case "Scrollbar":
      return (
        <View class="h-[88px] w-full flex-row items-stretch gap-2">
          <ScrollArea class="h-full flex-1 border border-border p-2">
            <View class="gap-1">
              <Text class="font-mono text-[11px] font-bold">01 / overview</Text>
              <Text class="font-mono text-[11px] text-muted-foreground">02 / components</Text>
              <Text class="font-mono text-[11px] text-muted-foreground">03 / tokens</Text>
              <Text class="font-mono text-[11px] text-muted-foreground">04 / patterns</Text>
            </View>
          </ScrollArea>
          <View class="h-full w-2 border border-border bg-muted">
            <View class="h-7 w-full bg-foreground" />
          </View>
        </View>
      );
    case "SplitView":
      return (
        <View class="h-[88px] w-full flex-row overflow-hidden border border-border bg-card">
          <View class="flex-1 gap-1 p-2">
            <Text class="font-mono text-[11px] font-bold">LIST</Text>
            <Text class="font-mono text-[11px] text-muted-foreground">{"> inbox"}</Text>
          </View>
          <Separator orientation="vertical" />
          <View class="flex-1 gap-1 p-2">
            <Text class="font-mono text-[11px] font-bold">DETAIL</Text>
            <Text class="font-mono text-[11px] text-muted-foreground">release</Text>
          </View>
          <Separator orientation="vertical" />
          <View class="flex-1 gap-1 bg-muted p-2">
            <Text class="font-mono text-[11px] font-bold">PREVIEW</Text>
          </View>
        </View>
      );
    case "CollapsingHeader":
      return (
        <CollapsingHeader collapsed={false} class="w-full">
          <View class="h-12 w-full items-center justify-center border border-border bg-muted">
            <Text class="font-display text-sm font-bold">BACKDROP</Text>
          </View>
          <CollapsingHeaderBar>
            <CollapsingHeaderTitle text="Recent" />
          </CollapsingHeaderBar>
        </CollapsingHeader>
      );
    case "Message":
      return (
        <Message align="start" class="w-full">
          <MessageAvatar><Avatar fallback="OP" alt="OP" /></MessageAvatar>
          <MessageContent><Bubble variant="muted">
                <BubbleContent>
                  <Text class="font-mono text-[11px]">Build is ready.</Text>
                </BubbleContent>
              </Bubble></MessageContent>
        </Message>
      );
    case "Bubble":
      return (
        <View class="w-full gap-2">
          <Bubble align="end">
            <BubbleContent>
              <Text class="font-mono text-[11px]">Ship it.</Text>
            </BubbleContent>
          </Bubble>
          <Bubble variant="muted">
            <BubbleContent>
              <Text class="font-mono text-[11px]">Checks passed.</Text>
            </BubbleContent>
          </Bubble>
        </View>
      );
    case "Attachment":
      return (
        <Attachment
          name="release-notes.pdf"
          meta="PDF / 2.4 MB"
          glyph="PDF"
          status="ready"
          class="w-full"
        />
      );
    case "Marker":
      return (
        <View class="w-full gap-2">
          <Marker>
            <MarkerIcon icon="git-branch" />
            <MarkerContent text="Switched to a new branch" />
          </Marker>
          <Marker variant="separator">
            <MarkerContent text="Today" />
          </Marker>
        </View>
      );
    case "AsciiRule":
      return (
        <View class="w-full gap-2">
          <AsciiRule label="Section" length={10} />
          <AsciiRule length={16} glyph="=" decorative />
        </View>
      );
    case "PixelGrid":
      return <PixelGrid columns={18} rows={4} glyph="+" />;
    case "DitherSurface":
      return (
        <DitherSurface pattern="dots" tone="accent" class="w-full">
          <View class="p-3">
            <Text class="font-mono text-[11px] font-bold">DITHER SURFACE</Text>
          </View>
        </DitherSurface>
      );
    case "DotMatrix":
      return (
        <DotMatrix
          columns={28}
          rows={8}
          values={DOT_VALUES}
          mode="braille"
          tone="accent"
          decorative
        />
      );
    case "DotDigits":
      return (
        <View class="w-full items-center gap-2">
          <DotDigits value="82%" style="led" size="md" tone="accent" />
          <Caption>5x7 MATRIX / LED / BRAILLE</Caption>
        </View>
      );
    case "Cursor":
      return (
        <View class="w-full items-center gap-2">
          <View class="flex-row items-center gap-2">
            <Cursor mode="block" />
            <Text class="font-mono text-[11px] font-bold">READY_</Text>
          </View>
          <View class="flex-row items-center gap-2">
            <Cursor mode="underscore" />
            <Text class="font-mono text-[11px] text-muted-foreground">WAITING_</Text>
          </View>
        </View>
      );
    case "FileIcon":
      return (
        <View class="w-full items-center gap-3">
          <View class="flex-row flex-wrap items-center justify-center gap-4">
            <FileIcon path="src/main.rs" size="lg" tone="muted" />
            <FileIcon path="package.json" size="lg" tone="muted" />
            <FileIcon path="README.md" size="lg" tone="muted" />
            <FileIcon path="photo.png" size="lg" tone="muted" />
            <FileIcon path="bundle.zip" size="lg" tone="muted" />
            <FileIcon path="src" directory size="lg" tone="primary" />
          </View>
          <Caption>PATH DERIVED / TERMINAL GLYPHS</Caption>
        </View>
      );
    case "PixelIcon":
      return (
        <View class="w-full items-center gap-3">
          <View class="flex-row items-center gap-4">
            <PixelIcon name="terminal" size="lg" tone="primary" />
            <PixelIcon name="check" size="lg" />
            <PixelIcon name="warning-diamond" size="lg" tone="danger" />
            <PixelIcon name="arrow-right" size="lg" tone="muted" />
          </View>
          <Caption>704 ICONS / THEME AWARE</Caption>
        </View>
      );
    case "Plot":
      return (
        <View class="h-[88px] w-full overflow-hidden">
          <Plot
            data={PLOT_ROWS}
            y="v"
            yScale={{ type: "linear", domain: [0, 12] }}
            accessibilityLabel="Build throughput plot"
            style={{ height: 86, width: "100%" }}
          >
            <Area />
            <Line />
          </Plot>
        </View>
      );
    case "DataTable":
      if (terminal) {
        return (
          <View class="w-full gap-1 border border-border bg-card p-2">
            <View class="flex-row items-center gap-2 border-b border-border pb-1">
              <Text class="font-mono text-[11px] font-bold text-muted-foreground">NAME</Text>
              <View class="flex-1" />
              <Text class="font-mono text-[11px] font-bold text-muted-foreground">STATE</Text>
            </View>
            <View class="flex-row items-center gap-2">
              <Text class="font-mono text-[11px] font-bold">Button</Text>
              <View class="flex-1" />
              <Text class="font-mono text-[11px] text-muted-foreground">ready</Text>
            </View>
            <View class="flex-row items-center gap-2">
              <Text class="font-mono text-[11px] font-bold">Dialog</Text>
              <View class="flex-1" />
              <Text class="font-mono text-[11px] text-muted-foreground">ready</Text>
            </View>
          </View>
        );
      }
      return (
        <DataTable
          columns={[
            { key: "name", title: "Name", width: 96 },
            { key: "state", title: "State", width: 80 },
          ]}
          data={[
            { name: "Button", state: "ready" },
            { name: "Dialog", state: "ready" },
          ]}
          rowHeight={24}
          headerHeight={24}
          class="w-full"
        />
      );
    case "Tree":
      return (
        <View class="w-full gap-1 border border-border bg-card p-2">
          <View class="flex-row items-center gap-2">
            <PixelIcon name="folder" size="xs" tone="primary" />
            <Text class="font-mono text-[11px] font-bold">src</Text>
          </View>
          <View class="flex-row items-center gap-2 pl-4">
            <PixelIcon name="file" size="xs" tone="muted" />
            <Text class="font-mono text-[11px]">data</Text>
          </View>
          <View class="flex-row items-center gap-2 pl-4">
            <PixelIcon name="file" size="xs" tone="muted" />
            <Text class="font-mono text-[11px]">lib.rs</Text>
          </View>
          <View class="flex-row items-center gap-2">
            <PixelIcon name="folder" size="xs" tone="muted" />
            <Text class="font-mono text-[11px]">docs</Text>
          </View>
        </View>
      );
    case "Trace":
      return (
        <Trace class="w-full">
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
        </Trace>
      );
    case "DiffView":
      return (
        <DiffView
          oldValue={"fn build() {\n    run(false);\n}\n"}
          newValue={"fn build() {\n    run(true);\n}\n"}
          layout="unified"
          contextLines={0}
          maxHeight={120}
        />
      );
    case "CodeBlock":
      return (
        <CodeBlockView class="w-full">
          <CodeBlockHeader>
            <CodeBlockTitle title="main.rs" />
          </CodeBlockHeader>
          <CodeBlockContent code={"fn main() {\n    run();\n}"} />
        </CodeBlockView>
      );
    case "Editor":
      return (
        <View class="w-full overflow-hidden border border-border bg-card">
          <View class="flex-row items-center justify-between border-b border-border px-2 py-1">
            <Text class="font-mono text-[11px] font-bold">MAIN.RS</Text>
            <Badge label="Edit" variant="outline" />
          </View>
          <View class="flex-row gap-2 p-2">
            <View class="gap-0.5">
              <Text class="font-mono text-[11px] text-muted-foreground">1</Text>
              <Text class="font-mono text-[11px] text-muted-foreground">2</Text>
              <Text class="font-mono text-[11px] text-muted-foreground">3</Text>
            </View>
            <View class="gap-0.5">
              <Text class="font-mono text-[11px] font-bold">fn main() {"{"}</Text>
              <View class="flex-row items-center gap-1">
                <Cursor mode="bar" />
                <Text class="font-mono text-[11px]">    run();</Text>
              </View>
              <Text class="font-mono text-[11px]">{"}"}</Text>
            </View>
          </View>
        </View>
      );
    case "TextView":
      return (
        <TextView
          markdown={"Build notes\n\n- ready\n- verified"}
          class="w-full"
        />
      );
    case "RichEditor":
      return (
        <View class="w-full gap-1.5 border border-border bg-card p-2">
          <View class="flex-row items-center gap-1.5">
            <Badge label="B" variant="outline" />
            <Badge label="I" variant="outline" />
            <Badge label="H2" variant="outline" />
          </View>
          <Text class="font-display text-sm font-bold">Release notes</Text>
          <Text class="text-xs text-muted-foreground">Web bundle ready.</Text>
        </View>
      );
    case "DockArea":
      return (
        <View class="h-[88px] w-full flex-row overflow-hidden border border-border bg-card">
          <View class="w-[74px] flex-col gap-1 border-r border-border p-1.5">
            <Text class="font-mono text-[11px] font-bold">FILES</Text>
            <Text class="font-mono text-[11px] text-muted-foreground">{"> src"}</Text>
            <Text class="font-mono text-[11px] text-muted-foreground">{"> ui"}</Text>
          </View>
          <View class="min-w-0 flex-1 flex-col gap-1">
            <View class="h-6 flex-row items-center justify-between border-b border-border px-2">
              <Text class="font-mono text-[11px] font-bold">PREVIEW</Text>
              <Badge label="Live" variant="outline" />
            </View>
            <View class="flex-1 p-2">
              <Text class="font-mono text-[11px] text-muted-foreground">/notes</Text>
            </View>
          </View>
        </View>
      );
    case "Terminal":
      return (
        <View class="w-full gap-1 overflow-hidden border border-border bg-foreground p-2">
          <Text class="font-mono text-[11px] font-bold text-background">$ nsh test</Text>
          <Text class="font-mono text-[11px] text-background">[OK] 25 passed</Text>
          <View class="flex-row items-center gap-1">
            <Text class="font-mono text-[11px] font-bold text-background">$</Text>
            <Cursor mode="block" />
          </View>
        </View>
      );
    case "PixelMotion":
      return (
        <View class="w-full items-center gap-3">
          <View class="flex-row items-center gap-4">
            <PixelMotion pattern="orbit" size="md" tone="accent" animated={false} decorative />
            <PixelMotion pattern="scan" size="md" animated={false} decorative />
            <PixelMotion pattern="wave" size="md" tone="muted" animated={false} decorative />
          </View>
          <Caption>ORBIT / SCAN / WAVE</Caption>
        </View>
      );
    case "ToggleGroup":
      return (
        <View class="w-full items-center gap-2">
          <ToggleGroup
            type="single"
            variant="segmented"
            defaultValue={["standard"]}
            size="sm"
            showDescription
          >
            <ToggleGroupItem
              value="concise"
              label="Concise"
              description="Collapse tool output and thinking"
            />
            <ToggleGroupItem
              value="standard"
              label="Standard"
              description="Default detail level"
            />
            <ToggleGroupItem
              value="full"
              label="Full"
              description="Show all tool output and thinking"
            />
          </ToggleGroup>
          <Caption>SEGMENTED / SELECTED DESCRIPTION</Caption>
        </View>
      );
    case "RefChip":
      return (
        <View class="w-full items-center gap-2">
          <View class="flex-row items-center gap-2">
            <RefChip kind="file" label="src/auth.ts" range="20-45" />
            <RefChip kind="file" label="src/missing.rs" failed />
          </View>
          <Caption>@PATH / RANGE / FAILED</Caption>
        </View>
      );
    case "AttachmentStrip":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <AttachmentStrip
            items={[
              {
                id: "p1",
                name: "screen.png",
                kind: "image",
                sizeBytes: 5_400_000,
                optimizedBytes: 3_900_000,
                state: "optimized",
              },
              { id: "p2", name: "notes.md", kind: "text", sizeBytes: 18_400, state: "ready" },
            ]}
            maxCount={8}
            maxBytes={20 * 1024 * 1024}
          />
          <Caption>2/8 · OPTIMIZED / READY</Caption>
        </View>
      );
    case "QueueList":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <QueueList
            items={[
              { id: "q1", text: "Update the changelog" },
              { id: "q2", text: "Run the gallery suite" },
            ]}
            onRemove={() => {}}
          />
        </View>
      );
    case "Checklist":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <Checklist
            title="P0 checks"
            items={[
              { id: "c1", label: "Read spec", status: "completed" },
              { id: "c2", label: "Patch composer", status: "inProgress" },
              { id: "c3", label: "Run gallery", status: "pending" },
            ]}
          />
        </View>
      );
    case "DecisionCard":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <DecisionCard
            tone="danger"
            title="Run cargo clean?"
            status="pending"
            preview="$ cargo clean"
            options={[
              { id: "allow", label: "Allow once", kind: "outline" },
              { id: "deny", label: "Deny", kind: "destructive", safe: true },
            ]}
          />
        </View>
      );
    case "QuestionForm":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <QuestionForm
            questions={[
              {
                id: "db",
                title: "Which store?",
                kind: "single",
                options: [
                  { id: "sqlite", label: "SQLite" },
                  { id: "pg", label: "Postgres" },
                ],
              },
            ]}
          />
        </View>
      );
    case "ElapsedTimer":
      return (
        <View class="w-full items-center gap-2">
          <View class="flex-row flex-wrap items-center justify-center gap-3">
            <ElapsedTimer startedAtMs={1000} nowMs={8400} />
            <ElapsedTimer elapsedMs={64_000} />
            <ElapsedTimer elapsedMs={500} compact />
          </View>
          <Caption>7.4s / 1m 04s / COMPACT</Caption>
        </View>
      );
    case "ShimmerLabel":
      return (
        <View class="w-full items-center gap-2">
          <ShimmerLabel label="Compacting" state="running" count="3/7" animated={false} />
          <ShimmerLabel label="Patch applied" state="success" />
          <Caption>ACTIVITY / [OK]</Caption>
        </View>
      );
    case "NoticeBanner":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <NoticeBanner
            tone="warning"
            title="Rate limited"
            body="Retrying in 12s."
            dismissible
            onDismiss={() => {}}
          />
          <NoticeBanner tone="info" title="Context updated" body="Three files were re-read." />
        </View>
      );
    case "ErrorState":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <ErrorState
            code="429"
            tone="rateLimit"
            message="Too many requests. Try again shortly."
            retryLabel="Retry"
          />
        </View>
      );
    case "ReconnectBar":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <ReconnectBar
            state="reconnecting"
            attempt={2}
            maxAttempts={5}
            message="The current turn continues."
            animated={false}
          />
        </View>
      );
    case "SecretField":
      return (
        <View class="w-full gap-2">
          <SecretField label="API KEY" defaultValue="sk_live_demo" status="saved" />
          <Caption>[OK] SAVED / MASKED</Caption>
        </View>
      );
    case "ListPicker":
      return (
        <View class="w-full overflow-hidden">
          <ListPicker
            items={[
              { id: "sol", label: "gpt-6.2-sol", meta: "256k", group: "OpenAI", favorite: true },
              { id: "opus", label: "claude-opus-5-5", meta: "200k", group: "Anthropic" },
              { id: "local", label: "local-mini", disabled: true, disabledReason: "not connected" },
            ]}
            defaultValue="sol"
            favoritesEnabled
          />
        </View>
      );
    case "ReviewFileList":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <ReviewFileList
            title="Changes"
            files={[
              { id: "f1", path: "src/composer.rs", status: "modified", added: 18, removed: 3, current: true },
              { id: "f2", path: "src/legacy.rs", status: "deleted", added: 0, removed: 64 },
            ]}
            defaultReviewed={["f1"]}
          />
        </View>
      );
    case "HintNote":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <HintNote
            title="Rate limit"
            body="Retries slow down."
            options={[
              { id: "ok", label: "Understood", kind: "read" },
              { id: "details", label: "Details", kind: "details", details: "Limits reset every 60s." },
            ]}
          />
          <Caption>1–9 / ENTER / ESC</Caption>
        </View>
      );
    case "PasteChip":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <PasteChip id="2" lines={412} text={"fn main() {\n    run();\n}"} />
          <Caption>PASTED TEXT #2 · 412 LINES</Caption>
        </View>
      );
    case "ImageAttachmentCard":
      return (
        <View class="w-full overflow-hidden">
          <ImageAttachmentCard
            name="shot.png"
            dimensions="1280×800"
            bytes={1_800_000}
            optimizedBytes={420_000}
            status="optimized"
          />
        </View>
      );
    case "DraftChip":
      return (
        <View class="w-full items-center gap-2">
          <DraftChip savedAt="14:02" />
          <Caption>DRAFT SAVED / RESTORE / ×</Caption>
        </View>
      );
    case "StepGroup":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <StepGroup
            summary="Explored 4 files"
            defaultOpen
            maxVisible={2}
            steps={[
              { id: "p1", title: "Read composer.rs", result: "ok", duration: "0.4s", status: "done" },
              { id: "p2", title: "cargo test", result: "ok", duration: "7.1s", status: "done" },
              { id: "p3", title: "cargo clippy", result: "ok", duration: "4.2s", status: "done" },
            ]}
          />
        </View>
      );
    case "KeyValueList":
      return (
        <View class="w-full overflow-hidden">
          <KeyValueList
            dense
            rows={[
              { label: "Input", value: "12.4k" },
              { label: "Output", value: "1.8k" },
              { label: "Cache", value: "72", unit: "%" },
            ]}
          />
        </View>
      );
    case "CommentThread":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <CommentThread
            anchor="src/composer.rs:118"
            comments={[
              {
                id: "c1",
                author: "reviewer",
                time: "2m",
                body: "Keep the draft while waiting.",
              },
            ]}
          />
        </View>
      );
    case "ChangeSummary":
      return (
        <View class="w-full items-center gap-2">
          <ChangeSummary files={3} added={66} removed={12} undoLabel="Undo" />
          <Caption>3 FILES · +66 −12</Caption>
        </View>
      );
    case "FilterBar":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <FilterBar scope="all" status={["unread"]} query="tests" />
          <Caption>ALL / UNREAD / QUERY</Caption>
        </View>
      );
    case "ViewToolbar":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <ViewToolbar
            query="scroll"
            filters={[{ id: "tools", label: "Tool calls" }]}
            matchCount={4}
            currentIndex={1}
            showAll
          />
          <Caption>FIND / FILTER / SHOW ALL</Caption>
        </View>
      );
    case "FindBar":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <FindBar query="pytest" matchCount={7} currentIndex={2} />
          <Caption>2 / 7 · n / p · ESC</Caption>
        </View>
      );
    case "AnchorRail":
      return (
        <View class="relative h-20 w-full items-center justify-center border border-border bg-card">
          <Text class="font-mono text-[11px] text-muted-foreground">TRANSCRIPT</Text>
          <AnchorRail
            items={[
              { id: "a1", label: "First", status: "completed" },
              { id: "a2", label: "Second", status: "failed" },
              { id: "a3", label: "Third", status: "completed", current: true },
            ]}
          />
        </View>
      );
    case "SettingsList":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <SettingsList
            rows={[
              {
                id: "theme",
                label: "Appearance",
                control: {
                  kind: "segmented",
                  value: "system",
                  options: [
                    { value: "system", label: "System" },
                    { value: "dark", label: "Dark" },
                  ],
                },
              },
              {
                id: "notify",
                label: "Notifications",
                control: { kind: "switch", checked: true },
              },
            ]}
          />
        </View>
      );
    case "ThemeSwatches":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <ThemeSwatches
            themes={[
              { id: "ascii", name: "ASCII", palette: "asciiLight" },
              { id: "mono", name: "Monochrome", palette: "monochromeLight" },
              { id: "auto", name: "Auto", palette: "auto" },
            ]}
            value="ascii"
          />
        </View>
      );
    case "PermissionCard":
      return (
        <View class="w-full gap-1 overflow-hidden">
          <PermissionCard status="notAsked" />
        </View>
      );
    case "CommandMeta":
      return (
        <View class="w-full overflow-hidden">
          <CommandMeta
            description="Run tests"
            command="cargo test"
            cwd="~/code/nsh-glyph"
            duration="1m 04s"
            status="running"
          />
        </View>
      );
    case "HistorySearchPopover":
      return (
        <View class="w-full gap-1.5">
          <View class="h-7 w-full flex-row items-center gap-1.5 border border-input bg-card px-2">
            <Text class="font-mono text-[11px] text-muted-foreground">/ Search history...</Text>
            <View class="flex-1" />
            <Text class="font-mono text-[10px] font-bold tabular-nums text-muted-foreground">
              1/3
            </Text>
          </View>
          <Text class="font-mono text-[11px] font-bold text-foreground">› cargo test</Text>
          <Text class="font-mono text-[11px] text-muted-foreground">  cargo fmt</Text>
          <Caption>ENTER FILLS / ESC RESTORES</Caption>
        </View>
      );
    case "VoiceButton":
      return (
        <View class="w-full gap-2">
          <VoiceButton
            status="recording"
            elapsedMs={7000}
            levels={[0.3, 0.7, 0.4, 0.9, 0.5, 0.8, 0.35, 0.65]}
          />
          <Caption>SIMULATED / NO MICROPHONE</Caption>
        </View>
      );
    case "ChecksList":
      return (
        <View class="w-full overflow-hidden">
          <ChecksList
            checks={[
              { id: "fmt", name: "fmt", status: "passed", duration: "0.4s" },
              {
                id: "test",
                name: "test",
                status: "failed",
                duration: "7.1s",
                reason: "2 tests failed",
                log: ["assertion failed", "  left: 2", " right: 3"],
              },
            ]}
            maxLogLines={2}
          />
        </View>
      );
    case "LayoutSwitcher":
      return (
        <View class="w-full">
          <LayoutSwitcher layout="split" bottomPanel />
        </View>
      );
    case "ShortcutRecorder":
      return (
        <View class="w-full">
          <ShortcutRecorder
            id="preview"
            action="Command palette"
            combo="Mod+K"
            platform="mac"
          />
        </View>
      );
    case "DensitySwitch":
      return (
        <View class="w-full">
          <DensitySwitch density="cozy" fontSize={14} />
        </View>
      );
    case "BrowserBar":
      return (
        <View class="w-full">
          <BrowserBar
            defaultUrl="http://localhost:4173/"
            annotationAvailable
            showNavigation={false}
          />
        </View>
      );
    case "AnnotatedScreenshot":
      return (
        <View class="w-full overflow-hidden">
          <AnnotatedScreenshot
            src={siteIcon}
            name="gallery-icon.png"
            defaultAnnotations={[
              { id: "p1", x: 0.5, y: 0.4, text: "Primary action" },
            ]}
          />
        </View>
      );
    default:
      return <Caption>{props.name}</Caption>;
  }
}

export function ComponentPreview(props: { item: CatalogEntry; index: number }) {
  const number = String(props.index + 1).padStart(3, "0");
  return (
    <View
      class="relative h-[176px] flex-none overflow-hidden border-b border-border bg-muted/40"
      disabled
      accessibilityElementsHidden
    >
      <View class="pointer-events-none absolute inset-0 overflow-hidden">
        <Text
          class="absolute -right-2 -top-5 font-display text-[82px] font-bold leading-none text-foreground"
          style={{ opacity: 0.075 }}
        >
          {FAMILY_GLYPH[props.item.family]}
        </Text>
        <View class="absolute inset-0 px-3.5 py-2.5">
          <Text
            class="font-mono text-[10px] leading-[17px] tracking-[0.08em] text-muted-foreground"
            style={{ opacity: 0.24 }}
          >
            {FAMILY_BACKDROP[props.item.family]}
          </Text>
        </View>
      </View>

      <View class="pointer-events-none absolute left-3.5 top-2.5 flex-row items-center gap-2">
        <View class="h-1.5 w-1.5 bg-primary" />
        <Text class="font-mono text-[11px] font-bold tracking-[0.18em] text-muted-foreground">
          {`SPECIMEN ${number}`}
        </Text>
      </View>

      <View class="pointer-events-none absolute inset-x-4 bottom-3 top-8 items-center justify-center">
        <View class="relative h-[112px] w-[216px] items-center justify-center overflow-hidden border border-border bg-background px-2.5">
          <View class="absolute left-0 top-0 h-2 w-2 border-l border-t border-primary" />
          <View class="absolute bottom-0 right-0 h-2 w-2 border-b border-r border-primary" />
          <PreviewBody name={props.item.name} />
        </View>
      </View>
    </View>
  );
}

/** A terminal-idiom specimen: the live component flows in the Cell grid
 *  instead of being cropped into the fixed desktop preview box. */
export function ComponentPreviewTerminal(props: { item: CatalogEntry; index: number }) {
  const number = String(props.index + 1).padStart(3, "0");
  return (
    <View class="w-full gap-1.5 border-b border-border bg-muted/40 px-2 py-1.5">
      <View class="flex-row items-center gap-1.5">
        <View class="h-1.5 w-1.5 bg-primary" />
        <Text class="font-mono text-[11px] font-bold tracking-[0.18em] text-muted-foreground">
          {`TUI SPECIMEN ${number}`}
        </Text>
      </View>
      <View class="pointer-events-none w-full items-start justify-center overflow-hidden border border-border bg-background p-2">
        <PreviewBody name={props.item.name} />
      </View>
    </View>
  );
}
