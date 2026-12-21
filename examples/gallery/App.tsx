import {
  colorScheme,
  Clipboard,
  cleanup,
  effect,
  Image,
  keymap,
  mount,
  openUrl,
  platform,
  Scroll,
  setColorScheme,
  signal,
  Text,
  UrlScheme,
  View,
  windowSize,
} from "nsh";
import { Window } from "nsh/desktop";
import brandIcon from "./icon.png";
import {
  AsciiMeter,
  Badge,
  Button,
  Checkbox,
  Command,
  Dialog,
  DialogContent,
  DotDigits,
  Input,
  Kbd,
  PixelIcon,
  showToast,
  Slider,
  StatusLine,
  Switch,
  Theme,
  Toaster,
} from "nsh-glyph";

const REPO_URL = "https://github.com/Yuze0101/nsh-glyph";
const GALLERY_THEMES = ["ascii", "monochrome", "amber"] as const;
type GalleryTheme = (typeof GALLERY_THEMES)[number];
const galleryTheme = signal<GalleryTheme>("ascii");

function galleryThemeLabel(theme: GalleryTheme) {
  return theme === "ascii" ? "ASCII" : theme === "monochrome" ? "Mono" : "Amber";
}

function modKeyLabel() {
  return platform.idiom === "terminal" || platform.os !== "macos" ? "CTRL" : "CMD";
}

function isTerminal() {
  return platform.idiom === "terminal";
}

// In the TUI, `windowSize().width` is in points: the in-memory terminal and
// the desktop host both measure a Cell as 8 points wide by default. 90
// columns is 720pt and 120 columns is 960pt. Keep the navigation bar at 90
// columns, but show the sidebar only at 120 columns so 100-column detail
// pages keep the full width for wrapped prose and live previews.
function terminalWide() {
  return windowSize().width >= 720;
}

function terminalSidebar() {
  return windowSize().width >= 960;
}
import {
  catalog,
  catalogPages,
  componentGroups,
  families,
  familyMembers,
  shownPages,
  type CatalogEntry,
  type Family,
} from "./src/catalog";
import {
  addressPath,
  componentPath,
  readAddress,
  type BlockId,
  type DetailTab,
  type Route,
} from "./src/address";
import { apiByComponent } from "./src/api";
import { ComponentPreview, ComponentPreviewTerminal } from "./src/component-preview";
import { CodeLines, type CodeLanguage } from "./src/code-highlight";
import { ComponentDemo } from "./src/demos";
import { IconsPage } from "./src/pages/icons";
import { Motion } from "./src/pages/motion";
import { AiAgentWorkspace } from "../blocks/src/blocks/ai-agent-workspace";
import { LoginBlock, SignupBlock } from "../blocks/src/blocks/auth";
import { SaasDashboard } from "../blocks/src/blocks/saas-dashboard";
import { PIXEL_ICON_CATALOG } from "./src/icon-catalog";
import {
  CodeLabel,
  DraftingBand,
  DraftingSheet,
  draftingGridStyle,
  draftingHatchStyle,
  Eyebrow,
  Muted,
} from "./src/ui";
import { usageFor } from "./src/usage";


const GALLERY_BLOCKS: Array<{
  id: BlockId;
  label: string;
  title: string;
  description: string;
}> = [
  {
    id: "saas",
    label: "SaaS",
    title: "SaaS Dashboard",
    description: "Sidebar, revenue metrics, projects, billing usage and account activity.",
  },
  {
    id: "ai-agent",
    label: "AI agent",
    title: "AI Agent Workspace",
    description: "Conversation, visible agent trace, artifacts and approval guardrails.",
  },
  {
    id: "login",
    label: "Login",
    title: "Login",
    description: "Password sign-in, social actions and a live operations context panel.",
  },
  {
    id: "signup",
    label: "Sign up",
    title: "Sign Up",
    description: "Account creation, trial onboarding and a launch sequence preview.",
  },
];

let applyAddress: ((url: string) => void) | null = null;
UrlScheme.on("change", (change) => applyAddress?.(change.url));

const featuredIds = ["Button", "Card", "Dialog", "Calendar", "Command", "Tabs"];

const componentById = new Map(componentGroups.map((item) => [item.id, item]));
const componentByName = new Map(componentGroups.map((item) => [item.name, item]));
const componentTitleById = new Map(componentGroups.map((item) => [item.id, item.title]));
const pageById = new Map(shownPages.map((item) => [item.id, item]));
const pageIndexById = new Map(shownPages.map((item, index) => [item.id, index]));


function isDark() {
  return colorScheme() === "dark";
}

function familyCount(family: Family) {
  return pagesByFamily.get(family)?.length ?? 0;
}

const pagesByFamily = new Map(
  families.map((family) => [family, shownPages.filter((item) => item.family === family)]),
);

function CodeBlock(props: {
  label: string;
  children: string;
  language?: CodeLanguage;
}) {
  const copied = signal(false);
  const terminal = isTerminal();
  return (
    <View class="w-full overflow-hidden border border-border bg-card">
      <View class={`${terminal ? "h-7" : "h-8"} flex-row items-center justify-between border-b border-border bg-muted px-3`}>
        <Text class="font-mono text-[11px] font-bold tracking-[0.18em] text-muted-foreground">
          {props.label}
        </Text>
        <Button
          label={copied() ? "Copied" : "Copy"}
          size="sm"
          variant="ascii"
          onPress={() => {
            Clipboard.writeText(props.children).then(() => copied.set(true));
          }}
        />
      </View>
      <View class={terminal ? "p-2" : "p-4"}>
        <CodeLines code={props.children} language={props.language} />
      </View>
    </View>
  );
}

function Feature(props: { glyph: string; title: string; children: string }) {
  const terminal = isTerminal();
  return (
    <View class={`${terminal ? "w-full gap-1 border border-border bg-card p-2" : "min-w-[220px] flex-1 gap-3 border border-border bg-card p-5"}`}>
      <View class={`${terminal ? "h-6 w-6" : "h-9 w-9"} items-center justify-center border border-border bg-card`}>
        <Text class="font-mono text-xs font-bold text-foreground">{props.glyph}</Text>
      </View>
      <Text class="font-mono text-sm font-bold">{props.title}</Text>
      {terminal ? (
        <Text class="font-mono text-[11px] leading-relaxed text-muted-foreground">{props.children}</Text>
      ) : (
        <Muted>{props.children}</Muted>
      )}
    </View>
  );
}

function ComponentCard(props: {
  item: CatalogEntry;
  index: number;
  hidden?: boolean;
  onOpen: () => void;
}) {
  if (platform.idiom === "terminal") {
    return (
      <View
        class={`w-full overflow-hidden border border-border bg-card ${
          props.hidden ? "hidden" : ""
        }`}
      >
        <View class="flex-row items-center justify-between gap-2 border-b border-border px-2 py-1.5">
          <View
            class="flex-row items-center gap-2 cursor-pointer"
            role="button"
            accessibilityLabel={`Open ${props.item.title}`}
            onPress={props.onOpen}
          >
            <Text class="font-mono text-sm font-bold tracking-tight text-foreground">
              {props.item.title}
            </Text>
            <Text class="font-mono text-[11px] font-bold tracking-[0.16em] text-muted-foreground">
              {props.item.family.toUpperCase()}
            </Text>
          </View>
          <Button label="Open" size="sm" variant="ascii" onPress={props.onOpen} />
        </View>
        <ComponentPreviewTerminal item={props.item} index={props.index} />
        <View class="px-2 py-1.5">
          <Muted class="text-xs leading-relaxed">{props.item.description}</Muted>
        </View>
      </View>
    );
  }
  return (
    <View
      class={`min-w-[260px] flex-1 basis-[280px] cursor-pointer overflow-hidden border border-border bg-card transition hover:border-foreground active:translate-y-px ${props.hidden ? "hidden" : ""}`}
      role="button"
      accessibilityLabel={`Open ${props.item.title}`}
      onPress={props.onOpen}
    >
      <ComponentPreview item={props.item} index={props.index} />
      <View class="gap-2 p-4">
        <View class="flex-row items-baseline justify-between gap-3">
          <Text class="font-display text-base font-bold tracking-tight text-foreground">{props.item.title}</Text>
          <Text class="font-mono text-[11px] font-bold tracking-[0.16em] text-muted-foreground">
            {props.item.family}
          </Text>
        </View>
        <Muted class="text-xs leading-relaxed">{props.item.description}</Muted>
      </View>
    </View>
  );
}

function SideItem(props: {
  label: string;
  active: boolean;
  onChange: () => void;
}) {
  const node: {
    current: null | {
      measure(): Promise<unknown | null>;
      reveal(options?: { animated?: boolean; vertical?: string }): void;
    };
  } = { current: null };
  effect(() => {
    if (props.active) {
      const active = node.current;
      active?.measure().then((bounds) => {
        if (bounds) active.reveal({ vertical: "nearest", animated: true });
      });
    }
  });
  return (
    <View
      class={`cursor-pointer focus:bg-muted focus:text-foreground flex-row items-center px-3 py-1.5 ${
        props.active
          ? "border-l border-primary bg-sidebar-accent text-foreground"
          : "border-l border-transparent text-muted-foreground hover:text-foreground"
      }`}
      role="button"
      accessibilityLabel={props.label}
      accessibilityState={{ selected: props.active }}
      focusable
      ref={(view) => {
        node.current = view;
      }}
      onPress={props.onChange}
    >
      <Text class={`flex-1 font-mono text-xs ${props.active ? "font-bold text-foreground" : ""}`}>
        {props.label}
      </Text>
    </View>
  );
}

