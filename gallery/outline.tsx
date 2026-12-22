import { mount, View } from "nsh";
import { Outline, Partition } from "nsh-ascii";

function App() {
  return (
    <View class="flex-1 bg-background" style={{ padding: 16 }}>
      <Partition title="FILES" style={{ height: 240 }}>
        <Outline
          defaultExpanded={["docs"]}
          defaultSelected="readme"
          items={[
            {
              id: "docs",
              label: "docs",
              children: [
                { id: "design", label: "DESIGN.md" },
                { id: "readme", label: "README.md" },
              ],
            },
            {
              id: "src",
              label: "src",
              children: [
                { id: "main", label: "main.ts" },
                { id: "theme", label: "theme.ts" },
              ],
            },
          ]}
        />
      </Partition>
    </View>
  );
}

mount(App);
