import { Text, View } from "nsh";
import {
  Button,
  Checkbox,
  Dialog,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
  Input,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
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
  Toast,
} from "nsh-glyph";

import type { SnapshotState } from "./matrix";
import { scenarioComponent, scenarioState, scenarioTheme } from "./scenario";

const HINT = "font-mono text-[11px] text-muted-foreground";
const ERROR = "font-mono text-[11px] text-destructive";

function buttonSpecimen(state: SnapshotState) {
  const disabled = state === "disabled";
  return (
    <View class="w-full flex-row flex-wrap items-center gap-3">
      <Button testID="l0-target" label="Run audit" disabled={disabled} />
      <Button label="Cancel" variant="outline" disabled={disabled} />
    </View>
  );
}

function inputSpecimen(state: SnapshotState) {
  const disabled = state === "disabled";
  const invalid = state === "invalid";
  const filled = disabled || invalid;
  return (
    <View class="w-full max-w-[420px] flex-col gap-2">
      <Text class="font-mono text-xs font-bold text-foreground">
        Repository path
      </Text>
      <Input
        testID="l0-target"
        defaultValue={filled ? "src/components/workspace" : ""}
        placeholder="src/components"
        disabled={disabled}
        invalid={invalid}
        accessibilityLabel="Repository path"
      />
      <Text class={invalid ? ERROR : HINT}>
        {invalid
          ? "Path does not exist in this workspace."
          : "Relative to the project root."}
      </Text>
    </View>
  );
}

function checkboxSpecimen(state: SnapshotState) {
  const checked =
    state === "selected" || state === "invalid" || state === "disabled";
  const invalid = state === "invalid";
  return (
    <View class="w-full max-w-[420px] flex-col gap-2">
      <Checkbox
        testID="l0-target"
        label="Run checks in parallel"
        checked={checked}
        disabled={state === "disabled"}
        invalid={invalid}
      />
      <Text class={invalid ? ERROR : HINT}>
        {invalid
          ? "Parallel checks require a build target."
          : "Uses four worker threads."}
      </Text>
    </View>
  );
}

function selectSpecimen(state: SnapshotState) {
  const disabled = state === "disabled";
  const invalid = state === "invalid";
  const selected = state === "selected" || invalid;
  return (
    <View class="w-full max-w-[320px] flex-col gap-2">
      <Select
        defaultValue={selected ? "review" : undefined}
        placeholder="Choose a profile"
        disabled={disabled}
      >
        <SelectTrigger invalid={invalid} accessibilityLabel="Profile">
          <SelectValue placeholder="Choose a profile" />
        </SelectTrigger>
        <SelectContent testID="l0-target">
          <SelectItem value="quick" title="Quick" />
          <SelectItem value="review" title="Review" />
          <SelectItem value="strict" title="Strict" />
        </SelectContent>
      </Select>
      <Text class={invalid ? ERROR : HINT}>
        {invalid
          ? "Select a profile before running."
          : "Profile for this workspace."}
      </Text>
    </View>
  );
}

function dialogSpecimen(state: SnapshotState) {
  const disabled = state === "disabled";
  return (
    <Dialog open>
      <DialogContent>
        <DialogHeader>
          <DialogTitle text="Archive build 042?" />
          <DialogDescription text="The build stays available in local history." />
        </DialogHeader>
        <View class="flex-col gap-1">
          <Text class="font-mono text-xs text-foreground">
            dist/ · 214 files · 38.4 MB
          </Text>
          <Text class={HINT}>
            Archive keeps the transcript and marks the build read-only.
          </Text>
        </View>
        <DialogFooter>
          <DialogClose
            button={<Button label="Cancel" variant="outline" size="sm" />}
          />
          <DialogClose
            button={
              <Button
                testID="l0-target"
                label="Archive"
                size="sm"
                disabled={disabled}
              />
            }
          />
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function tabsSpecimen(state: SnapshotState) {
  const selected = state === "selected";
  const disabled = state === "disabled";
  return (
    <Tabs defaultValue={selected ? "review" : "overview"}>
      <TabsList accessibilityLabel="Build sections">
        <TabsTrigger value="overview" label="Overview" />
        <TabsTrigger testID="l0-target" value="review" label="Review" />
        <TabsTrigger value="diff" label="Diff" disabled={disabled} />
      </TabsList>
      <TabsContent value="overview">
        <Text class={HINT}>3 checks passed · 0 failed · 12.4s</Text>
      </TabsContent>
      <TabsContent value="review">
        <Text class={HINT}>2 files changed · +24 −6</Text>
      </TabsContent>
      <TabsContent value="diff">
        <Text class={HINT}>No open diff.</Text>
      </TabsContent>
    </Tabs>
  );
}

function tableSpecimen(state: SnapshotState) {
  const selected = state === "selected";
  return (
    <Table accessibilityLabel="Build jobs">
      <TableHeader>
        <TableRow>
          <TableHead text="ID" />
          <TableHead text="Module" />
          <TableHead text="State" />
        </TableRow>
      </TableHeader>
      <TableBody>
        <TableRow>
          <TableCell text="001" />
          <TableCell text="core" />
          <TableCell text="done" />
        </TableRow>
        <TableRow testID="l0-target" selected={selected}>
          <TableCell text="002" />
          <TableCell text="ascii" />
          <TableCell text="running" />
        </TableRow>
        <TableRow>
          <TableCell text="003" />
          <TableCell text="forms" />
          <TableCell text="queued" />
        </TableRow>
      </TableBody>
    </Table>
  );
}

function toastSpecimen() {
  return (
    <View class="w-full max-w-[420px]">
      <Toast
        title="Run complete"
        description="3 files changed · 1 warning"
        action={
          <Button
            testID="l0-target"
            label="Undo"
            variant="outline"
            size="xs"
          />
        }
      />
    </View>
  );
}

function specimenFor(component: string, state: SnapshotState) {
  switch (component) {
    case "button":
      return buttonSpecimen(state);
    case "input":
      return inputSpecimen(state);
    case "checkbox":
      return checkboxSpecimen(state);
    case "select":
      return selectSpecimen(state);
    case "dialog":
      return dialogSpecimen(state);
    case "tabs":
      return tabsSpecimen(state);
    case "table":
      return tableSpecimen(state);
    case "toast":
      return toastSpecimen();
    default:
      return null;
  }
}

export function Specimen() {
  return (
    <View class="w-full flex-1 flex-col gap-4">
      {() => {
        // Reading the theme remounts the specimen on every capture, including
        // theme switches, so keyboard focus and transient state never leak
        // from one frame into the next.
        scenarioTheme();
        return specimenFor(scenarioComponent(), scenarioState());
      }}
    </View>
  );
}