function Sidebar(props: {
  route: () => Route;
  selected: () => string;
  onIntro: () => void;
  onComponents: () => void;
  onIcons: () => void;
  onComponent: (item: CatalogEntry) => void;
  mobile?: boolean;
}) {
  const isRoute = (route: Route) => props.route() === route;
  const terminal = isTerminal();
  const visibility = props.mobile
    ? "flex h-[480px] w-full min-h-0"
    : terminal
      ? terminalSidebar()
        ? "flex w-[200px] flex-none border-r"
        : "hidden"
      : "hidden xl:flex w-[228px] flex-none border-r";
  return (
    <View
      class={`${visibility} flex-col border-sidebar-border bg-sidebar text-sidebar-foreground ${
        props.mobile ? "bg-popover text-popover-foreground" : ""
      }`}
    >
      <Scroll class="flex-1">
        <View class={`${terminal ? "gap-3 px-2 py-2" : "gap-6 px-3 py-5"}`}>
          <View class="gap-0.5">
            <SideItem label="Home" active={isRoute("intro")} onChange={props.onIntro} />
            <SideItem label="All components" active={isRoute("components")} onChange={props.onComponents} />
            <SideItem label="Pixel icons" active={isRoute("icons")} onChange={props.onIcons} />
          </View>

          {families.map((family) => (
            <View class="gap-0.5">
              <Text
                class={`${terminal ? "px-2 pb-0.5 text-[10px]" : "px-3 pb-1.5"} font-mono font-bold tracking-[0.2em] text-muted-foreground`}
              >
                {family}
              </Text>
              {shownPages
                .filter((item) => item.family === family)
                .map((item) => (
                  <SideItem
                    label={item.title}
                    active={isRoute("component") && props.selected() === item.id}
                    onChange={() => props.onComponent(item)}
                  />
                ))}
            </View>
          ))}
        </View>
      </Scroll>
    </View>
  );
}

function HeaderLink(props: {
  label: string;
  selected: boolean;
  terminal: boolean;
  onPress: () => void;
}) {
  return (
    <View
      class={`cursor-pointer focus:bg-muted focus:text-foreground ${
        props.terminal ? "px-1.5 py-1" : "px-3 py-2"
      } ${
        props.selected
          ? "border-b border-primary text-foreground"
          : "text-muted-foreground hover:text-foreground"
      }`}
      role="button"
      accessibilityLabel={props.label}
      accessibilityState={{ selected: props.selected }}
      focusable
      onPress={props.onPress}
    >
      <Text class={`font-mono ${props.terminal ? "text-[11px]" : "text-xs"} font-bold`}>
        {props.label}
      </Text>
    </View>
  );
}

function variantCountLabel(count: number) {
  return count === 1 ? "1 variant" : `${count} variants`;
}

function Header(props: {
  route: () => Route;
  onIntro: () => void;
  onComponents: () => void;
  onIcons: () => void;
  onMotion: () => void;
  onBlocks: () => void;
  onMenu: () => void;
  onSearch: () => void;
  onTheme: () => void;
  onPalette: () => void;
}) {
  const inComponents = () => props.route() === "components" || props.route() === "component";

  if (isTerminal()) {
    const wide = terminalWide();
    const nav = (
      <View class="flex-row items-center">
        <HeaderLink label="Home" selected={props.route() === "intro"} terminal onPress={props.onIntro} />
        <HeaderLink label="Components" selected={inComponents()} terminal onPress={props.onComponents} />
        <HeaderLink label="Icons" selected={props.route() === "icons"} terminal onPress={props.onIcons} />
        <HeaderLink label="Motion" selected={props.route() === "motion"} terminal onPress={props.onMotion} />
        <HeaderLink label="Blocks" selected={props.route() === "blocks"} terminal onPress={props.onBlocks} />
      </View>
    );
    return (
      <View class="h-5 flex-none flex-row items-center gap-1.5 border-b border-border bg-background px-2">
        <View
          class="flex-row items-center gap-1.5 cursor-pointer focus:bg-muted focus:text-foreground"
          role="button"
          accessibilityLabel="NSH Glyph home"
          focusable
          onPress={props.onIntro}
        >
          <Text class="font-mono text-sm font-bold text-primary" accessibilityElementsHidden>▚</Text>
          <Text class="font-mono text-xs font-bold tracking-tight">NSH</Text>
          <Text class="font-mono text-[11px] font-bold tracking-[0.18em] text-muted-foreground">ASCII</Text>
        </View>

        {wide ? nav : null}

        <View class="flex-1" />

        <View
          class={`${
            wide ? "flex h-4 w-[196px]" : "flex h-4 max-w-[196px] flex-1 justify-center"
          } cursor-pointer flex-row items-center gap-1.5 border border-border bg-card px-1.5 focus:border-primary focus:bg-muted hover:border-foreground`}
          role="button"
          accessibilityLabel="Search components"
          focusable
          onPress={props.onSearch}
        >
          <Text class="font-mono text-[11px] text-muted-foreground">/</Text>
          {wide ? (
            <>
              <Text class="font-mono text-[11px] text-muted-foreground">Search...</Text>
              <View class="flex-1" />
              <Text class="font-mono text-[11px] font-bold text-foreground">
                {`${modKeyLabel()}+K`}
              </Text>
            </>
          ) : (
            <Text class="font-mono text-[11px] text-muted-foreground">{`${modKeyLabel()}+K`}</Text>
          )}
        </View>

        <View
          class="h-4 cursor-pointer flex-row items-center justify-center gap-1 border border-border bg-card px-1.5 focus:border-primary focus:bg-muted hover:border-foreground"
          role="button"
          accessibilityLabel="GitHub repository"
          focusable
          onPress={() => {
            void openUrl(REPO_URL);
          }}
        >
          <Text class="font-mono text-[11px] font-medium">{wide ? "GitHub" : "GH"}</Text>
        </View>

        <Button
          label={galleryThemeLabel(galleryTheme())}
          accessibilityLabel="Cycle theme palette"
          size="xs"
          variant="ghost"
          onPress={props.onPalette}
        />
        {wide ? (
          <Button label={isDark() ? "Light" : "Dark"} size="xs" variant="outline" onPress={props.onTheme} />
        ) : null}
        {!wide ? <Button label="Menu" size="xs" variant="outline" onPress={props.onMenu} /> : null}
      </View>
    );
  }

  return (
    <View class="h-14 flex-none flex-row items-center gap-2 border-b border-border bg-background px-3 sm:gap-4 sm:px-6">
      <View
        class="flex-row items-center gap-2.5 cursor-pointer"
        role="button"
        accessibilityLabel="NSH Glyph home"
        onPress={props.onIntro}
      >
        <Image src={brandIcon} class="h-7 w-7" accessibilityElementsHidden />
        <View class="hidden sm:flex flex-row items-baseline gap-1.5">
          <Text class="font-display text-base font-bold tracking-tight">NSH</Text>
          <Text class="font-mono text-[11px] font-bold tracking-[0.2em] text-muted-foreground">ASCII</Text>
        </View>
      </View>

      <View class="hidden xl:flex ml-4 flex-row items-center gap-1">
        <View
          class={`cursor-pointer px-3 py-2 ${
            props.route() === "intro" ? "text-foreground" : "text-muted-foreground hover:text-foreground"
          }`}
          role="button"
          accessibilityLabel="Home"
          accessibilityState={{ selected: props.route() === "intro" }}
          onPress={props.onIntro}
        >
          <Text class="font-mono text-xs font-bold">Home</Text>
        </View>
        <View
          class={`cursor-pointer px-3 py-2 ${
            inComponents() ? "text-foreground" : "text-muted-foreground hover:text-foreground"
          }`}
          role="button"
          accessibilityLabel="Components"
          accessibilityState={{ selected: inComponents() }}
          onPress={props.onComponents}
        >
          <Text class="font-mono text-xs font-bold">Components</Text>
        </View>
        <View
          class={`cursor-pointer px-3 py-2 ${
            props.route() === "icons" ? "text-foreground" : "text-muted-foreground hover:text-foreground"
          }`}
          role="button"
          accessibilityLabel="Icons"
          accessibilityState={{ selected: props.route() === "icons" }}
          onPress={props.onIcons}
        >
          <Text class="font-mono text-xs font-bold">Icons</Text>
        </View>
        <View
          class={`cursor-pointer px-3 py-2 ${
            props.route() === "motion" ? "text-foreground" : "text-muted-foreground hover:text-foreground"
          }`}
          role="button"
          accessibilityLabel="Motion"
          accessibilityState={{ selected: props.route() === "motion" }}
          onPress={props.onMotion}
        >
          <Text class="font-mono text-xs font-bold">Motion</Text>
        </View>
        <View
          class={`cursor-pointer px-3 py-2 ${
            props.route() === "blocks" ? "text-foreground" : "text-muted-foreground hover:text-foreground"
          }`}
          role="button"
          accessibilityLabel="Blocks"
          accessibilityState={{ selected: props.route() === "blocks" }}
          onPress={props.onBlocks}
        >
          <Text class="font-mono text-xs font-bold">Blocks</Text>
        </View>
      </View>

      <View class="flex-1" />

      <View
        class="hidden md:flex h-8 w-[220px] cursor-pointer flex-row items-center gap-2 border border-border bg-card px-2.5 hover:border-foreground"
        role="button"
        accessibilityLabel="Search components"
        onPress={props.onSearch}
      >
        <PixelIcon name="search" size="xs" tone="muted" />
        <Text class="font-mono text-[11px] text-muted-foreground">Search...</Text>
        <View class="flex-1" />
        <Kbd label={modKeyLabel()} />
        <Kbd label="K" />
      </View>
      <View
        class="md:hidden h-8 cursor-pointer items-center justify-center border border-border bg-card px-2.5"
        role="button"
        accessibilityLabel="Search components"
        onPress={props.onSearch}
      >
        <PixelIcon name="search" size="xs" tone="muted" />
      </View>

      <View
        class="h-8 cursor-pointer flex-row items-center justify-center gap-1.5 border border-border bg-card px-2.5 hover:border-foreground"
        role="button"
        accessibilityLabel="GitHub repository"
        onPress={() => {
          void openUrl(REPO_URL);
        }}
      >
        <PixelIcon name="github" size="xs" />
        <Text class="hidden sm:flex font-mono text-xs font-medium">GitHub</Text>
      </View>

      <Button
        label={galleryThemeLabel(galleryTheme())}
        accessibilityLabel="Cycle theme palette"
        size="sm"
        variant="ghost"
        onPress={props.onPalette}
      />
      <Button label={isDark() ? "Light" : "Dark"} size="sm" variant="outline" onPress={props.onTheme} />
      <View class="xl:hidden">
        <Button label="Menu" size="sm" variant="outline" onPress={props.onMenu} />
      </View>
    </View>
  );
}

