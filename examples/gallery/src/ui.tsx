import type { JSX } from "nsh";
import { colorScheme, Text, View } from "nsh";
import { AsciiFrame, Badge, DotDigits } from "nsh-glyph";

/** Subtle 2H graphite drafting-paper grid for the Gallery viewport canvas. */
export function draftingGridStyle() {
  const dark = colorScheme() === "dark";
  const minor = dark ? "rgba(242, 242, 238, 0.045)" : "rgba(20, 20, 18, 0.045)";
  const major = dark ? "rgba(242, 242, 238, 0.09)" : "rgba(20, 20, 18, 0.085)";
  return {
    backgroundImage: [
      `repeating-linear-gradient(90deg, ${minor} 0px, ${minor} 1px, transparent 1px, transparent 32px)`,
      `repeating-linear-gradient(180deg, ${minor} 0px, ${minor} 1px, transparent 1px, transparent 32px)`,
      `repeating-linear-gradient(90deg, ${major} 0px, ${major} 1px, transparent 1px, transparent 160px)`,
      `repeating-linear-gradient(180deg, ${major} 0px, ${major} 1px, transparent 1px, transparent 160px)`,
    ].join(", "),
  };
}

/** 45-degree architectural pencil hatching pattern (Zed-style drafting shade). */
export function draftingHatchStyle(spacing = 8) {
  const dark = colorScheme() === "dark";
  const line = dark ? "rgba(242, 242, 238, 0.095)" : "rgba(20, 20, 18, 0.085)";
  return {
    backgroundImage: `repeating-linear-gradient(-45deg, ${line} 0px, ${line} 1px, transparent 1px, transparent ${spacing}px)`,
  };
}

/** Tiny architectural registration crosshair (`+`) pinned at rail intersections. */
export function DraftingCrosshair(props: { class?: string }) {
  return (
    <View
      accessibilityElementsHidden
      class={`pointer-events-none absolute h-3 w-3 items-center justify-center ${props.class ?? ""}`}
    >
      <View class="absolute h-[1px] w-2.5 bg-muted-foreground/70" />
      <View class="absolute h-2.5 w-[1px] bg-muted-foreground/70" />
    </View>
  );
}

/** Horizontal 45-degree pencil-hatched band with corner `+` registration marks. */
export function DraftingBand(props: { label?: string; class?: string }) {
  return (
    <View
      class={`relative flex-row items-center justify-between border-y border-border px-4 ${
        props.label ? "h-7" : "h-4"
      } ${props.class ?? ""}`}
      style={draftingHatchStyle(8)}
    >
      <DraftingCrosshair class="-left-[6.5px] -top-[6.5px]" />
      <DraftingCrosshair class="-right-[6.5px] -top-[6.5px]" />
      <DraftingCrosshair class="-left-[6.5px] -bottom-[6.5px]" />
      <DraftingCrosshair class="-right-[6.5px] -bottom-[6.5px]" />
      {props.label ? (
        <Text class="bg-background px-2 font-mono text-[10px] font-bold tracking-[0.22em] text-muted-foreground">
          {props.label}
        </Text>
      ) : null}
    </View>
  );
}

/** Page sheet framed by vertical 1px drafting rails over the graph-paper viewport. */
export function DraftingSheet(props: { maxWidth?: string; class?: string; children: JSX.Element }) {
  return (
    <View
      class={`relative mx-auto min-h-full w-full ${props.maxWidth ?? "max-w-[1160px]"} border-x border-border bg-background/95 ${props.class ?? ""}`}
    >
      <DraftingCrosshair class="-left-[6.5px] top-0" />
      <DraftingCrosshair class="-right-[6.5px] top-0" />
      {props.children}
    </View>
  );
}

export function Eyebrow(props: { children: string; class?: string }) {
  return (
    <Text class={`font-mono text-[11px] font-bold tracking-[0.22em] text-muted-foreground ${props.class ?? ""}`}>
      {props.children}
    </Text>
  );
}

export function Muted(props: { children: string; class?: string }) {
  return <Text class={`text-sm leading-relaxed text-muted-foreground ${props.class ?? ""}`}>{props.children}</Text>;
}

export function Mono(props: { children: string; class?: string }) {
  return <Text class={`font-mono text-xs ${props.class ?? ""}`}>{props.children}</Text>;
}

export function Panel(props: {
  title: string;
  tone?: "default" | "accent" | "danger";
  class?: string;
  children: JSX.Element;
}) {
  return (
    <AsciiFrame title={props.title} tone={props.tone ?? "default"} class={props.class}>
      {props.children}
    </AsciiFrame>
  );
}

export function Card(props: { class?: string; children: JSX.Element }) {
  return (
    <View class={`flex-col gap-3 border border-border bg-card p-4 ${props.class ?? ""}`}>
      {props.children}
    </View>
  );
}

export function Section(props: {
  index: string;
  title: string;
  description: string;
  children: JSX.Element;
}) {
  return (
    <View class="gap-4">
      <View class="gap-1">
        <Eyebrow>{`${props.index} / ${props.title}`}</Eyebrow>
        <Text role="header" accessibilityLevel={2} class="font-display text-2xl tracking-tight">
          {props.title}
        </Text>
        <Muted>{props.description}</Muted>
      </View>
      {props.children}
    </View>
  );
}

export function Metric(props: { label: string; value: string; note: string }) {
  const isMatrixNumeric = /^[0-9.:%+-/ ]+$/.test(props.value);
  return (
    <Card class="min-w-[150px] flex-1">
      <Eyebrow>{props.label}</Eyebrow>
      {isMatrixNumeric ? (
        <DotDigits value={props.value} style="led" size="sm" tone="default" />
      ) : (
        <Text class="font-display text-3xl tracking-tight text-foreground">{props.value}</Text>
      )}
      <Muted>{props.note}</Muted>
    </Card>
  );
}

export function CodeLabel(props: { children: string }) {
  return (
    <View class="flex-row items-center gap-2">
      <View class="h-2 w-2 bg-primary" />
      <Text class="font-mono text-[11px] font-bold text-muted-foreground">
        {props.children}
      </Text>
    </View>
  );
}

