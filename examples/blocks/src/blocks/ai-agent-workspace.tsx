import { Clipboard, platform, Scroll, signal, Text, View, windowSize } from "nsh";
import {
  Alert,
  Attachment,
  Avatar,
  Badge,
  Bubble,
  BubbleContent,
  Button,
  Card,
  CardContent,
  CardDescription,
  CardFooter,
  CardHeader,
  CardTitle,
  Item,
  ItemActions,
  ItemContent,
  ItemDescription,
  ItemGroup,
  ItemMedia,
  ItemTitle,
  Marker,
  MarkerContent,
  Message,
  MessageAvatar,
  MessageContent,
  MessageFooter,
  MessageHeader,
  PixelIcon,
  Progress,
  showToast,
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupContent,
  SidebarGroupLabel,
  SidebarHeader,
  SidebarInset,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarProvider,
  StatusLine,
  Textarea,
  Trace,
  TraceCollapsible,
  TraceCollapsibleContent,
  TraceCollapsibleTrigger,
  TraceDescription,
  TraceIcon,
  TraceLine,
  TraceTitle,
} from "nsh-glyph";

const CONVERSATIONS = [
  { label: "Incident triage", icon: "sparkles" },
  { label: "Release review", icon: "comment" },
  { label: "SQL audit", icon: "comment" },
  { label: "New thread", icon: "plus" },
];

const TOOLS = [
  { label: "Runbooks", icon: "book-open" },
  { label: "Repositories", icon: "code" },
  { label: "Datasets", icon: "analytics" },
  { label: "Agent settings", icon: "ai-settings-3" },
];

const ARTIFACTS = [
  {
    icon: "file-text",
    name: "trace-8421.json",
    description: "4.2 KB · 128 spans",
    kind: "Trace",
  },
  {
    icon: "code",
    name: "checkout.patch",
    description: "+14 / -3 lines",
    kind: "Patch",
  },
  {
    icon: "terminal",
    name: "query.sql",
    description: "3 statements",
    kind: "Query",
  },
];