function SearchDialog(props: {
  open: () => boolean;
  onChange: (open: boolean) => void;
  onSelect: (id: string) => void;
}) {
  return (
    <Dialog open={props.open()} onOpenChange={(event) => props.onChange(event.open)}>
      <DialogContent showCloseButton={false}>
        <Command
          class="border-0 bg-transparent"
          items={[
            {
              id: "page:intro",
              label: "Introduction",
              group: "Getting started",
              keywords: ["docs", "home", "overview"],
            },
            {
              id: "page:components",
              label: "All components",
              group: "Getting started",
              keywords: ["index", "catalog"],
            },
            {
              id: "page:motion",
              label: "Motion lab",
              group: "Explore",
              keywords: ["motion", "animation", "effects", "dot field", "afterglow", "bloom", "dither"],
            },
            {
              id: "page:blocks",
              label: "Blocks",
              group: "Explore",
              keywords: ["blocks", "dashboard", "ai agent", "login", "signup", "compositions"],
            },
            ...componentGroups.map((item) => ({
              id: `component:${item.id}`,
              label:
                item.parent === item.id
                  ? item.title
                  : `${componentTitleById.get(item.parent ?? "") ?? item.title} / ${item.title}`,
              group: item.family,
              keywords: [item.name, item.title, item.family],
            })),
          ]}
          placeholder="Search components or docs..."
          empty="No destination matches."
          autoFocus
          accessibilityLabel="Search documentation"
          onSelect={(event) => props.onSelect(event.id)}
          onCancel={() => props.onChange(false)}
        />
      </DialogContent>
    </Dialog>
  );
}

