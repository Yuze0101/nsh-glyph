import { host, mount, Text, View } from "nsh";
import { Theme } from "nsh-glyph";

import { scenarioComponent, scenarioState, setScenario } from "./src/scenario";
import type { SnapshotComponent, SnapshotState, Theme as SnapshotTheme } from "./src/matrix";
import { Specimen } from "./src/specimen";

function App() {
  host.on("l0:scenario", (payload) => {
    const data = payload as {
      component?: SnapshotComponent;
      state?: SnapshotState;
      theme?: SnapshotTheme;
    };
    if (data.theme) {
      Theme.selectTheme(data.theme === "mono" ? "monochrome" : "ascii");
    }
    if (data.component && data.state && data.theme) {
      setScenario(data.component, data.state, data.theme);
    }
  });
  return (
    <View class="h-full w-full flex-col gap-4 bg-background p-5 text-foreground">
      <Text
        testID="l0-header"
        class="font-mono text-[11px] font-bold text-muted-foreground"
      >
        {() =>
          `:: L0 SNAPSHOT ${scenarioComponent().toUpperCase()} / ${scenarioState().toUpperCase()}`
        }
      </Text>
      <View class="w-full flex-1 flex-col gap-4">
        <Specimen />
      </View>
    </View>
  );
}

mount(() => <App />);
