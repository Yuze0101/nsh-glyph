const examples: Record<string, string> = {
  AsciiRule: `import { AsciiRule } from "nsh-glyph";

<AsciiRule label="Section" stretch />
<AsciiRule label="Fixed" length={18} />`,
  PixelGrid: `import { PixelGrid } from "nsh-glyph";

<PixelGrid columns={24} rows={4} glyph="." />`,
  DotMatrix: `import { DotMatrix } from "nsh-glyph";

<DotMatrix
  columns={48}
  rows={16}
  values={depth}
  mode="braille"
  tone="accent"
/>`,
  DotDigits: `import { DotDigits } from "nsh-glyph";

<DotDigits value="98.4%" style="led" tone="accent" size="md" />
<DotDigits value="12:48" style="braille" size="lg" />`,
  PixelMotion: `import { PixelMotion } from "nsh-glyph";

<PixelMotion pattern="orbit" size="md" tone="accent" />
<PixelMotion pattern="dither" size="sm" tone="default" />`,
  DitherSurface: `import { DitherSurface } from "nsh-glyph";

<DitherSurface pattern="dots" tone="accent">
  <Text>Build summary</Text>
</DitherSurface>`,
  Cursor: `import { Cursor } from "nsh-glyph";

<Cursor mode="block" blink />`,
  PixelIcon: `import { PixelIcon } from "nsh-glyph";

<PixelIcon name="terminal" size="lg" tone="primary" />`,
  FileIcon: `import { FileIcon } from "nsh-glyph";

<FileIcon path="src/main.rs" size="sm" tone="muted" />
<FileIcon path="src" directory size="sm" tone="primary" />`,
  Button: `import { Button } from "nsh-glyph";

<Button
  label="Run audit"
  variant="ascii"
  onPress={runAudit}
/>

<Button
  label="Copy path"
  variant="outline"
  copyValue="src/components/workspace"
/>

<Button label="Connect to production workspace" truncate class="w-44" />`,

  Stat: `import { Stat, StatGroup } from "nsh-glyph";

<StatGroup>
  <Stat label="Build" value="42" unit="s" note="last run" />
  <Stat label="Files" value="128" tone="accent" />
</StatGroup>`,
  RefreshIndicator: `import { RefreshIndicator } from "nsh-glyph";

<RefreshIndicator refreshing={saving()} label="Syncing" />`,
  CollapsingHeader: `import { CollapsingHeader, CollapsingHeaderBar, CollapsingHeaderTitle } from "nsh-glyph";

<CollapsingHeader collapsed={collapsed()}>
  <CollapsingHeaderBar>
    <CollapsingHeaderTitle text="Recent" />
  </CollapsingHeaderBar>
</CollapsingHeader>`,
  ImageViewer: `import { ImageViewer } from "nsh-glyph";

<ImageViewer
  open={viewer()}
  src="asset:/cover.png"
  alt="Cover"
  onClose={() => viewer.set(false)}
/>`,
  Trace: `import { Trace, TraceIcon, TraceLine, TraceTitle } from "nsh-glyph";

<Trace>
  <TraceLine status="running">
    <TraceIcon>...</TraceIcon>
    <TraceTitle text="Reading the log" />
  </TraceLine>
</Trace>`,
  CodeBlock: `import { CodeBlock, CodeBlockContent, CodeBlockHeader, CodeBlockTitle } from "nsh-glyph";

<CodeBlock>
  <CodeBlockHeader>
    <CodeBlockTitle title="main.rs" />
  </CodeBlockHeader>
  <CodeBlockContent code={"fn main() {\n    run();\n}"} language="rust" lineNumbers />
</CodeBlock>

<CodeBlock>
  <CodeBlockContent code={longLine()} language="typescript" wrap={false} />
</CodeBlock>`,
  ButtonGroup: `import { Button, ButtonGroup } from "nsh-glyph";

<ButtonGroup accessibilityLabel="Document actions">
  <Button label="Back" variant="outline" size="sm" />
  <Button label="Save" variant="outline" size="sm" />
  <Button label="Run" variant="outline" size="sm" />
</ButtonGroup>`,
  Toggle: `import { Toggle } from "nsh-glyph";

<Toggle
  icon="bookmark"
  label="Bookmark"
  variant="outline"
  size="sm"
  pressed={saved()}
  onPressedChange={(event) => saved.set(event.pressed)}
/>`,
  DragDrop: `import { DragDrop } from "nsh-glyph";

<DragDrop value={{ kind: "signal", id: "sig-a" }} preview="SIG-A">
  <Text>SIG-A</Text>
</DragDrop>

<DragDrop accept="signal" label="Route A" onDrop={(event) => route(event.value)}>
  <Text>2 signals routed</Text>
</DragDrop>`,
  SortableList: `import { SortableList } from "nsh-glyph";

<SortableList
  items={items()}
  onReorder={(event) => {
    const byId = new Map(items().map((item) => [item.id, item]));
    items.set(event.order.map((id) => byId.get(id)!));
  }}
/>`,
  ToggleGroup: `import { ToggleGroup, ToggleGroupItem } from "nsh-glyph";

<ToggleGroup
  type="multiple"
  variant="outline"
  size="sm"
  value={selected()}
  onValueChange={(event) => selected.set(event.value)}
>
  <ToggleGroupItem value="grid" icon="grid-2x2-2" label="Grid" />
  <ToggleGroupItem value="ascii" icon="terminal" label="ASCII" />
</ToggleGroup>

<ToggleGroup type="single" variant="segmented" showDescription>
  <ToggleGroupItem value="concise" label="Concise" description="Collapse tool output" />
  <ToggleGroupItem value="standard" label="Standard" description="Default detail level" />
  <ToggleGroupItem value="full" label="Full" description="Show all tool output" />
</ToggleGroup>`,
  Alert: `import { Alert, AlertAction, AlertDescription, AlertTitle, Button } from "nsh-glyph";

<Alert title="Build failed" tone="danger">
  <AlertTitle title="Unable to process the build" />
  <AlertDescription description="Retry after the missing module is restored." />
  <AlertAction accessibilityLabel="Build actions">
    <Button label="Retry" size="sm" />
  </AlertAction>
</Alert>`,
  AspectRatio: `import { AspectRatio } from "nsh-glyph";

<AspectRatio ratio={16 / 9}>
  <View class="h-full w-full" />
</AspectRatio>`,
  Avatar: `import { Avatar, AvatarBadge, AvatarGroup, AvatarGroupCount } from "nsh-glyph";

<Avatar src={avatarUrl} alt="Ada Lovelace" fallback="Al" size="lg" />
<Avatar fallback="Cn">
  <AvatarBadge />
</Avatar>
<AvatarGroup accessibilityLabel="Project members">
  <Avatar fallback="Cl" alt="Clara Lee" />
  <Avatar fallback="Ay" alt="Avery Yang" />
  <AvatarGroupCount count="+3" />
</AvatarGroup>`,
  Badge: `import { Badge } from "nsh-glyph";

<Badge label="stable" />
<Badge label="verified" variant="secondary" icon="check" />`,
  Breadcrumb: `import { Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage } from "nsh-glyph";

<Breadcrumb>
  <BreadcrumbList>
    <BreadcrumbItem><BreadcrumbLink label="docs" href="#docs" /></BreadcrumbItem>
    <BreadcrumbItem><BreadcrumbPage label="badge" /></BreadcrumbItem>
  </BreadcrumbList>
</Breadcrumb>`,
  Card: `import {
  Button,
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
} from "nsh-glyph";

<Card>
  <CardHeader>
    <CardTitle text="Build 042" />
    <CardDescription text="Web bundle verification state." />
  </CardHeader>
  <CardContent>
    <Text>One renderer for every supported platform.</Text>
  </CardContent>
  <CardFooter>
    <Button label="Open log" variant="outline" size="sm" />
  </CardFooter>
</Card>`,
  Empty: `import {
  Button,
  Empty,
  EmptyContent,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "nsh-glyph";

<Empty>
  <EmptyHeader>
    <EmptyMedia variant="icon" icon="folder" />
    <EmptyTitle title="No projects yet" />
    <EmptyDescription description="Create your first project to get started." />
  </EmptyHeader>
  <EmptyContent>
    <Button label="Create project" size="sm" />
  </EmptyContent>
</Empty>`,
  Item: `import { Badge, Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemTitle } from "nsh-glyph";

<ItemGroup>
  <Item
    variant="card"
    density="compact"
    pressable
    selected
    accessibilityLabel="Core runtime, selected"
  >
    <ItemContent>
      <ItemTitle text="core runtime" />
      <ItemDescription text="native adapters" />
    </ItemContent>
    <ItemActions><Badge label="Default" /></ItemActions>
  </Item>
</ItemGroup>`,
  Kbd: `import { Kbd, KbdGroup } from "nsh-glyph";

<KbdGroup>
  <Kbd label="CMD" />
  <Kbd label="K" />
</KbdGroup>`,
  Label: `import { Input, Label } from "nsh-glyph";

<Label label="Project name" required />
<Input defaultValue="nsh-glyph" accessibilityLabel="Project name" />`,
  Pagination: `import { Pagination } from "nsh-glyph";

<Pagination
  page={page()}
  totalPages={12}
  onChange={(event) => page.set(event.page)}
/>`,
  Progress: `import { Progress } from "nsh-glyph";

<Progress value={64} accessibilityLabel="Build progress" />
<Progress indeterminate accessibilityLabel="Connecting" />
<Progress
  used={12.4}
  limit={20}
  formatValue="\${value}"
  accessibilityLabel="Monthly budget"
/>`,
  AsciiMeter: `import { AsciiMeter } from "nsh-glyph";

<AsciiMeter value={64} width={24} accessibilityLabel="Build progress" />`,
  Separator: `import { Separator } from "nsh-glyph";

<Separator />`,
  Skeleton: `import { Skeleton } from "nsh-glyph";

<Skeleton class="h-4 w-full" />`,
  Spinner: `import { Spinner } from "nsh-glyph";

<Spinner label="syncing" />
<Spinner accessibilityLabel="Background sync in progress" />`,
  Table: `import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "nsh-glyph";

<Table accessibilityLabel="Builds">
  <TableHeader>
    <TableRow><TableHead text="ID" /><TableHead text="State" /></TableRow>
  </TableHeader>
  <TableBody>
    <TableRow><TableCell text="001" /><TableCell text="ready" /></TableRow>
  </TableBody>
  <TableCaption><Text>UPDATED 12:04</Text></TableCaption>
</Table>`,
  StatusLine: `import { StatusLine } from "nsh-glyph";

<StatusLine label="Engine" value="Ready" tone="success" />`,
  Checkbox: `import { Checkbox } from "nsh-glyph";

<Checkbox
  label="Compile components"
  checked={enabled()}
  onCheckedChange={(event) => enabled.set(event.checked)}
/>`,
  Field: `import { Field, Input } from "nsh-glyph";

<Field label="Summary" description="A short release note." required>
  <Input placeholder="What changed?" />
</Field>`,
  Input: `import { Input } from "nsh-glyph";

<Input
  value={command()}
  invalid={!command().trim()}
  placeholder="Enter a command"
  onChange={(event) => command.set(event.value)}
/>`,
  InputGroup: `import {
  InputGroup,
  InputGroupAddon,
  InputGroupInput,
  InputGroupText,
  PixelIcon,
} from "nsh-glyph";

<InputGroup>
  <InputGroupAddon>
    <PixelIcon name="search" size="sm" tone="muted" />
  </InputGroupAddon>
  <InputGroupInput placeholder="Search..." accessibilityLabel="Search components" />
  <InputGroupAddon align="inlineEnd">
    <InputGroupText label="12 results" />
  </InputGroupAddon>
</InputGroup>`,
  InputOtp: `import { InputOtp } from "nsh-glyph";

<InputOtp length={6} groups={3} compact accessibilityLabel="Recovery code" />`,
  NativeSelect: `import { NativeSelect } from "nsh-glyph";

<NativeSelect
  value={target()}
  options={[{ value: "core", title: "core" }, { value: "forms", title: "forms" }]}
  onChange={(event) => target.set(event.value)}
/>`,
  RadioGroup: `import { Radio, RadioGroup } from "nsh-glyph";

<RadioGroup value={mode()} onValueChange={(event) => mode.set(event.value)}>
  <Radio value="pixel" label="Pixel terminal" />
  <Radio value="paper" label="Printed system" />
</RadioGroup>`,
  Slider: `import { Slider } from "nsh-glyph";

<Slider value={density()} min={0} max={100} accessibilityLabel="Density" onChange={(event) => density.set(Number(event.value))} />

<Slider
  value={effort()}
  min={0}
  max={6}
  step={1}
  stepLabels={["AUTO", "LIGHT", "MEDIUM", "HIGH", "EXTRA HIGH", "MAX", "ULTRA"]}
  accessibilityLabel="Reasoning effort"
  onChange={(event) => effort.set(Number(event.value))}
/>`,
  Switch: `import { Switch } from "nsh-glyph";

<Switch label="Cursor blink" checked={blink()} onCheckedChange={(event) => blink.set(event.checked)} />`,
  Textarea: `import { Composer, Textarea } from "nsh-glyph";

<Textarea
  value={notes()}
  placeholder="Add implementation notes"
  submitBehavior="submit"
  autoCorrect={false}
  onChange={(event) => notes.set(event.value)}
  onSubmit={(event) => submit(event.value)}
/>

<Composer
  value={draft()}
  running={running()}
  onChange={(event) => draft.set(event.value)}
  onSubmit={(event) => send(event.value)}
  onStop={stop}
/>`,
  NumberInput: `import { NumberInput } from "nsh-glyph";

<NumberInput
  value={count()}
  min={0}
  max={99}
  step={1}
  accessibilityLabel="Build count"
  onChange={(event) => count.set(event.value)}
/>`,
  DatePicker: `import { DatePicker } from "nsh-glyph";

<DatePicker
  label="Release"
  defaultValue="2026-12-12"
  cleanable
  presets={[{ label: "Today", value: "2026-12-12" }]}
  onChange={(event) => release.set(event.value)}
/>`,
  TimeField: `import { TimeField } from "nsh-glyph";

<TimeField
  label="Start"
  defaultValue="09:30"
  precision="minute"
  hourCycle="h23"
  onChange={(event) => start.set(event.value)}
/>`,
  ColorPicker: `import { ColorPicker } from "nsh-glyph";

<ColorPicker
  label="Accent"
  format="hex"
  defaultValue="#b4f83d"
  onChange={(event) => accent.set(event.value)}
/>`,
  Accordion: `import { Accordion, AccordionContent, AccordionItem, AccordionTrigger } from "nsh-glyph";

<Accordion defaultValue={["build"]}>
  <AccordionItem value="build">
    <AccordionTrigger label="Build pipeline" />
    <AccordionContent>cargo test -> nsh test</AccordionContent>
  </AccordionItem>
</Accordion>`,
  Calendar: `import { Calendar } from "nsh-glyph";

<Calendar mode="single" defaultSelected="2026-12-12" />`,
  Carousel: `import { Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious } from "nsh-glyph";

<Carousel accessibilityLabel="Release notes">
  <CarouselContent>
    <CarouselItem><Text>Foundations</Text></CarouselItem>
    <CarouselItem><Text>Overlays</Text></CarouselItem>
  </CarouselContent>
  <CarouselPrevious /><CarouselNext />
</Carousel>`,
  Collapsible: `import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "nsh-glyph";

<Collapsible defaultOpen>
  <CollapsibleTrigger label="Keyboard map" />
  <CollapsibleContent>CTRL+K</CollapsibleContent>
</Collapsible>`,
  NavStack: `import { View } from "nsh";
import { NavPage, NavStack, TitleBar } from "nsh-glyph";

<View class="h-[480px]">
  <NavStack state={navigation} class="h-full w-full">
    {(route) => <NavPage header={<TitleBar title={route} />}>{route}</NavPage>}
  </NavStack>
</View>`,
  NavPage: `import { View } from "nsh";
import { NavPage, NavStack, TitleBar } from "nsh-glyph";

<View class="h-[480px]">
  <NavStack state={navigation} class="h-full w-full">
    {() => (
      <NavPage
        header={<TitleBar title="Settings" status="Active" />}
        onDismiss={() => record("dismiss")}
        onBackPress={() => record("back")}
      >
        Page content
      </NavPage>
    )}
  </NavStack>
</View>`,
  Tabs: `import { Tabs, TabsContent, TabsList, TabsTrigger } from "nsh-glyph";

<Tabs defaultValue="tokens">
  <TabsList accessibilityLabel="Sections" maxVisible={6} addable maxTabs={12}>
    <TabsTrigger value="tokens" label="Tokens" closable unread />
    <TabsTrigger value="usage" label="Usage" closable />
  </TabsList>
  <TabsContent value="tokens">Semantic color tokens.</TabsContent>
  <TabsContent value="usage">Install and compose.</TabsContent>
</Tabs>`,
  Stepper: `import { Stepper } from "nsh-glyph";

<Stepper steps={["Plan", "Build", "Verify", "Ship"]} current={2} />`,
  Toolbar: `import { Button, Toolbar, ToolbarGroup, ToolbarSeparator } from "nsh-glyph";

<Toolbar accessibilityLabel="Document actions">
  <ToolbarGroup accessibilityLabel="History"><Button label="Back" size="sm" /></ToolbarGroup>
  <ToolbarSeparator />
  <ToolbarGroup accessibilityLabel="Document"><Button label="Save" size="sm" /></ToolbarGroup>
</Toolbar>`,
  TitleBar: `import { Button, TitleBar } from "nsh-glyph";

<TitleBar
  title="Workspace"
  status="Ready"
  trailing={<Button label="Save" size="sm" variant="outline" />}
/>`,
  Resizable: `import { Text } from "nsh";
import { ResizablePanel, ResizablePanelGroup } from "nsh-glyph";

<ResizablePanelGroup
  orientation="horizontal"
  withHandle
  step={20}
  resetOnDoubleClick
  handleAccessibilityLabel="Resize panels"
  renderHandle={(context) => (
    <Text>
      {context.dragging
        ? "⟨ " + Math.round(context.sizes[context.index + 1] ?? 0) + "px ⟩"
        : "···"}
    </Text>
  )}
>
  <ResizablePanel size={220} minSize={140} maxSize={420}><View /></ResizablePanel>
  <ResizablePanel size={260} minSize={160}><View /></ResizablePanel>
</ResizablePanelGroup>`,
  ScrollArea: `import { ScrollArea } from "nsh-glyph";

<ScrollArea class="h-[220px]">
  <View>Scrollable content</View>
</ScrollArea>`,
  Sidebar: `import { Sidebar, SidebarContent, SidebarMenu, SidebarMenuButton, SidebarMenuItem } from "nsh-glyph";

<Sidebar>
  <SidebarContent>
    <SidebarMenu>
      <SidebarMenuItem><SidebarMenuButton label="Overview" selected /></SidebarMenuItem>
    </SidebarMenu>
  </SidebarContent>
</Sidebar>`,
  Scrollbar: `import { Scrollbar } from "nsh-glyph";

<Scrollbar scroll={scrollRef} orientation="vertical" mode="hover" />`,
  SplitView: `import { signal, View } from "nsh";
import { type ColumnVisibility, createNavStack } from "nsh/base";
import { NavPage, NavStack, SplitView } from "nsh-glyph";

const visibility = signal<ColumnVisibility>("automatic");
const sidebarNav = createNavStack(["Mailboxes"]);
const contentNav = createNavStack(["Messages"]);
const detailNav = createNavStack(["Message"]);

<View class="h-[480px]">
  <SplitView
    columnVisibility={visibility()}
    onColumnVisibilityChange={({ columnVisibility }) => visibility.set(columnVisibility)}
    sidebar={<NavStack state={sidebarNav} children={(route) => <NavPage>{route}</NavPage>} />}
    content={<NavStack state={contentNav} children={(route) => <NavPage>{route}</NavPage>} />}
    detail={<NavStack state={detailNav} children={(route) => <NavPage>{route}</NavPage>} />}
  />
</View>`,
  NavigationMenu: `import { NavigationMenu } from "nsh-glyph";

<NavigationMenu
  open={open()}
  onOpenChange={(event) => open.set(event.open)}
  items={[{ label: "Components", items: [{ value: "forms", title: "Forms" }] }]}
/>`,
  Dialog: `import { Button, Dialog, DialogBody, DialogContent, DialogFooter, DialogHeader, DialogTitle } from "nsh-glyph";

<Dialog trigger={<Button label="Open dialog" />}>
  <DialogContent>
    <DialogHeader><DialogTitle text="Build settings" /></DialogHeader>
    <DialogBody size="md" gutter accessibilityLabel="Build details">
      Long content scrolls here.
    </DialogBody>
    <DialogFooter><Button label="Save" size="sm" /></DialogFooter>
  </DialogContent>
</Dialog>`,
  AlertDialog: `import { AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogTitle, Button } from "nsh-glyph";

<AlertDialog trigger={<Button label="Delete build" variant="destructive" />}>
  <AlertDialogContent>
    <AlertDialogTitle text="Delete this build?" />
    <AlertDialogCancel label="Cancel" />
    <AlertDialogAction label="Delete" variant="destructive" />
  </AlertDialogContent>
</AlertDialog>`,
  Sheet: `import { Button, Sheet, SheetContent, SheetHeader, SheetTitle } from "nsh-glyph";

<Sheet trigger={<Button label="Open sheet" />}>
  <SheetContent side="right">
    <SheetHeader><SheetTitle text="Inspector" /></SheetHeader>
  </SheetContent>
</Sheet>`,
  Drawer: `import { Button, Drawer, DrawerContent, DrawerHeader, DrawerTitle } from "nsh-glyph";

<Drawer trigger={<Button label="Open drawer" />}>
  <DrawerContent direction="bottom">
    <DrawerHeader><DrawerTitle text="Console" /></DrawerHeader>
  </DrawerContent>
</Drawer>`,
  Popover: `import { Button, Popover, PopoverContent, PopoverTitle } from "nsh-glyph";

<Popover trigger={<Button label="Open popover" />}>
  <PopoverContent><PopoverTitle text="Build status" /></PopoverContent>
</Popover>`,
  Tooltip: `import { Button, Tooltip, TooltipContent } from "nsh-glyph";

<Tooltip trigger={<Button label="Hint" variant="ghost" />}>
  <TooltipContent text="Runs the current task" />
</Tooltip>`,
  HoverCard: `import { Button, HoverCard, HoverCardContent, HoverCardTitle } from "nsh-glyph";

<HoverCard trigger={<Button label="Preview" variant="ghost" />}>
  <HoverCardContent><HoverCardTitle text="Runtime details" /></HoverCardContent>
</HoverCard>`,
  Toast: `import { Toaster, showToast } from "nsh-glyph";

// Once, at the page root:
<Toaster position="bottomRight" visibleToasts={3} />

// From anywhere:
const id = showToast("Build complete", "The bundle is ready.", "success");
showToast("Update available", "Restart to apply.", "warning", 0, "Restart", restart);`,
  DropdownMenu: `import { Button, DropdownMenu, DropdownMenuItem, DropdownMenuLabel } from "nsh-glyph";

<DropdownMenu trigger={<Button label="Actions" size="sm" />}>
  <DropdownMenuLabel label="Build" />
  <DropdownMenuItem label="Run" shortcut="Ctrl+R" />
  <DropdownMenuItem label="Open log" />
</DropdownMenu>`,
  ContextMenu: `import { ContextMenu, ContextMenuItem, ContextMenuTrigger } from "nsh-glyph";

<ContextMenu trigger={<ContextMenuTrigger label="Right click" />}>
  <ContextMenuItem label="Copy" shortcut="Ctrl+C" />
  <ContextMenuItem label="Inspect" />
</ContextMenu>`,
  Menubar: `import { Menubar, MenubarItem, MenubarMenu } from "nsh-glyph";

<Menubar accessibilityLabel="Application menu">
  <MenubarMenu label="File" onOpenChange={(event) => open.set(event.open)}>
    <MenubarItem label="Open" />
  </MenubarMenu>
</Menubar>`,
  ApplicationMenuBar: `import { ApplicationMenuBar } from "nsh-glyph";

<ApplicationMenuBar titleClass="px-3" itemClass="px-2" />`,
  Select: `import { Select } from "nsh-glyph";

<Select
  items={[{ value: "core", title: "core" }, { value: "forms", title: "forms" }]}
  value={family()}
  accessibilityLabel="Component family"
  onValueChange={(event) => family.set(event.value ?? "")}
/>`,
  Combobox: `import {
  Combobox,
  ComboboxChips,
  ComboboxContent,
  ComboboxItem,
  ComboboxTrigger,
} from "nsh-glyph";

<Combobox multiple accessibilityLabel="Component families">
  <ComboboxChips />
  <ComboboxTrigger />
  <ComboboxContent>
    <ComboboxItem value="core" title="Core" />
    <ComboboxItem value="forms" title="Forms" />
  </ComboboxContent>
</Combobox>`,
  ComboboxChips: `import { ComboboxChips } from "nsh-glyph";

<ComboboxChips />`,
  ComboboxChip: `import { ComboboxChip } from "nsh-glyph";

<ComboboxChip value="core" />`,
  ComboboxContent: `import { ComboboxContent } from "nsh-glyph";

<ComboboxContent>
  <ComboboxItem value="core" title="Core" />
</ComboboxContent>`,
  ComboboxItem: `import { ComboboxItem } from "nsh-glyph";

<ComboboxItem value="core" title="Core" />`,
  ComboboxTrigger: `import { ComboboxTrigger } from "nsh-glyph";

<ComboboxTrigger />`,
  ComboboxGroup: `import { ComboboxGroup } from "nsh-glyph";

<ComboboxGroup label="Basics">
  <ComboboxLabel label="Basics" />
  <ComboboxItem value="badge" title="Badge" />
</ComboboxGroup>`,
  ComboboxLabel: `import { ComboboxLabel } from "nsh-glyph";

<ComboboxLabel label="Basics" />`,
  ComboboxEmpty: `import { ComboboxEmpty } from "nsh-glyph";

<ComboboxEmpty label="No matching item" />`,
  ComboboxOption: `import { ComboboxOption } from "nsh-glyph";

<ComboboxContent renderItem={(item) => <ComboboxOption item={item} />} />`,
  ComboboxGroupLabel: `import { ComboboxGroupLabel } from "nsh-glyph";

<ComboboxContent renderGroup={(group) => <ComboboxGroupLabel group={group} />} />`,
  Command: `import { Command } from "nsh-glyph";

<Command
  items={[
    { id: "run", label: "Run build", group: "Build", shortcut: "mod+r" },
    { id: "docs", label: "Open docs", group: "Reference" },
  ]}
  placeholder="Search commands..."
  onSelect={(event) => runCommand(event.id)}
/>`,
  CommandRow: `import { CommandRow } from "nsh-glyph";

<Command renderItem={(entry) => <CommandRow entry={entry} />} />`,
  CommandHeading: `import { CommandHeading } from "nsh-glyph";

<Command renderGroup={(group) => <CommandHeading group={group} />} />`,
  CommandEmpty: `import { CommandEmpty } from "nsh-glyph";

<Command empty={<CommandEmpty label="No command matches." />} />`,
  CommandShortcut: `import { CommandShortcut } from "nsh-glyph";

<CommandShortcut keys="mod+r" />`,
  CommandSeparator: `import { CommandSeparator } from "nsh-glyph";

<CommandSeparator />`,
  MenuButton: `import { MenuButton } from "nsh-glyph";

<MenuButton
  label="Actions"
  accessibilityLabel="Document actions"
  items={[
    { id: "open", label: "Open" },
    { id: "save", label: "Save" },
  ]}
  onSelect={(event) => runCommand(event.id)}
/>`,
  Submenu: `import { DropdownMenu, DropdownMenuTrigger, DropdownMenuItem, Submenu } from "nsh-glyph";

<DropdownMenu class="w-fit" trigger={<DropdownMenuTrigger label="Export" />}>
  <Submenu label="Export as">
    <DropdownMenuItem label="JSON" />
    <DropdownMenuItem label="CSV" />
  </Submenu>
</DropdownMenu>`,
  EmojiPicker: `import { EmojiPicker } from "nsh-glyph";

<EmojiPicker
  accessibilityLabel="Choose an emoji"
  placeholder="Search emoji"
  recent={["🎉", "🚀", "👀"]}
  onSelect={(event) => insert(event.emoji)}
/>`,
  Chart: `import { Chart, ChartArea, ChartBar, ChartLine } from "nsh-glyph";

<Chart
  config={[
    { key: "builds", label: "Builds", color: "chart-2" },
    { key: "errors", label: "Errors", color: "destructive" },
  ]}
  data={[
    { builds: 3, errors: 0 },
    { builds: 5, errors: 1 },
    { builds: 8, errors: 0 },
  ]}
  labels={["12:01", "12:02", "12:03"]}
  xScale={{ type: "band" }}
  grid={[0, 4, 8]}
  legend
>
  <ChartArea dataKey="builds" />
  <ChartLine dataKey="builds" dot />
  <ChartBar dataKey="errors" />
</Chart>`,
  Plot: `import { Area, Bar, Grid, Line, Pie, Plot, PlotAxis, RadialGrid, RadialLine, Sankey, Treemap } from "nsh-glyph";

<Plot data={rows} x="day" y="value" accessibilityLabel="Weekly builds">
  <Grid />
  <Area y1="high" y0="low" />
  <Line />
  <PlotAxis />
</Plot>

<Plot data={shares} accessibilityLabel="Coverage by family">
  <Pie value="value" color="name" label="name" innerRadius="48%" />
</Plot>

import { CandlestickChart, FunnelChart, HeatmapChart, RadarChart, WaterfallChart } from "nsh-glyph";

<WaterfallChart rows={profitBridge} accessibilityLabel="Profit bridge" />
<FunnelChart stages={stages} accessibilityLabel="Conversion stage by stage" />
<CandlestickChart rows={candles} accessibilityLabel="Daily candles" />
<HeatmapChart data={activity} x="day" y="slot" value="trades" label="trades" accessibilityLabel="Trading activity" />
<RadarChart data={factors} label="factor" series={[{ key: "portfolio", label: "Portfolio" }]} accessibilityLabel="Factor exposure" />`,
  ChartLegend: `import { ChartLegend } from "nsh-glyph";

<ChartLegend
  config={[
    { key: "builds", label: "Builds", color: "chart-2" },
    { key: "errors", label: "Errors", color: "destructive" },
  ]}
  align="bottom"
/>`,
  ChartTooltip: `import { ChartTooltip } from "nsh-glyph";

<ChartTooltip
  label="12:04"
  items={[
    { name: "Builds", value: 12, color: "chart-2" },
    { name: "Errors", value: 0, color: "destructive" },
  ]}
  indicator="dashed"
/>`,
  DataTable: `import { DataTable } from "nsh-glyph";

<DataTable
  ref={(table) => void table?.fitColumn("coverage")}
  rowSelectable
  cellSelectable
  cellRangeSelectable
  resizableColumns
  movableColumns
  groups={[[{ label: "Package", span: 1 }, { label: "Verification", span: 2 }]]}
  columns={[
    { key: "component", title: "Component", fixed: "left", sortable: true },
    { key: "state", title: "State" },
    { key: "coverage", title: "Coverage", align: "end", grow: 1 },
  ]}
  data={[{ component: "Button", state: "ready", coverage: "100%" }]}
/>`,
  Tree: `import { Tree } from "nsh-glyph";

<Tree
  defaultExpanded={["src"]}
  items={[{ id: "src", label: "src", children: [{ id: "ui", label: "ui" }] }]}
/>`,
  Attachment: `import { Attachment } from "nsh-glyph";

<Attachment name="build.log" meta="18 KB / text/plain" status="ready" />`,
  Bubble: `import { Bubble, BubbleContent } from "nsh-glyph";

<Bubble align="end">
  <BubbleContent text="Compiled and ready." />
</Bubble>`,
  Marker: `import { Marker, MarkerContent, MarkerIcon } from "nsh-glyph";

<Marker>
  <MarkerIcon icon="git-branch" />
  <MarkerContent text="Switched to a new branch" />
</Marker>`,
  Message: `import { Avatar, Message, MessageAvatar, MessageContent, MessageHeader } from "nsh-glyph";

<Message align="start">
  <MessageAvatar><Avatar fallback="Op" alt="Op" /></MessageAvatar>
  <MessageContent>
    <MessageHeader text="operator" />
    The web build is online.
  </MessageContent>
</Message>`,
  MessageScroller: `import { Text } from "nsh";
import { MessageScroller } from "nsh-glyph";

<MessageScroller
  accessibilityLabel="Build chat"
  class="h-[340px]"
  follow={following()}
  threshold={32}
  initialScrollAtEnd
  onFollowChange={(event) => following.set(event.follow)}
  renderJump={(label) => <Text class="font-mono text-xs">{label}</Text>}
>
  Transcript
</MessageScroller>`,
  Direction: `import { Direction } from "nsh-glyph";

<Direction direction="system">Transcript opened.</Direction>`,
  DiffView: `import { DiffView } from "nsh-glyph";

<DiffView
  patch={unifiedPatch}
  language="rust"
  layout="unified"
  maxHeight={220}
  onParseError={(event) => report(event.message)}
/>`,
  Editor: `import { Editor } from "nsh-glyph";

<Editor
  defaultValue={"fn main() {\\n    run();\\n}"}
  language="rust"
  lineNumbers
  softWrap
  accessibilityLabel="Rust editor"
/>`,
  RichEditor: `import { RichEditor } from "nsh-glyph";

<RichEditor content={releaseNotes} placeholder="Write a release note..." />`,
  TextView: `import {
  CodeBlockActions,
  CodeBlockContent,
  CodeBlockCopyButton,
  CodeBlockHeader,
  CodeBlockTitle,
  CodeBlockView,
  TextView,
} from "nsh-glyph";

<TextView
  markdown={"Inline $e^{i\\\\pi}+1=0$\\n\\n\\\\(a^2+b^2=c^2\\\\)\\n\\n\\\\begin{aligned}x &= 1 \\\\\\\\ y &= 2\\\\end{aligned}\\n\\n\`\`\`rust\\nfn main() { run(); }\\n\`\`\`"}
  selectable
  links="report"
  options={{ streaming: true }}
  tableLayout="fit"
  onLinkPress={(event) => openLink(event.url)}
  renderCodeBlock={(block) => (
    <CodeBlockView>
      <CodeBlockHeader>
        <CodeBlockTitle title={block.language ?? "code"} />
        <CodeBlockActions>
          <CodeBlockCopyButton value={block.code} accessibilityLabel="Copy code" />
        </CodeBlockActions>
      </CodeBlockHeader>
      <CodeBlockContent code={block.code} language={block.language} wrap />
    </CodeBlockView>
  )}
/>
<TextView
  markdown={notes()}
  selectable
  class="border border-border bg-card p-3"
/>`,
  DockArea: `import { DockArea } from "nsh-glyph";

<DockArea
  defaultLayout={{ center: { type: "tabs", panels: ["notes", "preview"] } }}
  renderPanel={(panel) => <Text>{panel.id}</Text>}
/>`,
  Terminal: `import { Terminal } from "nsh-glyph";

<Terminal
  scrollback={1000}
  accessibilityLabel="Build terminal"
  ref={(term) => term?.write("$ nsh build\\r\\nREADY\\r\\n")}
/>`,
  Composer: `import { Text } from "nsh";
import { Button, Composer } from "nsh-glyph";

<Composer
  ref={(node) => {
    composerRef = node;
  }}
  value={draft()}
  placeholder="Ask the agent to make a change..."
  fieldTestID="agent-prompt"
  hint="Enter sends / Shift+Enter adds a line"
  ghostSuggestion={suggestion()} // Tab or Right arrow accepts; Enter still sends
  listContinuation // default true: - / 1. / - [ ] continue on Shift+Enter
  running={running()}
  cancelling={cancelling()}
  trailing={
    <Button
      label="Retry"
      variant="outline"
      size="sm"
      onPress={retry}
    />
  }
  footer={
    <Text class="font-mono text-[11px] text-muted-foreground">
      CMD+N NEW · ENTER SEND
    </Text>
  }
  onChange={(event) => draft.set(event.value)}
  onPaste={(event) => {
    for (const file of event.files) attachFile(file);
    for (const uri of event.uris) attachFileUri(uri);
    for (const file of event.tooLarge) showTooLarge(file);
  }}
  pasteMaxSize={20 * 1024 * 1024}
  onSubmit={(event) => send(event.value)}
  onStop={stop}
/>
<Button label="Focus prompt" onPress={() => composerRef?.focus()} />`,
  CodeText: `import { CodeText } from "nsh-glyph";

<CodeText
  text={"fn main() {\\n    run();\\n}"}
  selectable
  maxLines={8}
  tabSize={4}
  accessibilityLabel="Generated code"
/>`,
  ToolCall: `import { ToolCall, ToolCallChanges, ToolCallCommand, ToolCallHeader, ToolCallOutput } from "nsh-glyph";

<ToolCall>
  <ToolCallHeader name="run_command" status="ok" durationMs={1200} exitCode={0} />
  <ToolCallCommand command="cargo test --all-targets" />
  <ToolCallChanges files={changes} maxFiles={8} />
  <ToolCallOutput
    output={output()}
    path="target/test.log"
    eof={eof()}
    loadedBytes={loaded()}
    totalBytes={total()}
    onLoadMore={() => loadNextChunk()}
    onOpenFile={() => openFile("target/test.log")}
  />
</ToolCall>`,
  DialogBody: `import { DialogBody } from "nsh-glyph";

<DialogBody size="md" gutter accessibilityLabel="Scrollable details">
  Long dialog content
</DialogBody>`,
  AlertAction: `import { AlertAction, Button } from "nsh-glyph";

<AlertAction accessibilityLabel="Credential actions">
  <Button label="Connect" size="sm" />
</AlertAction>`,
  ToolCallHeader: `import { ToolCallHeader } from "nsh-glyph";

<ToolCallHeader name="run_command" status="ok" durationMs={1200} exitCode={0} />`,
  ToolCallCommand: `import { ToolCallCommand } from "nsh-glyph";

<ToolCallCommand command="cargo test --all-targets" />`,
  ToolCallChanges: `import { ToolCallChanges } from "nsh-glyph";

<ToolCallChanges files={changes} maxFiles={8} />`,
  ToolCallFile: `import { ToolCallFile } from "nsh-glyph";

<ToolCallFile file={{ path: "src/lib.rs", status: "modified", added: 12, removed: 3 }} />`,
  ToolCallOutput: `import { ToolCallOutput } from "nsh-glyph";

<ToolCallOutput
  output={output()}
  path="target/test.log"
  eof={eof()}
  loadedBytes={loaded()}
  totalBytes={total()}
  onLoadMore={() => loadNextChunk()}
  onOpenFile={() => openFile("target/test.log")}
/>`,
  RefChip: `import { RefChip } from "nsh-glyph";

<RefChip
  kind="file"
  label="src/auth.ts"
  range="20-45"
  onOpen={() => preview()}
  onRemove={() => remove()}
/>`,
  AttachmentStrip: `import { AttachmentStrip } from "nsh-glyph";

<AttachmentStrip
  items={[{ id: "a1", name: "screenshot.png", kind: "image", sizeBytes: 5400000, thumbnail: "data:image/png;base64,..." }]}
  adding={uploading()}
  maxCount={8}
  maxBytes={20 * 1024 * 1024}
  optimizeAboveBytes={4 * 1024 * 1024}
  onAdd={() => pickFiles()}
  onRemove={(event) => drop(event.id)}
/>`,
  QueueList: `import { QueueList } from "nsh-glyph";

<QueueList
  items={queue()}
  onTakeBack={(event) => draft.set(event.text)}
  onRemove={(event) => removeQueued(event.id)}
  onReorder={(event) => reorderQueue(event.order)}
/>`,
  Checklist: `import { Checklist } from "nsh-glyph";

<Checklist
  title="Release checklist"
  items={tasks()}
  onCheckedChange={(event) => toggleTask(event.id, event.completed)}
/>`,
  DecisionCard: `import { DecisionCard } from "nsh-glyph";

<DecisionCard
  tone="danger"
  title="Run cargo clean?"
  body="This removes build artifacts in the workspace."
  preview="cargo clean"
  options={options}
  showNote
  onDecide={(event) => submitDecision(event.option, event.note)}
/>`,
  QuestionForm: `import { QuestionForm } from "nsh-glyph";

<QuestionForm
  questions={questions}
  onSubmit={(event) => submitAnswers(event.answers)}
  onCancel={() => cancel()}
/>`,
  ElapsedTimer: `import { ElapsedTimer } from "nsh-glyph";

<ElapsedTimer startedAtMs={startedAt()} running={working()} label="Worked for" />
<ElapsedTimer elapsedMs={4200} compact />
<ElapsedTimer endsAtMs={expiresAt()} label="Expires in" />`,
  ShimmerLabel: `import { ShimmerLabel } from "nsh-glyph";

<ShimmerLabel
  label="Compacting"
  state={compacting() ? "running" : "success"}
  count="3/7"
/>`,
  NoticeBanner: `import { NoticeBanner } from "nsh-glyph";

<NoticeBanner
  tone="warning"
  title="Rate limited"
  body="Retrying in 12s."
  actions={[{ id: "retry", label: "Retry", primary: true }]}
  dismissible
  onAction={(event) => runAction(event.id)}
  onDismiss={() => dismissed.set(true)}
/>`,
  ErrorState: `import { ErrorState } from "nsh-glyph";

<ErrorState
  code="429"
  tone="rateLimit"
  message="Too many requests."
  details={responseText()}
  retrying={retrying()}
  onRetry={() => retry()}
  onCopy={() => copyDetails()}
/>`,
  ReconnectBar: `import { ReconnectBar } from "nsh-glyph";

<ReconnectBar
  state="reconnecting"
  attempt={2}
  maxAttempts={5}
  message="The current turn continues."
  onRetry={() => retry()}
  onCancel={() => stop()}
/>`,
  SecretField: `import { SecretField } from "nsh-glyph";

<SecretField
  label="API KEY"
  value={key()}
  status={checked() ? "valid" : "idle"}
  onChange={(event) => key.set(event.value)}
  onSubmit={() => save()}
/>`,
  ListPicker: `import { ListPicker } from "nsh-glyph";

<ListPicker
  items={models()}
  value={model()}
  favoritesEnabled
  onSelect={(event) => chooseModel(event.id)}
/>`,
  ReviewFileList: `import { ReviewFileList } from "nsh-glyph";

<ReviewFileList
  files={changedFiles()}
  reviewed={reviewed()}
  onSelect={(event) => openFile(event.id)}
  onReviewedChange={(event) => markReviewed(event.id, event.reviewed)}
/>`,
  HintNote: `import { HintNote } from "nsh-glyph";

<HintNote
  title="Rate limit approaching"
  body="Retries slow down after ten calls."
  read={hintRead()}
  options={[
    { id: "ok", label: "Understood", kind: "read" },
    { id: "details", label: "Details", kind: "details", details: "Limits reset every 60s." },
    { id: "chat", label: "Chat about this", kind: "ghost" },
  ]}
  onChoose={(event) => chose(event.id)}
  onDismiss={() => hintRead.set(true)}
/>`,
  PasteChip: `import { PasteChip } from "nsh-glyph";

<PasteChip
  id="2"
  text={rawPaste()}
  preview={preview()}
  onExpand={(event) => setExpanded(event.expanded)}
  onRemove={() => removePaste("2")}
/>`,
  ImageAttachmentCard: `import { ImageAttachmentCard } from "nsh-glyph";

<ImageAttachmentCard
  name="screenshot.png"
  dimensions="1280×800"
  bytes={1_800_000}
  optimizedBytes={420_000}
  thumbnail={previewSrc()}
  status="optimized"
  onPreview={() => openPreview()}
  onRemove={() => removeAttachment()}
/>`,
  DraftChip: `import { DraftChip } from "nsh-glyph";

<DraftChip
  savedAt={draftSavedAt()}
  restoreLabel="Restore"
  onRestore={() => confirmRestoreDraft()}
  onDismiss={() => discardDraft()}
/>`,
  StepGroup: `import { StepGroup } from "nsh-glyph";

<StepGroup
  summary="Explored 4 files · 3 searches"
  steps={steps()}
  defaultOpen
  maxVisible={4}
  onToggle={(event) => setOpen(event.open)}
  onStepPress={(event) => openStep(event.id)}
/>`,
  KeyValueList: `import { KeyValueList } from "nsh-glyph";

<KeyValueList
  groups={[
    {
      title: "Usage",
      rows: [
        { label: "Input tokens", value: "12.4k" },
        { label: "Output tokens", value: "1.8k" },
        { label: "Unit price", value: "", unknown: true },
      ],
    },
  ]}
  footer="Unknown unit price items: 1"
  onRowPress={(event) => inspect(event.label)}
/>`,
  CommentThread: `import { CommentThread } from "nsh-glyph";

<CommentThread
  anchor="src/ui/agent/composer.rs:118"
  excerpt="if mode == Waiting"
  comments={comments()}
  draftValue={draft()}
  onSubmit={(event) => addComment(event.value)}
  onResolve={(event) => resolve(event.id)}
  onReopen={(event) => reopen(event.id)}
  onQuote={(event) => quote(event.anchor, event.excerpt)}
/>`,
  ChangeSummary: `import { ChangeSummary } from "nsh-glyph";

<ChangeSummary
  files={3}
  added={66}
  removed={12}
  undoLabel="Undo these"
  onUndo={() => undoChanges()}
/>`,
  FilterBar: `import { FilterBar } from "nsh-glyph";

<FilterBar
  scope={scope()}
  status={statuses()}
  query={query()}
  empty={results().length === 0}
  onChange={(event) => {
    scope.set(event.scope);
    statuses.set(event.status);
    query.set(event.query);
  }}
  onClear={() => clearFilters()}
/>`,
  ViewToolbar: `import { ViewToolbar } from "nsh-glyph";

<ViewToolbar
  query={query()}
  filters={[
    { id: "user", label: "User prompts" },
    { id: "tools", label: "Tool calls" },
    { id: "errors", label: "Errors" },
  ]}
  activeFilter={filter()}
  showAll={showAll()}
  matchCount={matches().length}
  currentIndex={1}
  onQueryChange={(event) => query.set(event.query)}
  onFilterChange={(event) => filter.set(event.filter)}
  onShowAllChange={(event) => showAll.set(event.showAll)}
  onExport={() => exportTranscript()}
/>`,
  FindBar: `import { FindBar } from "nsh-glyph";

<FindBar
  query={query()}
  matchCount={count()}
  currentIndex={current()}
  caseSensitive={caseSensitive()}
  regex={regex()}
  error={patternError()}
  onQueryChange={(event) => query.set(event.query)}
  onNext={() => stepMatch(1)}
  onPrev={() => stepMatch(-1)}
  onClose={() => closeFind()}
  onOptionsChange={(event) => {
    caseSensitive.set(event.caseSensitive);
    regex.set(event.regex);
  }}
/>`,
  AnchorRail: `import { AnchorRail } from "nsh-glyph";

<AnchorRail
  items={[
    { id: "t1", label: "Fix the scroll bug", status: "completed" },
    { id: "t2", label: "Add a regression test", status: "failed" },
    { id: "t3", label: "Summarize the diff", status: "cancelled" },
    { id: "t4", label: "Run the gallery suite", status: "completed", current: true },
  ]}
  position="right"
  onJump={(event) => jumpToTurn(event.id)}
/>`,
  SettingsList: `import { SettingsList } from "nsh-glyph";

<SettingsList
  title="Appearance"
  purpose="Choose how the workbench is drawn."
  search={search()}
  groups={[
    {
      title: "GENERAL",
      rows: [
        {
          id: "theme",
          label: "Theme",
          description: "Palette used for every surface.",
          keywords: ["appearance", "color"],
          control: {
            kind: "segmented",
            value: theme(),
            options: [
              { value: "system", label: "System" },
              { value: "light", label: "Light" },
              { value: "dark", label: "Dark" },
            ],
          },
        },
        {
          id: "notifications",
          label: "Notifications",
          control: { kind: "switch", checked: notifications() },
        },
      ],
    },
  ]}
  onChange={(event) => saveSetting(event.id, event.value)}
  onSearchChange={(event) => search.set(event.query)}
/>`,
  ThemeSwatches: `import { ThemeSwatches } from "nsh-glyph";

<ThemeSwatches
  themes={[
    { id: "auto", name: "Auto", palette: "auto", description: "Follows the system." },
    { id: "ascii", name: "ASCII Terminal", palette: "asciiLight", description: "Paper and carbon." },
    { id: "monochrome", name: "Monochrome", palette: "monochromeLight", description: "Black and white." },
  ]}
  value={theme()}
  onPreview={(event) => previewTheme(event.id)}
  onSelect={(event) => {
    theme.set(event.id);
    selectTheme(event.id);
  }}
/>`,
  Theme: `import { Theme } from "nsh-glyph";

// Select a built-in palette and optionally override its font families.
Theme.selectTheme("ascii", {
  fontMono: "\"JetBrains Mono\", Menlo, monospace",
  fontDisplay: "\"Doto\", \"JetBrains Mono\", monospace",
  fontSans: "\"Inter\", system-ui, sans-serif",
});

// Change fonts later while keeping the active theme's colors.
Theme.setFonts({ fontMono: "\"Menlo\", monospace" });

// Restore the selected theme's own fonts.
Theme.resetFonts();`,
  PermissionCard: `import { PermissionCard } from "nsh-glyph";

<PermissionCard
  status={permission()}
  supported={supportsNotifications()}
  labels={{ title: "Notifications" }}
  onRequest={() => requestPermission()}
  onTest={() => sendTestNotification()}
  onDisable={() => disableNotifications()}
  onOpenSettings={() => openNotificationSettings()}
/>`,
  CommandMeta: `import { CommandMeta } from "nsh-glyph";

<CommandMeta
  description="Run the test suite"
  command="cargo test --all-features"
  cwd="~/code/nsh-glyph"
  duration="1m 04s"
  status={status()}
  exitCode={exitCode()}
  background={backgrounded()}
  onBackground={() => moveToBackground()}
  onKill={() => killProcess()}
  onViewOutput={() => openBackgroundOutput()}
/>`,
  HistorySearchPopover: `import { HistorySearchPopover } from "nsh-glyph";

<HistorySearchPopover
  open={historyOpen()}
  anchor={composerRef}
  entries={history()}
  original={draftBeforeOpen()}
  project="nsh-glyph"
  query={historyQuery()}
  onQueryChange={(event) => historyQuery.set(event.query)}
  onSelect={(event) => {
    draft.set(event.text); // fills only, never sends
    historyOpen.set(false);
  }}
  onRestore={(event) => {
    draft.set(event.original);
    historyOpen.set(false);
  }}
  onOpenChange={(event) => historyOpen.set(event.open)}
/>`,
  VoiceButton: `import { VoiceButton } from "nsh-glyph";

<VoiceButton
  status={voiceStatus()}
  activation="toggle"
  reason={voiceError()}
  onStart={() => startRecording()}
  onStop={() => transcribeAndFill()}
  onCancel={() => voiceStatus.set("idle")}
  onRetry={() => retryTranscription()}
/>

<VoiceButton status="unavailable" reason="No microphone detected" />`,
  ChecksList: `import { ChecksList } from "nsh-glyph";

<ChecksList
  title="Checks"
  checks={checks()}
  onRerun={(event) => rerunCheck(event.id)}
  onOpenLog={(event) => openLog(event.id)}
/>

// Check rows: { id, name, status: "passed" | "failed" | "waiting" | "skipped",
//               duration, reason, log }`,
  LayoutSwitcher: `import { LayoutSwitcher } from "nsh-glyph";

<LayoutSwitcher
  layout={layout()}
  bottomPanel={bottomPanel()}
  terminal={terminalOpen()}
  fullAvailable={platform.idiom !== "terminal"}
  onLayoutChange={(event) => layout.set(event.layout)}
  onBottomPanelChange={(event) => bottomPanel.set(event.open)}
  onTerminalChange={(event) => terminalOpen.set(event.open)}
/>

// The host binds Ctrl+J and Ctrl+\`.`,
  ShortcutRecorder: `import { ShortcutRecorder } from "nsh-glyph";

<ShortcutRecorder
  id="palette"
  action="Open command palette"
  combo={shortcuts().palette}
  defaultCombo="Mod+K"
  platform="mac"
  bindings={bindingList()}
  onCapture={(event) => applyShortcut(event.id, event.combo, event.conflict)}
  onReset={(event) => resetShortcut(event.id)}
  onCancel={() => cancelRecording()}
/>`,
  DensitySwitch: `import { DensitySwitch } from "nsh-glyph";

<DensitySwitch
  density={density()}
  fontSize={fontSize()}
  minFontSize={12}
  maxFontSize={18}
  showReset
  tuiNote="TUI cell 8x16"
  onDensityChange={(event) => density.set(event.density)}
  onFontSizeChange={(event) => fontSize.set(event.fontSize)}
  onReset={() => {
    density.set("cozy");
    fontSize.set(14);
  }}
/>`,
  BrowserBar: `import { BrowserBar } from "nsh-glyph";

<BrowserBar
  url={previewUrl()}
  loading={loading()}
  width={previewWidth()}
  annotationAvailable
  annotationActive={annotating()}
  onUrlChange={(event) => previewUrl.set(event.url)}
  onSubmit={(event) => previewUrl.set(event.url)}
  onRefresh={() => reloadPreview()}
  onWidthChange={(event) => previewWidth.set(event.width)}
  onExternalOpen={(event) => openPreview(event.url)}
  onAnnotationChange={(event) => annotating.set(event.active)}
/>`,
  AnnotatedScreenshot: `import { AnnotatedScreenshot } from "nsh-glyph";

<AnnotatedScreenshot
  src={screenshot()}
  name="gallery-icon.png"
  alt="Gallery icon"
  annotations={annotations()}
  onAnnotationsChange={(event) => annotations.set(event.annotations)}
  onInsert={(event) => {
    // event.image is the untouched source; event.annotations is the list.
    insertIntoComposer(event.image, event.annotations);
  }}
/>`,
};

export function usageFor(name: string): string {
  return examples[name] ?? `import { ${name} } from "nsh-glyph";\n\n<${name} />`;
}

export function hasUsage(name: string): boolean {
  return Object.hasOwn(examples, name);
}