function IntroPage(props: {
  onComponents: () => void;
  onIcons: () => void;
  onComponent: (item: CatalogEntry) => void;
}) {
  const volume = signal(68);
  const outputOn = signal(true);
  const monitorOn = signal(true);
  const rememberMe = signal(true);
  const email = signal("alex@example.com");

  const homeIcons = [
    "terminal",
    "code",
    "sliders",
    "chart-bar",
    "lock",
    "sun",
    "moon",
    "command",
    "zap",
    "bell",
    "folder",
    "check",
  ];

  if (isTerminal()) {
    const wide = terminalWide();
    const twoCol = wide ? "grid grid-cols-2 gap-3" : "flex-col gap-3";
    return (
      <DraftingSheet maxWidth="">
        <View class="gap-1.5 border-b border-border px-3 py-2">
          <View class="flex-row flex-wrap items-baseline justify-between gap-2">
            <Text class="font-mono text-xs font-bold tracking-[0.18em] text-primary">
              :: NSH GLYPH
            </Text>
            <Text class="font-mono text-[11px] text-muted-foreground">
              {`${catalog.length} components · ${PIXEL_ICON_CATALOG.length} icons`}
            </Text>
          </View>
          <Text
            role="header"
            accessibilityLevel={1}
            class="font-mono text-base font-bold tracking-tight text-foreground"
          >
            Native UI components for Rust and TSX.
          </Text>
          <Text class="font-mono text-[11px] leading-relaxed text-muted-foreground">
            {`${catalog.length} square-edged components and ${PIXEL_ICON_CATALOG.length} pixel icons built on NSH 0.10. Write once in Rust, then use from Rust or TSX with generated types.`}
          </Text>
          <View class="flex-row flex-wrap items-center gap-2 pt-1">
            <Button label="Browse components" size="sm" onPress={props.onComponents} />
            <Button
              label={`Browse ${PIXEL_ICON_CATALOG.length} icons`}
              size="sm"
              variant="outline"
              onPress={props.onIcons}
            />
          </View>
        </View>

        <View class="gap-2 px-3 py-2">
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <View class="gap-0.5">
              <Text class="font-mono text-xs font-bold tracking-[0.14em] text-foreground">
                :: INTERACTIVE EXAMPLES
              </Text>
              <Text class="font-mono text-[11px] text-muted-foreground">
                Real components rendered by the Rust module. Try them directly.
              </Text>
            </View>
            <Button label="All components" size="sm" variant="outline" onPress={props.onComponents} />
          </View>

          <View class={twoCol}>
            <View class="w-full justify-between gap-2 border border-border bg-card p-2">
              <View class="flex-row items-center justify-between gap-2">
                <Text class="font-mono text-xs font-bold text-foreground">Audio mixer</Text>
                <Badge label={outputOn() ? "Active" : "Muted"} variant={outputOn() ? "accent" : "outline"} />
              </View>

              <View class="gap-2">
                <View class="flex-row items-end justify-between gap-2">
                  <DotDigits value={`${String(Math.round(volume())).padStart(2, "0")}%`} />
                  <Text class="font-mono text-[11px] text-muted-foreground">Output</Text>
                </View>
                <AsciiMeter
                  value={Math.round(volume())}
                  width={wide ? 24 : 16}
                  accessibilityLabel="Output level"
                />
                <Slider
                  value={volume()}
                  min={0}
                  max={100}
                  accessibilityLabel="Output volume"
                  onChange={(event) => {
                    const next = Array.isArray(event.value) ? event.value[0] : event.value;
                    volume.set(next);
                  }}
                />
              </View>

              <View class="gap-2 border-t border-border pt-2">
                <View class="flex-row items-center justify-between gap-2">
                  <Text class="font-mono text-xs font-medium">Main output</Text>
                  <Switch
                    checked={outputOn()}
                    accessibilityLabel="Main output"
                    onCheckedChange={(event) => outputOn.set(event.checked)}
                  />
                </View>
                <View class="flex-row items-center justify-between gap-2">
                  <Text class="font-mono text-xs font-medium">Direct monitor</Text>
                  <Switch
                    checked={monitorOn()}
                    accessibilityLabel="Direct monitor"
                    onCheckedChange={(event) => monitorOn.set(event.checked)}
                  />
                </View>
              </View>
            </View>

            <View class="w-full justify-between gap-2 border border-border bg-card p-2">
              <Text class="font-mono text-xs font-bold text-foreground">Sign in</Text>

              <View class="gap-2">
                <View class="gap-1">
                  <Text class="font-mono text-[11px] text-muted-foreground">Email</Text>
                  <Input
                    value={email()}
                    placeholder="you@example.com"
                    accessibilityLabel="Email"
                    onChange={(event) => email.set(event.value)}
                  />
                </View>
                <View class="gap-1">
                  <Text class="font-mono text-[11px] text-muted-foreground">Password</Text>
                  <Input defaultValue="correct-horse" masked accessibilityLabel="Password" />
                </View>
                <Checkbox
                  checked={rememberMe()}
                  label="Keep me signed in"
                  onCheckedChange={(event) => rememberMe.set(event.checked)}
                />
              </View>

              <Button
                label="Continue"
                class="w-full"
                onPress={() => showToast("Signed in", `Welcome back, ${email() || "guest"}.`, "success")}
              />
            </View>

            <View class="w-full justify-between gap-2 border border-border bg-card p-2">
              <View class="gap-1">
                <View class="flex-row items-center justify-between gap-2">
                  <Text class="font-mono text-xs font-bold text-foreground">Pixel icons</Text>
                  <Text class="font-mono text-[11px] text-muted-foreground">
                    {String(PIXEL_ICON_CATALOG.length)}
                  </Text>
                </View>
                <Text class="font-mono text-[11px] leading-relaxed text-muted-foreground">
                  Bundled Pixelarticons SVGs rendered natively with theme-aware tones.
                </Text>
              </View>

              <View class="gap-2">
                <View class="flex-row flex-wrap gap-1.5">
                  {homeIcons.map((name) => (
                    <View class="h-6 w-6 items-center justify-center border border-border bg-background">
                      <PixelIcon name={name} size="sm" />
                    </View>
                  ))}
                </View>
                <View class="flex-row flex-wrap gap-2">
                  <Button label="Open icon catalog" size="sm" variant="outline" onPress={props.onIcons} />
                </View>
              </View>
            </View>

            <View class="w-full gap-2 border border-border bg-card p-2">
              <Text class="font-mono text-xs font-bold tracking-[0.14em] text-foreground">
                :: QUICKSTART
              </Text>
              <Text class="font-mono text-[11px] text-muted-foreground">
                Add the crate to a Rust project or an NSH TSX app.
              </Text>
              <View class={twoCol}>
                <View class="w-full">
                  <CodeBlock label="Rust" language="rust">{`cargo add nsh-glyph

use nsh_glyph as ui;

ui::button("Save changes")`}</CodeBlock>
                </View>
                <View class="w-full">
                  <CodeBlock label="TSX" language="tsx">{`nsh add nsh-glyph

import { Button } from "nsh-glyph";

<Button label="Save changes" />`}</CodeBlock>
                </View>
              </View>
            </View>
          </View>
        </View>
      </DraftingSheet>
    );
  }

  return (
    <DraftingSheet maxWidth="max-w-[1120px]">
      {/* Hero */}
      <View class="gap-6 px-6 py-16 sm:px-10 sm:py-20 lg:px-12">
        <Text
          role="header"
          accessibilityLevel={1}
          class="max-w-[740px] font-display text-4xl font-bold leading-tight tracking-tight sm:text-5xl lg:text-6xl"
        >
          Native UI components for Rust and TSX.
        </Text>
        <Text class="max-w-[600px] text-base leading-relaxed text-muted-foreground">
          {`${catalog.length} square-edged components and ${PIXEL_ICON_CATALOG.length} pixel icons built on NSH 0.10. Write once in Rust, then use from Rust or TSX with generated types.`}
        </Text>
        <View class="flex-row flex-wrap items-center gap-3 pt-2">
          <Button label="Browse components" onPress={props.onComponents} />
          <Button label={`Browse ${PIXEL_ICON_CATALOG.length} icons`} variant="outline" onPress={props.onIcons} />
        </View>
      </View>

      <DraftingBand />

      {/* Interactive examples */}
      <View class="gap-6 px-6 py-10 sm:px-10 sm:py-12 lg:px-12">
        <View class="flex-row flex-wrap items-end justify-between gap-3">
          <View class="gap-1">
            <Text class="font-display text-2xl font-bold tracking-tight">Interactive examples</Text>
            <Muted>Real components rendered by the Rust module. Try them directly.</Muted>
          </View>
          <Button label="All components" size="sm" variant="outline" onPress={props.onComponents} />
        </View>

        <View class="flex-row flex-wrap items-stretch gap-5">
          {/* Panel 1: Audio mixer */}
          <View class="min-w-[280px] flex-1 justify-between gap-5 border border-border bg-card p-6">
            <View class="flex-row items-center justify-between gap-2">
              <Text class="font-display text-base font-bold tracking-tight text-foreground">Audio mixer</Text>
              <Badge label={outputOn() ? "Active" : "Muted"} variant={outputOn() ? "accent" : "outline"} />
            </View>

            <View class="gap-3">
              <View class="flex-row items-end justify-between gap-3">
                <DotDigits value={`${String(Math.round(volume())).padStart(2, "0")}%`} />
                <Text class="font-mono text-xs text-muted-foreground">Output</Text>
              </View>
              <AsciiMeter value={Math.round(volume())} width={24} accessibilityLabel="Output level" />
              <Slider
                value={volume()}
                min={0}
                max={100}
                accessibilityLabel="Output volume"
                onChange={(event) => {
                  const next = Array.isArray(event.value) ? event.value[0] : event.value;
                  volume.set(next);
                }}
              />
            </View>

            <View class="gap-3 border-t border-border pt-4">
              <View class="flex-row items-center justify-between gap-3">
                <Text class="font-mono text-xs font-medium">Main output</Text>
                <Switch
                  checked={outputOn()}
                  accessibilityLabel="Main output"
                  onCheckedChange={(event) => outputOn.set(event.checked)}
                />
              </View>
              <View class="flex-row items-center justify-between gap-3">
                <Text class="font-mono text-xs font-medium">Direct monitor</Text>
                <Switch
                  checked={monitorOn()}
                  accessibilityLabel="Direct monitor"
                  onCheckedChange={(event) => monitorOn.set(event.checked)}
                />
              </View>
            </View>
          </View>

          {/* Panel 2: Sign in */}
          <View class="min-w-[280px] flex-1 justify-between gap-5 border border-border bg-card p-6">
            <Text class="font-display text-base font-bold tracking-tight text-foreground">Sign in</Text>

            <View class="gap-3">
              <View class="gap-1.5">
                <Text class="font-mono text-xs text-muted-foreground">Email</Text>
                <Input
                  value={email()}
                  placeholder="you@example.com"
                  accessibilityLabel="Email"
                  onChange={(event) => email.set(event.value)}
                />
              </View>
              <View class="gap-1.5">
                <Text class="font-mono text-xs text-muted-foreground">Password</Text>
                <Input defaultValue="correct-horse" masked accessibilityLabel="Password" />
              </View>
              <Checkbox
                checked={rememberMe()}
                label="Keep me signed in"
                onCheckedChange={(event) => rememberMe.set(event.checked)}
              />
            </View>

            <Button
              label="Continue"
              class="w-full"
              onPress={() => showToast("Signed in", `Welcome back, ${email() || "guest"}.`, "success")}
            />
          </View>

          {/* Panel 3: Pixel icons */}
          <View class="min-w-[280px] flex-1 justify-between gap-5 border border-border bg-card p-6">
            <View class="gap-3">
              <View class="flex-row items-center justify-between gap-2">
                <Text class="font-display text-base font-bold tracking-tight text-foreground">Pixel icons</Text>
                <Text class="font-mono text-xs text-muted-foreground">
                  {String(PIXEL_ICON_CATALOG.length)}
                </Text>
              </View>
              <Muted class="text-xs leading-relaxed">
                Bundled Pixelarticons SVGs rendered natively with theme-aware tones.
              </Muted>
            </View>

            <View class="gap-4">
              <View class="flex-row flex-wrap gap-2">
                {homeIcons.map((name) => (
                  <View class="size-9 items-center justify-center border border-border bg-background">
                    <PixelIcon name={name} size="sm" />
                  </View>
                ))}
              </View>
              <Button label="Open icon catalog" size="sm" variant="outline" onPress={props.onIcons} />
            </View>
          </View>
        </View>
      </View>

      <DraftingBand />

      {/* Quickstart */}
      <View class="gap-6 px-6 py-10 sm:px-10 sm:py-12 lg:px-12 lg:py-14">
        <View class="gap-1">
          <Text class="font-display text-2xl font-bold tracking-tight">Quickstart</Text>
          <Muted>Add the crate to a Rust project or an NSH TSX app.</Muted>
        </View>
        <View class="flex-row flex-wrap gap-4">
          <View class="min-w-[280px] flex-1">
            <CodeBlock label="Rust" language="rust">{`cargo add nsh-glyph

use nsh_glyph as ui;

ui::button("Save changes")`}</CodeBlock>
          </View>
          <View class="min-w-[280px] flex-1">
            <CodeBlock label="TSX" language="tsx">{`nsh add nsh-glyph

import { Button } from "nsh-glyph";

<Button label="Save changes" />`}</CodeBlock>
          </View>
        </View>
      </View>
    </DraftingSheet>
  );
}

function ComponentsPage(props: {
  filter: () => string;
  onFilter: (family: string) => void;
  onComponent: (item: CatalogEntry) => void;
  onIntro: () => void;
}) {
  const terminal = platform.idiom === "terminal";
  const familyCount = (family: string) =>
    family === "All"
      ? catalog.length
      : catalog.filter((item) => item.family === family).length;
  return (
    <DraftingSheet maxWidth={terminal ? "" : "max-w-[1120px]"}>
      {terminal ? (
        <View class="gap-1.5 border-b border-border px-3 py-2">
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <View class="flex-row items-baseline gap-2">
              <Text
                role="header"
                accessibilityLevel={1}
                class="font-mono text-sm font-bold tracking-[0.18em] text-foreground"
              >
                :: COMPONENTS
              </Text>
              <Text class="font-mono text-[11px] text-muted-foreground">
                {`${props.filter() === "All" ? catalog.length : familyCount(props.filter())} / ${catalog.length} · ${families.length} families`}
              </Text>
            </View>
            <Text
              role="header"
              accessibilityLevel={2}
              class="font-mono text-[11px] font-bold tracking-[0.16em] text-primary"
              testID="tui-preview-heading"
            >
              TUI component previews
            </Text>
          </View>
          <Text class="font-mono text-[11px] text-muted-foreground">
            {`${catalog.length} Rust-first components across ${families.length} families, rendered live in the terminal's Cell dialect. Open any component for its full demo and API.`}
          </Text>
        </View>
      ) : (
        <View class="gap-8 px-6 py-8 sm:px-8 lg:px-10 lg:py-10">
          <View class="gap-3">
            <Text role="header" accessibilityLevel={1} class="font-display text-3xl font-bold tracking-tight sm:text-4xl">
              Components
            </Text>
            <Muted class="max-w-[640px]">
              {`${catalog.length} Rust-first components across ${families.length} families. Select any component to inspect its live demo and API.`}
            </Muted>
          </View>

          <View class="flex-row flex-wrap gap-1.5 border-y border-border py-3">
            {["All", ...families].map((family) => (
              <View
                class={`cursor-pointer px-2.5 py-1.5 ${
                  props.filter() === family
                    ? "border border-primary bg-primary text-primary-foreground"
                    : "border border-border bg-card text-muted-foreground hover:text-foreground"
                }`}
                role="button"
                accessibilityLabel={`Filter ${family}`}
                accessibilityState={{ selected: props.filter() === family }}
                onPress={() => props.onFilter(family)}
              >
                <Text class="font-mono text-xs font-medium">
                  {family === "All" ? `All (${catalog.length})` : family}
                </Text>
              </View>
            ))}
          </View>
        </View>
      )}

      {terminal ? (
        <View class="flex-row flex-wrap gap-1.5 border-b border-border px-3 py-2">
          {["All", ...families].map((family) => (
            <View
              class={`cursor-pointer px-2 py-1 focus:bg-muted focus:text-foreground ${
                props.filter() === family
                  ? "border border-primary bg-primary text-primary-foreground"
                  : "border border-border bg-card text-muted-foreground"
              }`}
              role="button"
              accessibilityLabel={`Filter ${family}`}
              accessibilityState={{ selected: props.filter() === family }}
              focusable
              onPress={() => props.onFilter(family)}
            >
              <Text class="font-mono text-[11px] font-medium">
                {`${family === "All" ? "All" : family.toUpperCase()} ${familyCount(family)}`}
              </Text>
            </View>
          ))}
        </View>
      ) : null}

      <DraftingBand />

      <View
        class={
          terminal
            ? "grid grid-cols-1 gap-2 px-2 py-2 xl:grid-cols-2"
            : "flex-row flex-wrap gap-4 px-6 py-8 sm:px-8 lg:px-10"
        }
      >
        {shownPages.map((item, index) => (
          <ComponentCard
            item={item}
            index={index}
            hidden={props.filter() !== "All" && props.filter() !== item.family}
            onOpen={() => props.onComponent(item)}
          />
        ))}
      </View>
    </DraftingSheet>
  );
}

