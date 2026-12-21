import { platform, Scroll, signal, Text, View, windowSize } from "nsh";
import {
  Alert,
  AsciiMeter,
  Avatar,
  Badge,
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
  Stat,
  StatGroup,
  StatusLine,
  Table,
  TableBody,
  TableCaption,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "nsh-glyph";

const NAV_GROUPS: ReadonlyArray<{
  label: string;
  items: ReadonlyArray<{ label: string; icon: string }>;
}> = [
  {
    label: "Workspace",
    items: [
      { label: "Overview", icon: "home" },
      { label: "Projects", icon: "folder" },
      { label: "Analytics", icon: "analytics" },
      { label: "Billing", icon: "credit-card" },
    ],
  },
  {
    label: "Account",
    items: [
      { label: "Team", icon: "users" },
      { label: "Settings", icon: "settings-2" },
    ],
  },
] as const;

const NAV_ITEMS = NAV_GROUPS.flatMap((group) => group.items);

function terminalStatGroupClass(width: number) {
  if (width >= 1200) return "grid w-full min-w-0 grid-cols-4 gap-3";
  if (width >= 560) return "grid w-full min-w-0 grid-cols-2 gap-x-4 gap-y-1";
  return "flex w-full min-w-0 flex-col gap-1";
}

const SECTION_COPY: Record<string, { title: string; description: string }> = {
  Overview: {
    title: "Workspace command center",
    description: "Revenue, product adoption and account health in one terminal-native view.",
  },
  Projects: {
    title: "Project delivery",
    description: "Active builds, owners and seat usage across the workspace.",
  },
  Analytics: {
    title: "Adoption analytics",
    description: "Trends behind revenue, retention and trial conversion.",
  },
  Billing: {
    title: "Plan and billing",
    description: "Cycle usage, seats and renewal history for the Pro workspace.",
  },
  Team: {
    title: "Team and seats",
    description: "Who is in the workspace and what each account can do.",
  },
  Settings: {
    title: "Workspace settings",
    description: "Defaults, security and integrations for Northstar.",
  },
};

type Project = {
  name: string;
  owner: string;
  state: string;
  variant: "accent" | "secondary" | "outline";
  usage: string;
};

const INITIAL_PROJECTS: Project[] = [
  { name: "Atlas billing migration", owner: "Avery", state: "Live", variant: "accent", usage: "72%" },
  { name: "Helix data sync", owner: "Mina", state: "Review", variant: "secondary", usage: "48%" },
  { name: "Orbit onboarding", owner: "Jules", state: "Live", variant: "accent", usage: "91%" },
  { name: "Pulse alerting", owner: "Kai", state: "Paused", variant: "outline", usage: "18%" },
];

const MAX_PROJECTS = 6;

const ACTIVITY: Array<{
  icon: string;
  title: string;
  description: string;
  value: string;
}> = [
  {
    icon: "check",
    title: "Invoice #2048 paid",
    description: "Stripe · 2 min ago",
    value: "$4,800",
  },
  {
    icon: "users",
    title: "Mina Chen joined",
    description: "Seat upgraded to Pro",
    value: "+1",
  },
  {
    icon: "terminal",
    title: "API key rotated",
    description: "Production · 14 min ago",
    value: "Auto",
  },
];

export function SaasDashboard() {
  const section = signal("Overview");
  const projects = signal<Project[]>(INITIAL_PROJECTS);
  const terminal = platform.idiom === "terminal";
  const terminalWide = () => windowSize().width >= 1000;
  const terminalSplit = () => windowSize().width >= 1200;
  const copy = () => SECTION_COPY[section()] ?? SECTION_COPY.Overview;
  const addProject = () => {
    const current = projects();
    if (current.length >= MAX_PROJECTS) {
      showToast("Project limit reached", `The demo workspace holds ${MAX_PROJECTS} projects.`, "warning");
      return;
    }
    const index = current.length + 1;
    projects.set([
      ...current,
      {
        name: `Draft project ${String(index).padStart(2, "0")}`,
        owner: "Avery",
        state: "Draft",
        variant: "outline",
        usage: "0%",
      },
    ]);
    showToast("Project draft created", "Configure the new project next.", "success");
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
          accessibilityLabel="Workspace sections"
          class="flex-none flex-col gap-1.5 border-b border-border bg-card px-2 py-1.5"
        >
          <View class="flex-row flex-wrap items-center justify-between gap-2">
            <View class="flex-row items-center gap-2">
              <Avatar fallback="N" alt="Northstar" />
              <View class="flex-row items-baseline gap-1.5">
                <Text class="font-mono text-[11px] font-bold text-foreground">
                  NORTHSTAR
                </Text>
                <Text class="font-mono text-[11px] text-muted-foreground">
                  Pro workspace
                </Text>
              </View>
              <Badge label="PRO" variant="accent" />
            </View>
            {terminalWide() ? (
              <View class="flex-row items-center gap-2">
                <Text class="font-mono text-[11px] text-muted-foreground">
                  Avery Lin
                </Text>
                <Badge label="Owner" variant="outline" />
              </View>
            ) : null}
          </View>
          <View class="flex-row flex-wrap items-center gap-1">
            {NAV_ITEMS.map((item) => (
              <Button
                label={item.label}
                size="xs"
                variant={section() === item.label ? "default" : "ghost"}
                onPress={() => section.set(item.label)}
              />
            ))}
          </View>
        </View>
      ) : (
        <Sidebar class="hidden w-60 md:flex">
        <SidebarHeader>
          <View class="flex w-full flex-row items-center gap-2">
            <Avatar fallback="N" alt="Northstar" />
            <View class="flex min-w-0 flex-1 flex-col gap-0.5">
              <Text class="truncate font-mono text-[11px] font-bold text-foreground">
                NORTHSTAR
              </Text>
              <Text class="truncate font-mono text-[11px] text-muted-foreground">
                Pro workspace
              </Text>
            </View>
            <Badge label="PRO" variant="accent" />
          </View>
        </SidebarHeader>

        <SidebarContent>
          {NAV_GROUPS.map((group) => (
            <SidebarGroup>
              <SidebarGroupLabel label={group.label} />
              <SidebarGroupContent>
                <SidebarMenu>
                  {group.items.map((item) => (
                    <SidebarMenuItem>
                      <SidebarMenuButton
                        label={item.label}
                        selected={section() === item.label}
                        onPress={() => section.set(item.label)}
                      >
                        <PixelIcon name={item.icon} size="xs" tone="muted" />
                      </SidebarMenuButton>
                    </SidebarMenuItem>
                  ))}
                </SidebarMenu>
              </SidebarGroupContent>
            </SidebarGroup>
          ))}
        </SidebarContent>

        <SidebarFooter>
          <View class="flex w-full flex-row items-center gap-2">
            <Avatar fallback="AL" alt="Avery Lin" />
            <View class="flex min-w-0 flex-1 flex-col gap-0.5">
              <Text class="truncate font-mono text-xs font-bold text-foreground">
                Avery Lin
              </Text>
              <Text class="truncate font-mono text-[11px] text-muted-foreground">
                avery@northstar.dev
              </Text>
            </View>
            <Badge label="Owner" variant="outline" />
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
                  {`SaaS / ${section()}`}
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
                  {copy().title}
                </Text>
                <Text class="max-w-2xl font-mono text-xs leading-relaxed text-muted-foreground">
                  {copy().description}
                </Text>
              </View>
              <View class="flex flex-row flex-wrap items-center gap-2">
                <Button
                  label="Export"
                  variant="outline"
                  size={terminal ? "xs" : "sm"}
                  icon="file-text"
                  onPress={() =>
                    showToast("Export queued", "The workspace snapshot is being prepared.", "info")
                  }
                />
                <Button
                  label="New project"
                  size={terminal ? "xs" : "sm"}
                  icon="plus"
                  disabled={projects().length >= MAX_PROJECTS}
                  onPress={addProject}
                />
              </View>
            </View>

            <Card class={terminal ? "w-full min-w-0" : "w-full"}>
              <CardContent>
                <StatGroup
                  class={
                    terminal ? terminalStatGroupClass(windowSize().width) : undefined
                  }
                >
                  <Stat
                    label="MRR"
                    value="48.2K"
                    unit="USD"
                    note="+18.4% vs last month"
                    tone="accent"
                    display="matrix"
                    class={terminal ? "flex-none" : undefined}
                  />
                  <Stat
                    label="Active seats"
                    value="1,284"
                    note="+42 this week"
                    class={terminal ? "flex-none" : undefined}
                  />
                  <Stat
                    label="Trial conversion"
                    value="6.8"
                    unit="%"
                    note="Goal 7.0%"
                    class={terminal ? "flex-none" : undefined}
                  />
                  <Stat
                    label="Net retention"
                    value="112"
                    unit="%"
                    note="Healthy"
                    tone="muted"
                    class={terminal ? "flex-none" : undefined}
                  />
                </StatGroup>
              </CardContent>
            </Card>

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
                <Card class="w-full">
                  <CardHeader
                    action={
                      <Badge label="Live" variant="accent" dot />
                    }
                  >
                    <CardTitle text="Projects and revenue" />
                    <CardDescription text="Seat expansion is leading this quarter's growth." />
                  </CardHeader>
                  <CardContent>
                    {terminal ? (
                      <View class="w-full min-w-0 flex-col gap-1">
                        <View
                          class="flex-row flex-wrap items-center gap-1"
                          accessibilityLabel="Active projects"
                        >
                          {projects().map((project) => (
                            <View class="w-full min-w-0 flex-row flex-wrap items-center gap-1 border-b border-border py-0.5">
                              <Text class="min-w-0 flex-1 font-mono text-xs font-bold text-foreground">
                                {project.name}
                              </Text>
                              <Badge label={project.state} variant={project.variant} />
                              <Text class="font-mono text-[11px] text-muted-foreground">
                                {`${project.owner} · ${project.usage}`}
                              </Text>
                            </View>
                          ))}
                        </View>
                        <Text class="font-mono text-[11px] text-muted-foreground">
                          {`${projects().length} of ${MAX_PROJECTS} projects · synced 09:48`}
                        </Text>
                      </View>
                    ) : (
                      <Table accessibilityLabel="Active projects">
                        <TableHeader>
                          <TableRow>
                            <TableHead text="Project" />
                            <TableHead text="Owner" />
                            <TableHead text="State" />
                            <TableHead text="Usage" />
                          </TableRow>
                        </TableHeader>
                        <TableBody>
                          {projects().map((project) => (
                            <TableRow>
                              <TableCell text={project.name} />
                              <TableCell text={project.owner} />
                              <TableCell>
                                <Badge label={project.state} variant={project.variant} />
                              </TableCell>
                              <TableCell text={project.usage} />
                            </TableRow>
                          ))}
                        </TableBody>
                        <TableCaption>
                          <Text>{`${projects().length} of ${MAX_PROJECTS} projects · synced 09:48`}</Text>
                        </TableCaption>
                      </Table>
                    )}
                  </CardContent>
                </Card>

                <Card class="w-full">
                  <CardHeader>
                    <CardTitle text="Quarterly revenue pulse" />
                    <CardDescription text="Booked revenue against the $395K target." />
                  </CardHeader>
                  <CardContent>
                    <View class="flex w-full flex-col gap-4">
                      <View class="flex flex-row flex-wrap items-end justify-between gap-3">
                        <View class="flex flex-col gap-1">
                          <Text
                            class={
                              terminal
                                ? "font-mono text-base font-bold tabular-nums text-foreground"
                                : "font-display text-3xl font-bold leading-none tabular-nums text-foreground"
                            }
                          >
                            $284.6K
                          </Text>
                          <Text class="font-mono text-[11px] leading-relaxed text-muted-foreground">
                            Booked this quarter
                          </Text>
                        </View>
                        <Badge label="Live" variant="accent" dot />
                      </View>
                      <AsciiMeter
                        value={72}
                        width={30}
                        style="braille"
                        accessibilityLabel="Quarterly revenue target"
                      />
                      <Progress value={72} accessibilityLabel="Quarterly revenue target" />
                      <View class="flex flex-col gap-2">
                        <StatusLine label="Enterprise" value="$182.4K" tone="success" />
                        <StatusLine label="Self-serve" value="$71.2K" tone="active" />
                        <StatusLine label="Expansion" value="$31.0K" tone="warning" />
                      </View>
                      <Text class="font-mono text-[11px] leading-relaxed text-muted-foreground">
                        72% of the $395K quarterly target
                      </Text>
                    </View>
                  </CardContent>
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
                    <CardTitle text="Plan and usage" />
                    <CardDescription text="Pro plan · renews Jan 12" />
                  </CardHeader>
                  <CardContent>
                    <View class="flex w-full flex-col gap-4">
                      <Progress value={68} accessibilityLabel="Plan usage" />
                      <View class="flex flex-col gap-2">
                        <StatusLine label="Seats" value="12 / 20" tone="active" />
                        <StatusLine label="API calls" value="182k / 250k" tone="success" />
                        <StatusLine label="Retention" value="90 days" tone="muted" />
                      </View>
                    </View>
                  </CardContent>
                  <CardFooter>
                    <View class="flex w-full flex-row flex-wrap items-center justify-between gap-2">
                      <Text class="font-mono text-[11px] leading-relaxed text-muted-foreground">
                        68% used this cycle
                      </Text>
                      <Button
                        label="Manage billing"
                        variant="outline"
                        size="xs"
                        icon="credit-card"
                        onPress={() =>
                          showToast("Billing", "Opening subscription settings.", "info")
                        }
                      />
                    </View>
                  </CardFooter>
                </Card>

                <Card class="w-full">
                  <CardHeader>
                    <CardTitle text="Recent activity" />
                    <CardDescription text="Billing and workspace events." />
                  </CardHeader>
                  <CardContent>
                    <ItemGroup>
                      {ACTIVITY.map((item) => (
                        <Item>
                          <ItemMedia>
                            <PixelIcon name={item.icon} size="sm" tone="muted" />
                          </ItemMedia>
                          <ItemContent>
                            <ItemTitle text={item.title} />
                            <ItemDescription text={item.description} />
                          </ItemContent>
                          <ItemActions>
                            <Text class="font-mono text-xs font-bold text-foreground">
                              {item.value}
                            </Text>
                          </ItemActions>
                        </Item>
                      ))}
                    </ItemGroup>
                  </CardContent>
                </Card>
              </View>
            </View>

            <Alert title="Finish workspace setup" tone="info">
              <Text>
                Connect SSO and invite three teammates before Friday to keep the launch checklist on track.
              </Text>
            </Alert>
          </View>
        </Scroll>
      </SidebarInset>
    </SidebarProvider>
  );
}
