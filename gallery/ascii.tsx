import { mount, signal, View } from "nsh";
import { Check, Grid, Label, Meter, Partition, Rule, setFidelity } from "nsh-ascii";

const columns = [
  { title: "NAME", width: 14 },
  { title: "STATE", width: 10 },
];

const rows = [{ cells: ["api-1", "online"] }];

function App() {
  setFidelity("ascii");
  const on = signal(true);
  return (
    <View class="flex-1 bg-background" style={{ padding: 16, gap: 12 }}>
      <Partition title="STATUS" ink="strong">
        <Rule label="uptime" />
        <Label>{"> all systems nominal"}</Label>
        <Meter value={0.62} label="cpu" reading="62%" />
        <Check checked={on()} onChange={(e) => on.set(e.checked)}>verbose</Check>
        <Grid columns={columns} rows={rows} />
      </Partition>
    </View>
  );
}

mount(App);