function ApiPanel(props: { name: string }) {
  const propsAndEvents = apiByComponent[props.name] ?? [];
  const properties = propsAndEvents.filter((entry) => !entry.event);
  const events = propsAndEvents.filter((entry) => entry.event);
  const terminal = isTerminal();
  const list = (entries: typeof propsAndEvents, empty: string) =>
    entries.length ? (
      entries.map((entry) => (
        <View class={`gap-1 border-t border-border ${terminal ? "px-2 py-1.5" : "p-3"}`}>
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <Text class="font-mono text-xs font-bold">{entry.name}</Text>
            <Badge label={entry.event ? "event" : "prop"} variant="outline" />
          </View>
          <Text class="font-mono text-[11px] text-muted-foreground">{entry.type}</Text>
          {entry.doc ? (
            terminal ? (
              <Text class="font-mono text-[11px] leading-relaxed text-muted-foreground">{entry.doc}</Text>
            ) : (
              <Muted>{entry.doc}</Muted>
            )
          ) : null}
        </View>
      ))
    ) : (
      terminal ? (
        <Text class="px-2 py-1.5 font-mono text-[11px] text-muted-foreground">{empty}</Text>
      ) : (
        <Muted class="p-3">{empty}</Muted>
      )
    );

  return (
    <View class={terminal ? "flex-col gap-3" : "flex-row flex-wrap gap-5"}>
      <View
        class={
          terminal
            ? "w-full border border-border bg-card"
            : "min-w-0 flex-[2] basis-full border border-border bg-card lg:basis-[340px]"
        }
      >
        <View class={`flex-row items-center justify-between gap-2 bg-muted ${terminal ? "px-2 py-1.5" : "p-3"}`}>
          <Text class="font-mono text-xs font-bold">PROPS</Text>
          <Badge label={String(properties.length)} variant="outline" />
        </View>
        {list(properties, "No component-specific props in the generated declarations.")}
      </View>

      <View
        class={
          terminal
            ? "w-full gap-3"
            : "min-w-0 flex-1 basis-full gap-3 lg:basis-[260px]"
        }
      >
        <View class="border border-border bg-card">
          <View class={`flex-row items-center justify-between gap-2 bg-muted ${terminal ? "px-2 py-1.5" : "p-3"}`}>
            <Text class="font-mono text-xs font-bold">EVENTS</Text>
            <Badge label={String(events.length)} variant="outline" />
          </View>
          {list(events, "No component-specific events in the generated declarations.")}
        </View>
        <View class={`border border-border bg-card ${terminal ? "p-2" : "p-4"}`}>
          <Text class="font-mono text-xs font-bold">Accessibility</Text>
          {terminal ? (
            <Text class="mt-1 font-mono text-[11px] leading-relaxed text-muted-foreground">
              Roles, names, focus and keyboard behavior come from NSH. Decorative ASCII stays out of
              the reading order, and every interactive state also has a text or glyph signal.
            </Text>
          ) : (
            <Muted class="mt-2">
              Roles, names, focus and keyboard behavior come from NSH. Decorative ASCII stays out of
              the reading order, and every interactive state also has a text or glyph signal.
            </Muted>
          )}
        </View>
      </View>
    </View>
  );
}