export function AiAgentWorkspace() {
  const activeConversation = signal("Incident triage");
  const draft = signal("");
  const sentPrompts = signal<Array<{ text: string; time: string }>>([]);
  const approval = signal<"pending" | "approved" | "rejected">("pending");
  const running = () => approval() === "pending";
  const paused = signal(false);
  const attachment = signal<string | null>(null);
  const terminal = platform.idiom === "terminal";
  const terminalWide = () => windowSize().width >= 1000;
  const terminalSplit = () => windowSize().width >= 1200;

  const sendPrompt = () => {
    const text = draft().trim();
    if (!text) {
      showToast("Empty prompt", "Write a request for the agent first.", "warning");
      return;
    }
    sentPrompts.update((items) => [...items, { text, time: "Now" }]);
    draft.set("");
    showToast("Prompt queued", "The agent received your follow-up.", "success");
  };

  const copyPatch = () => {
    void Clipboard.writeText("checkout.pool.max = 16").then(() =>
      showToast("Copied", "The proposed patch is on the clipboard.", "success"),
    );
  };

  const decide = (next: "approved" | "rejected") => {
    approval.set(next);
    if (next === "approved") {
      showToast("Change approved", "The patch entered the release queue.", "success");
    } else {
      showToast("Change rejected", "The agent will keep investigating.", "danger");
    }
  };

  return (
    <SidebarProvider
      class={
        terminal
          ? "w-full min-w-0 flex-col border border-border bg-background"
          : "h-[760px] w-full min-w-0 border border-border bg-background"
      }
    >
      {terminal ? (
        <View
          role="navigation"
          accessibilityLabel="Agent workspace navigation"
          class="flex-none flex-col gap-1.5 border-b border-border bg-card px-2 py-1.5"
        >
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <View class="flex-row items-center gap-2">
              <Avatar fallback="AI" alt="NSH Agent" />
              <View class="flex-row items-baseline gap-1.5">
                <Text class="font-mono text-[11px] font-bold text-foreground">
                  NSH AGENT
                </Text>
                <Text class="font-mono text-[11px] text-muted-foreground">
                  Agent 4 · 32K
                </Text>
              </View>
              <Badge label="Local" variant="outline" />
            </View>
            {terminalWide() ? (
              <Text class="font-mono text-[11px] text-muted-foreground">
                Avery Lin · Operator · allowed
              </Text>
            ) : null}
          </View>
          <View class="flex-row flex-wrap items-center gap-1">
            {CONVERSATIONS.map((item) => (
              <Button
                label={item.label}
                size="xs"
                variant={activeConversation() === item.label ? "default" : "ghost"}
                onPress={() => activeConversation.set(item.label)}
              />
            ))}
          </View>
          <View class="flex-row flex-wrap items-center gap-1">
            {TOOLS.map((item) => (
              <Button
                label={item.label}
                size="xs"
                variant="ghost"
                onPress={() => showToast(item.label, "Tool settings opened.", "info")}
              />
            ))}
          </View>
        </View>
      ) : (
        <Sidebar class="hidden w-60 md:flex">
        <SidebarHeader>
          <View class="flex w-full flex-row items-center gap-2">
            <Avatar fallback="AI" alt="NSH Agent" />
            <View class="flex min-w-0 flex-1 flex-col gap-0.5">
              <Text class="truncate font-mono text-[11px] font-bold text-foreground">
                NSH AGENT
              </Text>
              <Text class="truncate font-mono text-[11px] text-muted-foreground">
                Agent 4 · 32K
              </Text>
            </View>
            <Badge label="Local" variant="outline" />
          </View>
        </SidebarHeader>

        <SidebarContent>
          <SidebarGroup>
            <SidebarGroupLabel label="Conversations" />
            <SidebarGroupContent>
              <SidebarMenu>
                {CONVERSATIONS.map((item) => (
                  <SidebarMenuItem>
                    <SidebarMenuButton
                      label={item.label}
                      selected={activeConversation() === item.label}
                      onPress={() => activeConversation.set(item.label)}
                    >
                      <PixelIcon name={item.icon} size="xs" tone="muted" />
                    </SidebarMenuButton>
                  </SidebarMenuItem>
                ))}
              </SidebarMenu>
            </SidebarGroupContent>
          </SidebarGroup>

          <SidebarGroup>
            <SidebarGroupLabel label="Tools" />
            <SidebarGroupContent>
              <SidebarMenu>
                {TOOLS.map((item) => (
                  <SidebarMenuItem>
                    <SidebarMenuButton
                      label={item.label}
                      onPress={() =>
                        showToast(item.label, "Tool settings opened.", "info")
                      }
                    >
                      <PixelIcon name={item.icon} size="xs" tone="muted" />
                    </SidebarMenuButton>
                  </SidebarMenuItem>
                ))}
              </SidebarMenu>
            </SidebarGroupContent>
          </SidebarGroup>
        </SidebarContent>

        <SidebarFooter>
          <View class="flex w-full flex-row items-center gap-2">
            <Avatar fallback="AL" alt="Avery Lin" />
            <View class="flex min-w-0 flex-1 flex-col gap-0.5">
              <Text class="truncate font-mono text-xs font-bold text-foreground">
                Avery Lin
              </Text>
              <Text class="truncate font-mono text-[11px] text-muted-foreground">
                Operator · allowed
              </Text>
            </View>
          </View>
        </SidebarFooter>
        </Sidebar>
      )}

      <SidebarInset class="min-h-0 min-w-0 flex-1">
        <Scroll class="min-w-0 flex-1" scrollbar={!terminal}>
          <View
            class={
              terminal
                ? "flex w-full min-w-0 flex-col gap-2 bg-background p-2"
                : "flex w-full min-w-0 flex-col gap-5 bg-background p-4 md:p-6"
            }
          >
            <View
              class={
                terminal
                  ? "flex flex-col gap-1"
                  : "flex flex-col gap-3 lg:flex-row lg:items-end lg:justify-between"
              }
            >
              <View class="flex min-w-0 flex-col gap-1.5">
                <Text class="font-mono text-[11px] font-bold text-muted-foreground">
                  {`Agent / Production · ${activeConversation()}`}
                </Text>
                <Text
                  role="header"
                  accessibilityLevel={2}
                  class={
                    terminal
                      ? "font-mono text-base font-bold text-foreground"
                      : "font-display text-2xl font-bold tracking-tight text-foreground"
                  }
                >
                  Checkout latency investigation
                </Text>
                <Text class="max-w-2xl font-mono text-xs leading-relaxed text-muted-foreground">
                  A live agent run with visible reasoning, evidence and guarded actions.
                </Text>
              </View>
              <View class="flex flex-row flex-wrap items-center gap-2">
                <Badge
                  label={
                    !running()
                      ? approval() === "approved"
                        ? "Fix approved"
                        : "Fix rejected"
                      : paused()
                        ? "Agent paused"
                        : "Agent running"
                  }
                  variant={running() && !paused() ? "accent" : "secondary"}
                  dot
                />
                <Button
                  label={paused() ? "Resume" : "Pause"}
                  variant="outline"
                  size={terminal ? "xs" : "sm"}
                  icon={paused() ? "play" : "pause"}
                  onPress={() => {
                    const next = !paused();
                    paused.set(next);
                    if (next) {
                      showToast("Run paused", "The agent is waiting for input.", "warning");
                    } else {
                      showToast("Run resumed", "Continuing the investigation.", "info");
                    }
                  }}
                />
                <Button
                  label="New run"
                  size={terminal ? "xs" : "sm"}
                  icon="plus"
                  onPress={() => showToast("New run", "Starting a clean investigation session.", "info")}
                />
              </View>
            </View>

            <View
              class={
                terminal
                  ? terminalSplit()
                    ? "flex w-full min-w-0 flex-row items-start gap-2"
                    : "w-full min-w-0 flex-col gap-2"
                  : "flex w-full min-w-0 flex-col gap-4 xl:flex-row"
              }
            >
              <View
                class={
                  terminal
                    ? terminalSplit()
                      ? "flex min-w-0 flex-1 flex-col gap-2"
                      : "w-full min-w-0 flex-col gap-2"
                    : "flex min-w-0 flex-1 flex-col gap-4"
                }
              >
                <Card class="w-full min-w-0">
                  <CardHeader action={<Badge label="Live trace" variant="outline" dot />}>
                    <CardTitle text="Investigation transcript" />
                    <CardDescription text="The agent correlates traces, deploys and logs before proposing a change." />
                  </CardHeader>
                  <CardContent>
                    <View
                      class={
                        terminal
                          ? "flex w-full min-w-0 flex-col gap-3"
                          : "flex w-full min-w-0 flex-col gap-4"
                      }
                    >
                      <Marker variant="separator">
                        <MarkerContent text="Session started · 09:41" />
                      </Marker>

                      <Message align="end">
                        <MessageAvatar>
                          <Avatar fallback="AL" alt="Avery Lin" size="sm" />
                        </MessageAvatar>
                        <MessageContent>
                          <Bubble align="end">
                            <BubbleContent>
                              <Text class="text-sm">
                                Checkout p95 jumped from 240 ms to 1.8 s after the 09:12 deploy. Find the cause.
                              </Text>
                            </BubbleContent>
                          </Bubble>
                        </MessageContent>
                      </Message>

                      <Message align="start">
                        <MessageAvatar>
                          <Avatar fallback="AI" alt="NSH Agent" size="sm" />
                        </MessageAvatar>
                        <MessageContent>
                          <MessageHeader text="NSH Agent">
                            <Badge label="Running" variant="accent" dot />
                          </MessageHeader>
                          <Bubble variant="ghost">
                            <BubbleContent>
                              <View class="flex min-w-0 flex-col gap-3">
                                <Text class="text-sm leading-relaxed">
                                  I found a correlation between the new checkout service and database connection saturation.
                                </Text>
                                <Trace>
                                  <TraceLine status="done">
                                    <TraceIcon>
                                      <Text>✓</Text>
                                    </TraceIcon>
                                    <TraceTitle title="Read deployment diff" />
                                    <TraceDescription>
                                      <Text>312 ms</Text>
                                    </TraceDescription>
                                  </TraceLine>
                                  <TraceLine status="done">
                                    <TraceIcon>
                                      <Text>✓</Text>
                                    </TraceIcon>
                                    <TraceTitle title="Queried checkout traces" />
                                    <TraceDescription>
                                      <Text>1.2 s</Text>
                                    </TraceDescription>
                                  </TraceLine>
                                  <TraceLine status="done">
                                    <TraceIcon>
                                      <Text>✓</Text>
                                    </TraceIcon>
                                    <TraceTitle title="Inspected database spans" />
                                    <TraceDescription>
                                      <Text>840 ms</Text>
                                    </TraceDescription>
                                  </TraceLine>
                                  <TraceCollapsible defaultOpen>
                                    <TraceCollapsibleTrigger accessibilityLabel="Root cause evidence">
                                      <TraceLine status="done">
                                        <TraceIcon>
                                          <Text>✓</Text>
                                        </TraceIcon>
                                        <TraceTitle title="Root cause identified" />
                                        <TraceDescription>
                                          <Text>1 evidence</Text>
                                        </TraceDescription>
                                      </TraceLine>
                                    </TraceCollapsibleTrigger>
                                    <TraceCollapsibleContent>
                                      <Alert title="Database pool saturation" tone="warning">
                                        <Text>
                                          checkout.pool.max is still 8 while the deploy doubled concurrent workers.
                                          Connections queue before the 3 s timeout.
                                        </Text>
                                      </Alert>
                                    </TraceCollapsibleContent>
                                  </TraceCollapsible>
                                </Trace>
                              </View>
                            </BubbleContent>
                          </Bubble>
                        </MessageContent>
                      </Message>

                      <Message align="start">
                        <MessageAvatar>
                          <Avatar fallback="AI" alt="NSH Agent" size="sm" />
                        </MessageAvatar>
                        <MessageContent>
                          <MessageHeader text="NSH Agent · proposed fix" />
                          <Bubble variant="ghost">
                            <BubbleContent>
                              <View class="flex min-w-0 flex-col gap-3">
                                <Text class="text-sm leading-relaxed">
                                  Raise the checkout pool to 16 and roll out the change during the next deploy window.
                                </Text>
                                <View
                                  class={
                                    terminal
                                      ? "flex flex-row flex-wrap items-center justify-between gap-2 border border-border bg-muted px-2 py-1"
                                      : "flex flex-row flex-wrap items-center justify-between gap-2 border border-border bg-muted px-3 py-2"
                                  }
                                >
                                  <Text class="font-mono text-xs font-bold text-foreground">
                                    checkout.pool.max = 16
                                  </Text>
                                  <Badge label="Patch" variant="accent" />
                                </View>
                              </View>
                            </BubbleContent>
                          </Bubble>
                          <MessageFooter text="18.4k tokens · 7.2 S">
                            <Button
                              label="Copy"
                              variant="ghost"
                              size="xs"
                              onPress={copyPatch}
                            />
                          </MessageFooter>
                        </MessageContent>
                      </Message>

                      {sentPrompts().map((prompt) => (
                        <Message align="end">
                          <MessageAvatar>
                            <Avatar fallback="AL" alt="Avery Lin" size="sm" />
                          </MessageAvatar>
                          <MessageContent>
                            <Bubble align="end">
                              <BubbleContent>
                                <Text class="text-sm">{prompt.text}</Text>
                              </BubbleContent>
                            </Bubble>
                            <MessageFooter text={prompt.time} />
                          </MessageContent>
                        </Message>
                      ))}
                    </View>
                  </CardContent>
                  <CardFooter>
                    <View
                      class={
                        terminal
                          ? "w-full flex-col gap-2"
                          : "flex w-full flex-col gap-3"
                      }
                    >
                      {attachment() ? (
                        <Attachment
                          name={attachment()!}
                          meta="Trace · ready to send"
                          glyph="TRC"
                          status="ready"
                        >
                          <Button
                            label="Remove"
                            variant="ghost"
                            size="xs"
                            onPress={() => {
                              attachment.set(null);
                              showToast("Attachment removed", "It will not be sent with the prompt.", "info");
                            }}
                          />
                        </Attachment>
                      ) : null}
                      <Textarea
                        value={draft()}
                        placeholder="Ask the agent to inspect a trace, run a query or propose a fix…"
                        accessibilityLabel="Message the agent"
                        class={terminal ? "min-h-[48px]" : undefined}
                        onChange={(event) => draft.set(event.value)}
                      />
                      <View class="flex flex-row flex-wrap items-center gap-2">
                        <Button
                          label="Attach"
                          variant="ghost"
                          size="xs"
                          icon="attachment"
                          onPress={() => {
                            const next =
                              attachment() === "checkout-trace.json"
                                ? "checkout.patch"
                                : "checkout-trace.json";
                            attachment.set(next);
                            showToast("Attachment added", `${next} is ready to send.`, "success");
                          }}
                        />
                        <Badge label="Tools on" variant="outline" />
                        <View class="flex-1" />
                        <Button
                          label="Send"
                          size={terminal ? "xs" : "sm"}
                          icon="send"
                          onPress={sendPrompt}
                        />
                      </View>
                    </View>
                  </CardFooter>
                </Card>
              </View>

              <View
                class={
                  terminal
                    ? terminalSplit()
                      ? "flex w-80 min-w-0 flex-col gap-2"
                      : "w-full min-w-0 flex-col gap-2"
                    : "flex w-full flex-col gap-4 xl:w-80"
                }
              >
                <Card class="w-full">
                  <CardHeader>
                    <CardTitle text="Run context" />
                    <CardDescription text="Execution bounds, budget and enabled tools." />
                  </CardHeader>
                  <CardContent>
                    <View class="flex w-full flex-col gap-4">
                      <View class="flex flex-col gap-2">
                        <StatusLine label="Workspace" value="Production" tone="success" />
                        <StatusLine label="Model" value="NSH Agent 4" tone="active" />
                        <StatusLine label="Budget" value="62% used" tone="warning" />
                      </View>
                      <Progress value={62} accessibilityLabel="Agent budget" />
                      <View class="flex flex-row flex-wrap items-center gap-2">
                        <Badge label="Read only" variant="outline" />
                        <Badge label="4 tools" variant="secondary" />
                      </View>
                    </View>
                  </CardContent>
                  <CardFooter>
                    <View class="flex w-full flex-row flex-wrap items-center justify-between gap-2">
                      <Text class="font-mono text-[11px] leading-relaxed text-muted-foreground">
                        Writes stay gated until approval
                      </Text>
                      <Button
                        label="Open trace"
                        variant="outline"
                        size="xs"
                        icon="terminal"
                        onPress={() => showToast("Trace", "Opening the raw span inspector.", "info")}
                      />
                    </View>
                  </CardFooter>
                </Card>

                <Card class="w-full">
                  <CardHeader>
                    <CardTitle text="Artifacts" />
                    <CardDescription text="Evidence collected during this run." />
                  </CardHeader>
                  <CardContent>
                    <ItemGroup>
                      {ARTIFACTS.map((artifact) => (
                        <Item>
                          <ItemMedia>
                            <PixelIcon name={artifact.icon} size="sm" tone="muted" />
                          </ItemMedia>
                          <ItemContent>
                            <ItemTitle text={artifact.name} />
                            <ItemDescription text={artifact.description} />
                          </ItemContent>
                          <ItemActions>
                            <Badge label={artifact.kind} variant="outline" />
                          </ItemActions>
                        </Item>
                      ))}
                    </ItemGroup>
                  </CardContent>
                </Card>

                <Card class="w-full">
                  <CardHeader>
                    <CardTitle text="Guardrails" />
                    <CardDescription text="Production writes require a human decision." />
                  </CardHeader>
                  <CardContent>
                    {approval() === "pending" ? (
                      <Alert title="Approval required" tone="warning">
                        <Text>
                          The agent wants to raise checkout.pool.max from 8 to 16 and redeploy.
                        </Text>
                      </Alert>
                    ) : approval() === "approved" ? (
                      <Alert title="Fix approved" tone="success">
                        <Text>checkout.pool.max = 16 entered the release queue for the next deploy window.</Text>
                      </Alert>
                    ) : (
                      <Alert title="Fix rejected" tone="danger">
                        <Text>The agent will keep investigating and propose a narrower change.</Text>
                      </Alert>
                    )}
                  </CardContent>
                  <CardFooter>
                    <View class="flex w-full flex-row flex-wrap items-center gap-2">
                      <Button
                        label="Reject"
                        variant="outline"
                        size="xs"
                        disabled={!running()}
                        onPress={() => decide("rejected")}
                      />
                      <Button
                        label="Approve fix"
                        size="xs"
                        icon="check"
                        disabled={!running()}
                        onPress={() => decide("approved")}
                      />
                    </View>
                  </CardFooter>
                </Card>
              </View>
            </View>
          </View>
        </Scroll>
      </SidebarInset>
    </SidebarProvider>
  );
}
