import {
  colorScheme,
  mount,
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
import { Badge, Button, Toaster } from "nsh-glyph";

import { AiAgentWorkspace } from "./src/blocks/ai-agent-workspace";
import { LoginBlock, SignupBlock } from "./src/blocks/auth";
import { SaasDashboard } from "./src/blocks/saas-dashboard";

type BlockId = "saas" | "ai-agent" | "login" | "signup";

const BLOCKS: Array<{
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

function blockPath(id: BlockId) {
  return `/blocks/${id}`;
}

function readBlockAddress(url: string | null): BlockId {
  const path = (url ?? "")
    .replace(/^[a-zA-Z][a-zA-Z0-9+.-]*:\/\/[^/]*/, "")
    .split("#")[0]
    .split("?")[0]
    .replace(/^\/+|\/+$/g, "");
  const segment = path.split("/").filter(Boolean).pop();
  if (segment === "ai-agent" || segment === "ai") return "ai-agent";
  if (segment === "login") return "login";
  if (segment === "signup" || segment === "register") return "signup";
  return "saas";
}

let applyAddress: ((url: string) => void) | null = null;
UrlScheme.on("change", (change) => applyAddress?.(change.url));

function App() {
  const active = signal<BlockId>(readBlockAddress(UrlScheme.url()));
  const contentScroll: {
    node: null | { scrollTo(options: { x?: number; y?: number; animated?: boolean }): void };
  } = { node: null };
  const isDark = () => colorScheme() === "dark";
  const current = () => BLOCKS.find((block) => block.id === active()) ?? BLOCKS[0];
  const terminal = platform.idiom === "terminal";
  const terminalWide = () => windowSize().width >= 1000;
  const resetScroll = () => {
    contentScroll.node?.scrollTo({ y: 0, animated: false });
  };
  const step = (delta: number) => {
    const index = BLOCKS.findIndex((block) => block.id === active());
    openBlock(BLOCKS[(index + delta + BLOCKS.length) % BLOCKS.length].id);
  };

  const openBlock = (id: BlockId) => {
    active.set(id);
    UrlScheme.setUrl(blockPath(id), { history: "push" });
    resetScroll();
  };

  applyAddress = (url) => {
    active.set(readBlockAddress(url));
    resetScroll();
  };

  return (
    <Window id="main" title="NSH Glyph Blocks">
      <View class="flex h-full min-h-0 w-full flex-col bg-background font-mono text-foreground">
        {terminal ? (
          <View class="flex-none flex-col gap-1.5 border-b border-border bg-background px-2 py-1.5">
            <View class="flex-row flex-wrap items-center justify-between gap-2">
              <View class="flex-row items-baseline gap-2">
                <Badge label="NSH GLYPH" variant="accent" />
                <Text
                  role="header"
                  accessibilityLevel={1}
                  class="font-mono text-sm font-bold tracking-[0.18em] text-foreground"
                >
                  BLOCKS
                </Text>
                <Text class="font-mono text-[11px] text-muted-foreground">
                  {`${current().title} / 4`}
                </Text>
              </View>
              <Button
                label={isDark() ? "Light" : "Dark"}
                size="xs"
                variant="outline"
                icon={isDark() ? "sun" : "moon"}
                onPress={() => setColorScheme(isDark() ? "light" : "dark")}
              />
            </View>
            <View class="flex-row flex-wrap items-center gap-1">
              {BLOCKS.map((block) => (
                <Button
                  label={block.label}
                  size="xs"
                  variant={active() === block.id ? "default" : "ghost"}
                  onPress={() => openBlock(block.id)}
                />
              ))}
            </View>
            {terminalWide() ? (
              <Text class="font-mono text-[11px] leading-relaxed text-muted-foreground">
                {current().description}
              </Text>
            ) : null}
          </View>
        ) : (
          <>
            <View class="flex flex-row flex-wrap items-center justify-between gap-3 border-b border-border bg-card px-4 py-3">
              <View class="flex min-w-0 flex-row items-center gap-3">
                <Badge label="NSH GLYPH" variant="accent" />
                <Text class="font-display text-lg font-bold tracking-tight text-foreground">
                  BLOCKS
                </Text>
                <Text class="hidden font-mono text-[11px] leading-relaxed text-muted-foreground md:block">
                  Full-page compositions built from existing components.
                </Text>
              </View>
              <View class="flex flex-row items-center gap-2">
                <Text class="hidden font-mono text-[11px] font-bold text-muted-foreground sm:block">
                  {`${current().title} / 4`}
                </Text>
                <Text class="hidden font-mono text-[11px] text-muted-foreground lg:block">
                  {blockPath(active())}
                </Text>
                <Button
                  label={isDark() ? "Light" : "Dark"}
                  size="sm"
                  variant="outline"
                  icon={isDark() ? "sun" : "moon"}
                  onPress={() => setColorScheme(isDark() ? "light" : "dark")}
                />
              </View>
            </View>

            <View class="flex flex-row flex-wrap items-center justify-between gap-3 border-b border-border bg-muted px-4 py-2">
              <View class="flex flex-row flex-wrap items-center gap-2">
                {BLOCKS.map((block) => (
                  <Button
                    label={block.label}
                    size="sm"
                    variant={active() === block.id ? "default" : "ghost"}
                    onPress={() => openBlock(block.id)}
                  />
                ))}
              </View>
              <Text class="max-w-md truncate font-mono text-[11px] leading-relaxed text-muted-foreground">
                {current().description}
              </Text>
            </View>
          </>
        )}

        <Scroll
          class="min-h-0 flex-1 bg-background"
          scrollbar={!terminal}
          ref={(node) => {
            contentScroll.node = node;
          }}
        >
          <View class="flex w-full min-w-0 flex-col bg-background">
            {active() === "saas" ? <SaasDashboard /> : null}
            {active() === "ai-agent" ? <AiAgentWorkspace /> : null}
            {active() === "login" ? <LoginBlock onSwitch={() => openBlock("signup")} /> : null}
            {active() === "signup" ? <SignupBlock onSwitch={() => openBlock("login")} /> : null}
          </View>
        </Scroll>
        {terminal ? (
          <View class="h-8 flex-none flex-row items-center justify-between gap-2 border-t border-border bg-card px-2">
            <View class="flex-row items-center gap-1">
              <Button label="Prev" variant="ghost" size="xs" onPress={() => step(-1)} />
              <Button label="Next" variant="ghost" size="xs" onPress={() => step(1)} />
              <Text class="font-mono text-[11px] font-bold text-primary">
                {`${BLOCKS.findIndex((block) => block.id === active()) + 1} / ${BLOCKS.length}`}
              </Text>
            </View>
            <Text class="font-mono text-[11px] text-muted-foreground">
              Tab focus · Enter open
            </Text>
          </View>
        ) : (
          <View class="flex flex-row items-center justify-between gap-3 border-t border-border bg-card px-4 py-2">
            <Button label="<- Previous" variant="ghost" size="xs" onPress={() => step(-1)} />
            <Text class="font-mono text-[11px] text-muted-foreground">
              {`${BLOCKS.findIndex((block) => block.id === active()) + 1} / ${BLOCKS.length}`}
            </Text>
            <Button label="Next ->" variant="ghost" size="xs" onPress={() => step(1)} />
          </View>
        )}
      </View>
      <Toaster position="bottomRight" visibleToasts={2} />
    </Window>
  );
}

mount(() => <App />);