function ComponentPage(props: {
  id: () => string;
  tab: () => DetailTab;
  onTab: (tab: DetailTab) => void;
  onComponents: () => void;
  onComponent: (item: CatalogEntry) => void;
}) {
  const item = () =>
    componentById.get(props.id()) ?? componentGroups[0];
  const family = () =>
    componentById.get(item().parent ?? "") ?? componentGroups[0];
  const previous = () => {
    const index = pageIndexById.get(family().id) ?? -1;
    return index > 0 ? shownPages[index - 1] : undefined;
  };
  const next = () => {
    const index = pageIndexById.get(family().id) ?? -1;
    return index >= 0 && index < shownPages.length - 1 ? shownPages[index + 1] : undefined;
  };
  const variants = () => familyMembers(family());
  const activeVariant = () => item().id;
  const terminal = isTerminal();

  if (terminal) {
    return (
      <DraftingSheet maxWidth="">
        <View class="gap-2 px-3 py-2">
          <View class="gap-1.5">
            <View class="flex-row flex-wrap items-baseline justify-between gap-2">
              <Text
                class="w-fit cursor-pointer font-mono text-[11px] text-muted-foreground focus:bg-muted focus:text-foreground hover:text-foreground"
                testID="component-breadcrumb-link"
                role="button"
                accessibilityLabel="Components"
                focusable
                onPress={props.onComponents}
              >
                {`:: Components / ${item().family}`}
              </Text>
              <Text class="font-mono text-[11px] text-muted-foreground">
                {`${item().family} · ${family().title}`}
              </Text>
            </View>
            <Text
              role="header"
              accessibilityLevel={1}
              class="font-mono text-sm font-bold tracking-[0.14em] text-foreground"
            >
              {family().title}
            </Text>
            <Text class="font-mono text-[11px] leading-relaxed text-muted-foreground">
              {item().id === family().id
                ? item().description
                : `${item().title} — ${item().description}`}
            </Text>

            {variants().length > 1 ? (
              <View
                role="tablist"
                accessibilityLabel="Component variants"
                class="flex-row flex-wrap gap-1 pt-1"
              >
                {variants().map((variant) => {
                  const active = variant.id === activeVariant();
                  return (
                    <View
                      role="tab"
                      accessibilityLabel={`Variant ${variant.title}`}
                      accessibilityState={{ selected: active }}
                      class={`cursor-pointer px-1.5 py-0.5 font-mono text-[11px] ${
                        active
                          ? "border border-primary bg-primary font-bold text-primary-foreground"
                          : "border border-border bg-card text-muted-foreground hover:text-foreground"
                      }`}
                      onPress={() => props.onComponent(variant)}
                      captureKeys="all"
                      onKeyDown={(event) => {
                        if (!active) return;
                        const up = event.key === "ArrowUp" || event.key === "ArrowLeft";
                        const down = event.key === "ArrowDown" || event.key === "ArrowRight";
                        if (!up && !down) return;
                        const current = variants().findIndex((entry) => entry.id === activeVariant());
                        const delta = up ? -1 : 1;
                        const nextVariant = variants()[(current + delta + variants().length) % variants().length];
                        if (nextVariant) props.onComponent(nextVariant);
                      }}
                    >
                      <Text class="font-mono text-[11px] font-medium">
                        {variant.title}
                      </Text>
                    </View>
                  );
                })}
              </View>
            ) : null}
          </View>

          <View
            class="flex-row items-center gap-4 border-b border-border"
            role="tablist"
            accessibilityLabel="Component documentation"
          >
            {(["preview", "usage", "api"] as DetailTab[]).map((tab) => (
              <View
                role="tab"
                class={`cursor-pointer pb-1.5 ${
                  props.tab() === tab
                    ? "border-b-2 border-primary text-foreground"
                    : "border-b-2 border-transparent text-muted-foreground hover:text-foreground"
                }`}
                accessibilityLabel={`${tab === "preview" ? "Preview" : tab === "usage" ? "Usage" : "API"} tab`}
                accessibilityState={{ selected: props.tab() === tab }}
                onPress={() => props.onTab(tab)}
                captureKeys="all"
                onKeyDown={(event) => {
                  if (!["ArrowLeft", "ArrowRight", "Home", "End"].includes(event.key)) return;
                  const tabs: DetailTab[] = ["preview", "usage", "api"];
                  const current = tabs.indexOf(props.tab());
                  const nextTab =
                    event.key === "Home"
                      ? tabs[0]
                      : event.key === "End"
                        ? tabs[tabs.length - 1]
                        : tabs[(current + (event.key === "ArrowLeft" ? -1 : 1) + tabs.length) % tabs.length];
                  props.onTab(nextTab);
                }}
              >
                <Text class="font-mono text-xs font-bold">
                  {`[${props.tab() === tab ? "x" : " "}] ${tab === "preview" ? "Preview" : tab === "usage" ? "Usage" : "API"}`}
                </Text>
              </View>
            ))}
          </View>

          <View class="flex-row flex-wrap items-center gap-x-4 gap-y-1 border border-border bg-card px-2 py-1.5">
            <Text class="font-mono text-[11px] font-bold tracking-[0.14em] text-primary">
              :: TUI CONTRACT
            </Text>
            <Text class="font-mono text-[11px] text-muted-foreground">
              {`${family().title} · ${variantCountLabel(variants().length)}`}
            </Text>
          </View>
          <View class="flex-row flex-wrap items-center gap-x-4 gap-y-1 px-1">
            <Text class="font-mono text-[11px] text-muted-foreground">Cells 8×16 · keyboard-first focus & Enter</Text>
            <Text class="font-mono text-[11px] text-muted-foreground">semantic tokens · reduced-motion resting frame</Text>
          </View>

          {props.tab() === "preview" ? (
            <View class="min-h-[260px] w-full gap-3" testID="component-preview">
              <ComponentDemo name={() => item().name} />
            </View>
          ) : props.tab() === "usage" ? (
            <View class="gap-3">
              <CodeBlock label={`${item().name}.tsx`} language="tsx">
                {usageFor(item().name)}
              </CodeBlock>
              <CodeBlock label="Install" language="shell">{`cargo add nsh-glyph\n\nnsh add nsh-glyph`}</CodeBlock>
            </View>
          ) : (
            <ApiPanel name={item().name} />
          )}
          <View class="flex-row flex-wrap items-center gap-x-3 gap-y-1 border-t border-border px-1 pt-1.5">
            <Text class="font-mono text-[11px] text-muted-foreground">
              {`${item().name} · ${family().title} · ${item().id === family().id ? "primary variant" : "variant of " + family().title}`}
            </Text>
            <Text class="font-mono text-[11px] text-muted-foreground">
              {`${props.tab() === "preview" ? "Live example in Cells · " : props.tab() === "usage" ? "Usage source · " : "Generated API · "}Tab focus · Enter open · ${modKeyLabel()}+K search`}
            </Text>
          </View>
        </View>

        <View class="flex-row items-center justify-between gap-3 border-t border-border px-3 py-2">
          {previous() ? (
            <View
              class="cursor-pointer gap-0.5 py-0.5 focus:bg-muted focus:text-foreground"
              role="button"
              accessibilityLabel={`Previous ${previous()!.title}`}
              focusable
              onPress={() => {
                const target = previous();
                if (target) props.onComponent(target);
              }}
            >
              <Text class="font-mono text-[11px] text-muted-foreground">
                {"← Previous"}
              </Text>
              <Text class="font-mono text-xs font-bold text-foreground">{previous()!.title}</Text>
            </View>
          ) : (
            <View />
          )}
          {next() ? (
            <View
              class="cursor-pointer items-end gap-0.5 py-0.5 focus:bg-muted focus:text-foreground"
              role="button"
              accessibilityLabel={`Next ${next()!.title}`}
              focusable
              onPress={() => {
                const target = next();
                if (target) props.onComponent(target);
              }}
            >
              <Text class="font-mono text-[11px] text-muted-foreground">
                {"Next →"}
              </Text>
              <Text class="font-mono text-xs font-bold text-foreground">{next()!.title}</Text>
            </View>
          ) : (
            <View />
          )}
        </View>
      </DraftingSheet>
    );
  }

  return (
    <DraftingSheet maxWidth="max-w-[1080px]">
      <View class="gap-8 px-6 py-8 sm:px-8 lg:px-10 lg:py-10">
        {/* Header */}
        <View class="gap-3">
          <Text
            class="w-fit cursor-pointer font-mono text-xs text-muted-foreground hover:text-foreground"
            testID="component-breadcrumb-link"
            role="button"
            accessibilityLabel="Components"
            onPress={props.onComponents}
          >
            {`Components / ${item().family}`}
          </Text>
          <Text
            role="header"
            accessibilityLevel={1}
            class="font-display text-3xl font-bold tracking-tight sm:text-4xl"
          >
            {family().title}
          </Text>
          <Muted class="max-w-[680px]">
            {item().id === family().id
              ? item().description
              : `${item().title} — ${item().description}`}
          </Muted>

          {variants().length > 1 ? (
            <View
              role="tablist"
              accessibilityLabel="Component variants"
              class="flex-row flex-wrap gap-1.5 pt-2"
            >
              {variants().map((variant) => {
                const active = variant.id === activeVariant();
                return (
                  <View
                    role="tab"
                    accessibilityLabel={`Variant ${variant.title}`}
                    accessibilityState={{ selected: active }}
                    class={`px-2.5 py-1 ${
                      active
                        ? "border border-primary bg-primary text-primary-foreground"
                        : "border border-border bg-card text-muted-foreground hover:text-foreground"
                    }`}
                    onPress={() => props.onComponent(variant)}
                    captureKeys="all"
                    onKeyDown={(event) => {
                      if (!active) return;
                      const up = event.key === "ArrowUp" || event.key === "ArrowLeft";
                      const down = event.key === "ArrowDown" || event.key === "ArrowRight";
                      if (!up && !down) return;
                      const current = variants().findIndex((entry) => entry.id === activeVariant());
                      const delta = up ? -1 : 1;
                      const nextVariant = variants()[(current + delta + variants().length) % variants().length];
                      if (nextVariant) props.onComponent(nextVariant);
                    }}
                  >
                    <Text class="font-mono text-xs font-medium">
                      {variant.title}
                    </Text>
                  </View>
                );
              })}
            </View>
          ) : null}
        </View>

        {/* Tabs */}
        <View
          class="flex-row items-center gap-6 border-b border-border"
          role="tablist"
          accessibilityLabel="Component documentation"
        >
          {(["preview", "usage", "api"] as DetailTab[]).map((tab) => (
            <View
              role="tab"
              class={`pb-2.5 ${
                props.tab() === tab
                  ? "border-b-2 border-primary text-foreground"
                  : "border-b-2 border-transparent text-muted-foreground hover:text-foreground"
              }`}
              accessibilityLabel={`${tab === "preview" ? "Preview" : tab === "usage" ? "Usage" : "API"} tab`}
              accessibilityState={{ selected: props.tab() === tab }}
              onPress={() => props.onTab(tab)}
              captureKeys="all"
              onKeyDown={(event) => {
                if (!["ArrowLeft", "ArrowRight", "Home", "End"].includes(event.key)) return;
                const tabs: DetailTab[] = ["preview", "usage", "api"];
                const current = tabs.indexOf(props.tab());
                const nextTab =
                  event.key === "Home"
                    ? tabs[0]
                    : event.key === "End"
                      ? tabs[tabs.length - 1]
                      : tabs[(current + (event.key === "ArrowLeft" ? -1 : 1) + tabs.length) % tabs.length];
                props.onTab(nextTab);
              }}
            >
              <Text class="font-mono text-xs font-semibold">
                {tab === "preview" ? "Preview" : tab === "usage" ? "Usage" : "API"}
              </Text>
            </View>
          ))}
        </View>

        {/* Body */}
        {props.tab() === "preview" ? (
          <View class="min-h-[260px] w-full gap-6" testID="component-preview">
            <ComponentDemo name={() => item().name} />
          </View>
        ) : props.tab() === "usage" ? (
          <View class="gap-5">
            <CodeBlock label={`${item().name}.tsx`} language="tsx">
              {usageFor(item().name)}
            </CodeBlock>
            <CodeBlock label="Install" language="shell">{`cargo add nsh-glyph\n\nnsh add nsh-glyph`}</CodeBlock>
          </View>
        ) : (
          <ApiPanel name={item().name} />
        )}
      </View>

      <DraftingBand />

      {/* Prev / Next */}
      <View class="flex-row items-center justify-between gap-4 px-6 py-6 sm:px-8 lg:px-10">
        {previous() ? (
          <View
            class="cursor-pointer gap-0.5 py-1 hover:opacity-80"
            role="button"
            accessibilityLabel={`Previous ${previous()!.title}`}
            onPress={() => {
              const target = previous();
              if (target) props.onComponent(target);
            }}
          >
            <Text class="font-mono text-xs text-muted-foreground">
              {"<- Previous"}
            </Text>
            <Text class="font-mono text-sm font-bold text-foreground">{previous()!.title}</Text>
          </View>
        ) : (
          <View />
        )}
        {next() ? (
          <View
            class="cursor-pointer items-end gap-0.5 py-1 hover:opacity-80"
            role="button"
            accessibilityLabel={`Next ${next()!.title}`}
            onPress={() => {
              const target = next();
              if (target) props.onComponent(target);
            }}
          >
            <Text class="font-mono text-xs text-muted-foreground">
              {"Next ->"}
            </Text>
            <Text class="font-mono text-sm font-bold text-foreground">{next()!.title}</Text>
          </View>
        ) : (
          <View />
        )}
      </View>
    </DraftingSheet>
  );
}

