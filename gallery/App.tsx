import { mount, Scroll, signal, Text, View } from "nsh";
import {
  Action,
  ActionRow,
  Check,
  Choice,
  ChoiceRow,
  Field,
  Grid,
  Key,
  KeyHints,
  Label,
  Log,
  Meter,
  Partition,
  Rule,
  Spark,
  Status,
  StatusBar,
  Tabs,
  setFidelity,
  type Column,
} from "nsh-ascii";

const columns: readonly Column[] = [
  { title: "NAME", width: 14 },
  { title: "STATE", width: 10 },
  { title: "CPU", width: 5, align: "end" },
  { title: "MEM", width: 5, align: "end" },
];

const rows = [
  { cells: ["api-1", "online", "12%", "38%"] },
  { cells: ["worker-7", "degraded", "88%", "71%"], tone: "warning" as const, active: true },
  { cells: ["cache-a", "online", "4%", "22%"] },
  { cells: ["cron-2", "offline", "—", "—"], tone: "danger" as const },
];

const tabs = [
  { value: "overview", title: "OVERVIEW" },
  { value: "logs", title: "LOGS", meta: "12" },
  { value: "config", title: "CONFIG" },
];

function App() {
  setFidelity("unicode");
  const tab = signal("overview");
  const name = signal("");
  const verbose = signal(true);
  const compact = signal(false);
  const mode = signal("fast");
  return (
    <View class="flex-1 bg-background">
      <Scroll class="flex-1" contentClass="p-4 gap-3">
      <Tabs items={tabs} value={tab()} onValueChange={(value) => tab.set(value)} />
      <Partition title="STATUS" meta="3 nodes" ink="strong">
        <Rule label="uptime" />
        <Label>{"> all systems nominal"}</Label>
        <Label tone="muted">{"12d 04:31 since last restart"}</Label>
        <Label tone="faint">{"load 0.42 0.38 0.31"}</Label>
      </Partition>
      <Partition title="RESOURCES">
        <Meter value={0.62} label="cpu" reading="62%" />
        <Meter value={0.38} label="mem" reading="38%" tone="success" />
        <Meter value={0.86} label="disk" reading="86%" tone="warning" />
        <Spark values={[3, 5, 4, 8, 12, 9, 14, 11, 16, 13]} label="rps" reading="13/s" />
      </Partition>
      <Partition title="NODES" meta="4 / 6 up">
        <Grid columns={columns} rows={rows} footer="1 selected · [space] toggle · [enter] open" />
      </Partition>
      <Partition title="SETTINGS">
        <Check checked={verbose()} onChange={(e) => verbose.set(e.checked)}>verbose output</Check>
        <Check checked={compact()} onChange={(e) => compact.set(e.checked)}>compact rows</Check>
        <ChoiceRow>
          <Choice checked={mode() === "fast"} onChange={() => mode.set("fast")}>fast</Choice>
          <Choice checked={mode() === "safe"} onChange={() => mode.set("safe")}>safe</Choice>
        </ChoiceRow>
        <ActionRow>
          <Action variant="primary" onPress={() => {}}>SAVE</Action>
          <Action onPress={() => {}} glyph=">" onPressUp={() => {}}>RUN</Action>
          <Action variant="quiet" onPress={() => {}}>CANCEL</Action>
          <Action variant="danger" onPress={() => {}} disabled>PURGE</Action>
        </ActionRow>
        <Status tone="success">online</Status>
        <Status tone="warning" mark="ring">degraded</Status>
      </Partition>
      <Field prompt=">" label="filter" value={name()} onChange={(e) => name.set(e.value)} hint="3 of 12" />
      <Partition title="EVENTS" meta="last 5">
        <Log
          atWidth={8}
          sourceWidth={6}
          entries={[
            { at: "12:04:31", source: "api", message: "GET /health 200 in 4ms" },
            { at: "12:04:29", source: "warn", message: "worker-7 queue depth above 80", tone: "warning" },
            { at: "12:04:12", source: "cron", message: "compaction finished, 1.2 GiB reclaimed", tone: "success" },
            { at: "12:03:58", source: "api", message: "POST /v1/jobs 202 in 11ms" },
            { at: "12:03:41", source: "err", message: "cron-2 lost heartbeat, restarted", tone: "danger" },
          ]}
          footer="5 of 1,204 · [f] follow · [/] filter"
        />
      </Partition>
      </Scroll>
      <StatusBar
        mode="NORMAL"
        items={[
          { label: "cpu", value: "62%" },
          { label: "mem", value: "38%" },
          { label: "nodes", value: "3 / 6", tone: "warning" },
        ]}
        trailing="12:04:33 UTC"
      />
    </View>
  );
}

mount(App);
