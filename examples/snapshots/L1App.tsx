import { host, mount, Text, View } from "nsh";
import { Theme } from "nsh-glyph";

import type { SnapshotComponent, Theme as SnapshotTheme } from "./src/l1-matrix";
import {
  l1Component,
  l1State,
  setL1Scenario,
} from "./src/l1-scenario";
import { L1Specimen } from "./src/l1-specimen";

function App() {
  host.on("l1:scenario", (payload) => {
    const data = payload as {
      component?: SnapshotComponent;
      state?: string;
      theme?: SnapshotTheme;
    };
    if (data.theme) {
      Theme.selectTheme(data.theme === "mono" ? "monochrome" : "ascii");
    }
    if (data.component && data.state && data.theme) {
      setL1Scenario(data.component, data.state, data.theme);
    }
  });
  return (
    <View class="h-full w-full flex-col gap-4 bg-background p-5 text-foreground">
      <Text
        testID="l1-header"
        class="font-mono text-[11px] font-bold text-muted-foreground"
      >
        {() =>
          `:: L1 SNAPSHOT ${l1Component().toUpperCase()} / ${l1State().toUpperCase()}`
        }
      </Text>
      <View class="w-full flex-1 flex-col gap-4">
        <L1Specimen />
      </View>
    </View>
  );
}

mount(() => <App />);