function Footer(props: { onIntro: () => void; onComponents: () => void; onIcons: () => void }) {
  if (isTerminal()) {
    const showDescription = terminalWide();
    return (
      <View class="w-full border-t border-border bg-card px-3 py-1.5">
        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <View class="flex-row items-center gap-2">
            <Text class="font-mono text-[11px] font-bold text-foreground">NSH GLYPH</Text>
            {showDescription ? (
              <Text class="font-mono text-[11px] text-muted-foreground">
                Native UI components for Rust and TSX on NSH 0.10.
              </Text>
            ) : null}
          </View>
          <View class="flex-row items-center gap-3">
            <Text
              class="cursor-pointer font-mono text-[11px] text-muted-foreground focus:bg-muted focus:text-foreground hover:text-foreground"
              role="button"
              accessibilityLabel="Home"
              focusable
              onPress={props.onIntro}
            >
              Home
            </Text>
            <Text
              class="cursor-pointer font-mono text-[11px] text-muted-foreground focus:bg-muted focus:text-foreground hover:text-foreground"
              role="button"
              accessibilityLabel="Components"
              focusable
              onPress={props.onComponents}
            >
              Components
            </Text>
            <Text
              class="cursor-pointer font-mono text-[11px] text-muted-foreground focus:bg-muted focus:text-foreground hover:text-foreground"
              role="button"
              accessibilityLabel="Pixel Icons"
              focusable
              onPress={props.onIcons}
            >
              Pixel Icons
            </Text>
            <View
              class="cursor-pointer flex-row items-center gap-1 text-muted-foreground"
              role="button"
              accessibilityLabel="GitHub repository"
              focusable
              onPress={() => {
                void openUrl(REPO_URL);
              }}
            >
              <Text class="font-mono text-[11px]">GitHub</Text>
            </View>
            <Text class="font-mono text-[11px] text-muted-foreground">MIT</Text>
          </View>
        </View>
      </View>
    );
  }

  return (
    <View class="w-full border-t border-border bg-card">
      <View class="mx-auto w-full max-w-[1080px] gap-8 px-6 py-10 sm:px-10">
        <View class="flex-row flex-wrap items-start justify-between gap-10">
          <View class="max-w-[340px] gap-2.5">
            <View class="flex-row items-center gap-2.5">
              <Image src={brandIcon} class="h-6 w-6" accessibilityElementsHidden />
              <Text class="font-display text-base font-bold tracking-tight text-foreground">NSH Glyph</Text>
            </View>
            <Text class="font-mono text-xs leading-relaxed text-muted-foreground">
              Native UI components for Rust and TSX on NSH 0.10.
            </Text>
          </View>

          <View class="flex-row flex-wrap gap-12">
            <View class="gap-2">
              <Text class="font-mono text-xs font-bold text-foreground">Docs</Text>
              <Text
                class="cursor-pointer font-mono text-xs text-muted-foreground hover:text-foreground"
                role="button"
                accessibilityLabel="Home"
                onPress={props.onIntro}
              >
                Home
              </Text>
              <Text
                class="cursor-pointer font-mono text-xs text-muted-foreground hover:text-foreground"
                role="button"
                accessibilityLabel="Components"
                onPress={props.onComponents}
              >
                Components
              </Text>
              <Text
                class="cursor-pointer font-mono text-xs text-muted-foreground hover:text-foreground"
                role="button"
                accessibilityLabel="Pixel Icons"
                onPress={props.onIcons}
              >
                Pixel Icons
              </Text>
            </View>

            <View class="gap-2">
              <Text class="font-mono text-xs font-bold text-foreground">Project</Text>
              <View
                class="cursor-pointer flex-row items-center gap-1.5 text-xs text-muted-foreground hover:text-foreground"
                role="button"
                accessibilityLabel="GitHub repository"
                onPress={() => {
                  void openUrl(REPO_URL);
                }}
              >
                <PixelIcon name="github" size="xs" />
                <Text class="font-mono text-xs">GitHub</Text>
              </View>
              <Text
                class="cursor-pointer font-mono text-xs text-muted-foreground hover:text-foreground"
                role="button"
                accessibilityLabel="Issues"
                onPress={() => {
                  void openUrl(`${REPO_URL}/issues`);
                }}
              >
                Issues
              </Text>
              <Text
                class="cursor-pointer font-mono text-xs text-muted-foreground hover:text-foreground"
                role="button"
                accessibilityLabel="MIT License"
                onPress={() => {
                  void openUrl(`${REPO_URL}/blob/main/LICENSE`);
                }}
              >
                MIT License
              </Text>
            </View>
          </View>
        </View>

        <View class="border-t border-border pt-5">
          <Text class="font-mono text-xs text-muted-foreground">
            MIT License · Built with NSH 0.10
          </Text>
        </View>
      </View>
    </View>
  );
}

function App() {
  const initial = readAddress(UrlScheme.url());
  const route = signal<Route>(initial.route);
  const activeBlock = signal<BlockId>(initial.block ?? "saas");
  const selectedId = signal(initial.componentId ?? "button");
  const filter = signal(initial.filter ?? "All");
  const detailTab = signal<DetailTab>(initial.tab ?? "preview");
  const searchOpen = signal(false);
  const navOpen = signal(false);
  const mainScroll: {
    node: null | { scrollTo(options: { x?: number; y?: number; animated?: boolean }): void };
  } = { node: null };
  const toggleSearch = () => searchOpen.update((open) => !open);
  const focusSearch = () => searchOpen.set(true);
  keymap.bind("mod+k", toggleSearch, { overFocused: true });
  if (platform.idiom === "terminal") {
    // Terminals without the kitty keyboard protocol report Ctrl+K instead of
    // Cmd+K on macOS, and a focused control can otherwise consume the key.
    keymap.bind("ctrl+k", focusSearch, { overFocused: true });
  }

  const resetScroll = () => {
    mainScroll.node?.scrollTo({ y: 0, animated: false });
  };
  const remember = (path: string) => {
    UrlScheme.setUrl(addressPath(initial.base, path), { history: "push" });
  };

  const selected = () =>
    componentById.get(selectedId()) ?? componentGroups[0];
  const selectedPage = () =>
    pageById.get(selected().parent ?? "") ??
    pageById.get(selected().id) ??
    shownPages[0];

  const showIntro = () => {
    remember("/");
    resetScroll();
    route.set("intro");
  };
  const showComponents = () => {
    filter.set("All");
    remember("/components");
    resetScroll();
    route.set("components");
  };
  const showIcons = () => {
    remember("/icons");
    resetScroll();
    route.set("icons");
  };
  const showMotion = () => {
    remember("/motion");
    resetScroll();
    route.set("motion");
  };
  const showBlock = (id: BlockId) => {
    remember(`/blocks/${id}`);
    resetScroll();
    activeBlock.set(id);
    route.set("blocks");
  };
  const showBlocks = () => {
    showBlock("saas");
  };
  const showFilter = (family: string) => {
    filter.set(family);
    remember(family === "All" ? "/components" : `/components/${family.toLowerCase()}`);
    resetScroll();
    route.set("components");
  };
  const openComponent = (item: CatalogEntry) => {
    remember(componentPath(item.id, "preview"));
    resetScroll();
    selectedId.set(item.id);
    detailTab.set("preview");
    searchOpen.set(false);
    route.set("component");
  };
  const showTab = (tab: DetailTab) => {
    remember(componentPath(selectedId(), tab));
    resetScroll();
    detailTab.set(tab);
  };

  applyAddress = (url) => {
    const next = readAddress(url);
    route.set(next.route);
    if (next.componentId) selectedId.set(next.componentId);
    if (next.tab) detailTab.set(next.tab);
    if (next.block) activeBlock.set(next.block);
    if (next.route === "components") filter.set(next.filter ?? "All");
    resetScroll();
  };

  const content = () => {
    switch (route()) {
      case "intro":
        return (
          <IntroPage
            onComponents={showComponents}
            onIcons={showIcons}
            onComponent={openComponent}
          />
        );
      case "components":
        return (
          <ComponentsPage
            filter={filter}
            onFilter={showFilter}
            onComponent={openComponent}
            onIntro={showIntro}
          />
        );
      case "component":
        return (
          <ComponentPage
            id={selectedId}
            tab={detailTab}
            onTab={showTab}
            onComponents={showComponents}
            onComponent={openComponent}
          />
        );
      case "icons":
        return (
          <DraftingSheet maxWidth={isTerminal() ? "" : "max-w-[1120px]"}>
            <View class={isTerminal() ? "px-0 py-0" : "px-6 py-8 sm:px-8 lg:px-10"}>
              <IconsPage />
            </View>
          </DraftingSheet>
        );
      case "motion":
        if (isTerminal()) {
          return (
            <DraftingSheet maxWidth="">
              <View class="gap-1.5 border-b border-border px-2 py-2">
                <View class="flex-row flex-wrap items-baseline justify-between gap-2">
                  <Text
                    role="header"
                    accessibilityLevel={1}
                    class="font-mono text-sm font-bold tracking-[0.16em] text-foreground"
                  >
                    :: MOTION LAB
                  </Text>
                  <Text class="font-mono text-[11px] text-muted-foreground">
                    MOTION / INSTRUMENT LAB
                  </Text>
                </View>
                <Text class="font-mono text-[11px] text-muted-foreground">
                  Dot-field motion: one wave function, five laws, no opacity.
                </Text>
              </View>
              <DraftingBand label="00 / live workbench" />
              <View class="w-full min-w-0 px-2 py-2">
                <Motion />
              </View>
            </DraftingSheet>
          );
        }
        return (
          <DraftingSheet maxWidth="max-w-[1120px]">
            <View class="gap-6 px-4 py-6 sm:px-6 sm:py-8 lg:px-8">
              <View class="flex-row flex-wrap items-center gap-2">
                <Text class="font-mono text-xs text-muted-foreground">MOTION</Text>
                <Text class="font-mono text-xs text-muted-foreground">/</Text>
                <Text class="font-mono text-xs text-muted-foreground">INSTRUMENT LAB</Text>
              </View>
              <View class="gap-2 border-b border-border pb-5">
                <Eyebrow>00 / MOTION LAB</Eyebrow>
                <Text role="header" accessibilityLevel={1} class="font-display text-4xl font-bold tracking-tight">
                  Motion
                </Text>
                <Muted class="max-w-[720px]">
                  Dot-field motion: one wave function, five laws, no opacity.
                </Muted>
              </View>
            </View>
            <DraftingBand label="00 / live workbench" />
            <View class="px-4 py-6 sm:px-6 sm:py-8 lg:px-8">
              <Motion />
            </View>
          </DraftingSheet>
        );
      case "blocks": {
        const block = () => GALLERY_BLOCKS.find((item) => item.id === activeBlock()) ?? GALLERY_BLOCKS[0];
        if (isTerminal()) {
          return (
            <DraftingSheet maxWidth="">
              <View class="gap-1.5 border-b border-border px-2 py-2">
                <View class="gap-1">
                  <View class="flex-row flex-wrap items-baseline justify-between gap-2">
                    <Text
                      role="header"
                      accessibilityLevel={1}
                      class="font-mono text-sm font-bold tracking-[0.16em] text-foreground"
                    >
                      :: BLOCKS
                    </Text>
                    <Text class="font-mono text-[11px] text-muted-foreground">
                      FULL-PAGE COMPOSITIONS
                    </Text>
                  </View>
                  <Text class="font-mono text-[11px] text-muted-foreground">
                    {block().description}
                  </Text>
                </View>
                <View class="flex-row flex-wrap gap-1.5">
                  {GALLERY_BLOCKS.map((item) => (
                    <View
                      class={`cursor-pointer border px-2 py-1 focus:bg-muted focus:text-foreground ${
                        item.id === activeBlock()
                          ? "border-primary bg-primary text-primary-foreground"
                          : "border-border bg-card text-muted-foreground hover:text-foreground"
                      }`}
                      role="button"
                      accessibilityLabel={`Block ${item.label}`}
                      accessibilityState={{ selected: item.id === activeBlock() }}
                      focusable
                      onPress={() => showBlock(item.id)}
                    >
                      <Text class="font-mono text-[11px] font-bold">
                        {`${item.id === activeBlock() ? "[x]" : "[ ]"} ${item.label}`}
                      </Text>
                    </View>
                  ))}
                </View>
              </View>
              <DraftingBand label={`${block().title} / Live block`} />
              <View class="w-full min-w-0 bg-background">
                {activeBlock() === "saas" ? <SaasDashboard /> : null}
                {activeBlock() === "ai-agent" ? <AiAgentWorkspace /> : null}
                {activeBlock() === "login" ? <LoginBlock onSwitch={() => showBlock("signup")} /> : null}
                {activeBlock() === "signup" ? <SignupBlock onSwitch={() => showBlock("login")} /> : null}
              </View>
            </DraftingSheet>
          );
        }
        return (
          <DraftingSheet maxWidth="max-w-[1280px]">
            <View class="gap-6 px-4 py-6 sm:px-6 sm:py-8 lg:px-8">
              <View class="flex-row flex-wrap items-center gap-2">
                <Text class="font-mono text-xs text-muted-foreground">BLOCKS</Text>
                <Text class="font-mono text-xs text-muted-foreground">/</Text>
                <Text class="font-mono text-xs text-muted-foreground">
                  FULL-PAGE COMPOSITIONS
                </Text>
              </View>
              <View class="gap-2 border-b border-border pb-5">
                <Eyebrow>01 / BLOCKS</Eyebrow>
                <Text role="header" accessibilityLevel={1} class="font-display text-4xl font-bold tracking-tight">
                  Blocks
                </Text>
                <Muted class="max-w-[720px]">{block().description}</Muted>
              </View>
              <View class="flex-row flex-wrap gap-2">
                {GALLERY_BLOCKS.map((item) => (
                  <View
                    class={`cursor-pointer border px-3 py-2 ${
                      item.id === activeBlock()
                        ? "border-primary bg-primary text-primary-foreground"
                        : "border-border bg-card text-muted-foreground hover:text-foreground"
                    }`}
                    role="button"
                    accessibilityLabel={`Block ${item.label}`}
                    accessibilityState={{ selected: item.id === activeBlock() }}
                    onPress={() => showBlock(item.id)}
                  >
                    <Text class="font-mono text-[11px] font-bold">
                      {item.label}
                    </Text>
                  </View>
                ))}
              </View>
            </View>
            <DraftingBand label={`${block().title} / Live block`} />
            <View class="w-full min-w-0 bg-background">
              {activeBlock() === "saas" ? <SaasDashboard /> : null}
              {activeBlock() === "ai-agent" ? <AiAgentWorkspace /> : null}
              {activeBlock() === "login" ? <LoginBlock onSwitch={() => showBlock("signup")} /> : null}
              {activeBlock() === "signup" ? <SignupBlock onSwitch={() => showBlock("login")} /> : null}
            </View>
          </DraftingSheet>
        );
      }
    }
  };

  const terminalStatus = () => {
    switch (route()) {
      case "intro":
        return "TUI · HOME";
      case "components":
        return `TUI INDEX · ${catalog.length}`;
      case "component":
        return `TUI SPECIMEN · ${selected().title}`;
      case "icons":
        return "TUI · PIXEL ICONS";
      case "motion":
        return "TUI · MOTION LAB";
      case "blocks":
        return "TUI · BLOCKS";
    }
    return "TUI";
  };

  return (
    <Window id="main" title="NSH Glyph">
      <View
        testID={platform.idiom === "terminal" ? "terminal-root" : "gui-root"}
        class="flex-1 flex-col bg-background font-mono text-foreground"
      >
        <Header
          route={route}
          onIntro={showIntro}
          onComponents={showComponents}
          onIcons={showIcons}
          onMotion={showMotion}
          onBlocks={showBlocks}
          onMenu={() => navOpen.set(true)}
          onSearch={() => searchOpen.set(true)}
          onTheme={() => setColorScheme(isDark() ? "light" : "dark")}
          onPalette={() => {
            const index = GALLERY_THEMES.indexOf(galleryTheme());
            const next = GALLERY_THEMES[(index + 1) % GALLERY_THEMES.length];
            galleryTheme.set(next);
            Theme.selectTheme(next);
          }}
        />
        <View class="min-h-0 flex-1 flex-row">
          {route() !== "intro" ? (
            <Sidebar
              route={route}
              selected={() => selectedPage().id}
              onIntro={showIntro}
              onComponents={showComponents}
              onIcons={showIcons}
              onComponent={openComponent}
            />
          ) : null}
          <Scroll
            class="min-w-0 flex-1 bg-background"
            contentOffset={{ y: 0 }}
            ref={(node) => {
              mainScroll.node = node;
            }}
          >
            <View class="min-h-full flex-col justify-between">
              <View
                class={isTerminal() ? "flex-1 px-0" : "flex-1 px-0 sm:px-4 lg:px-6"}
                style={draftingGridStyle()}
              >
                {content}
              </View>
              {!isTerminal() || route() === "intro" ? (
                <Footer onIntro={showIntro} onComponents={showComponents} onIcons={showIcons} />
              ) : null}
            </View>
          </Scroll>
        </View>
        {platform.idiom === "terminal" ? (
          <View
            testID="tui-hint-bar"
            class="h-8 flex-none flex-row items-center justify-between gap-2 border-t border-border bg-card px-3"
          >
            <Text class="font-mono text-[11px] font-bold tracking-[0.14em] text-primary">
              {terminalStatus()}
            </Text>
            <Text class="font-mono text-[11px] text-muted-foreground">
              {`Tab focus · Enter open · ${modKeyLabel()}+K search`}
            </Text>
          </View>
        ) : null}
        <Toaster position="bottomRight" visibleToasts={3} />
        <Dialog open={navOpen()} onOpenChange={(event) => navOpen.set(event.open)}>
          <DialogContent>
            <Sidebar
              mobile
              route={route}
              selected={() => selectedPage().id}
              onIntro={() => {
                showIntro();
                navOpen.set(false);
              }}
              onComponents={() => {
                showComponents();
                navOpen.set(false);
              }}
              onIcons={() => {
                showIcons();
                navOpen.set(false);
              }}
              onComponent={(item) => {
                openComponent(item);
                navOpen.set(false);
              }}
            />
          </DialogContent>
        </Dialog>
        <SearchDialog
          open={searchOpen}
          onChange={(open) => searchOpen.set(open)}
          onSelect={(id) => {
            searchOpen.set(false);
            if (id === "page:intro") return showIntro();
            if (id === "page:components") return showComponents();
            if (id === "page:motion") return showMotion();
            if (id === "page:blocks") return showBlocks();
            if (id.startsWith("component:")) {
              const item = componentById.get(id.slice("component:".length));
              if (item) openComponent(item);
            }
          }}
        />
      </View>
    </Window>
  );
}

mount(() => <App />);
