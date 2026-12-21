import { Clipboard, platform, signal, Text, View } from "nsh";
import { Badge, Button, Input, PixelIcon } from "nsh-glyph";
import {
  ICON_CATEGORIES,
  ICON_SOURCE,
  PIXEL_ICON_CATALOG,
  type IconCategory,
} from "../icon-catalog";
import { Eyebrow, Muted } from "../ui";

type SizeOption = "xs" | "sm" | "md" | "lg" | "xl";
type ToneOption = "default" | "muted" | "primary" | "danger";

const SIZES: SizeOption[] = ["xs", "sm", "md", "lg", "xl"];
const TONES: ToneOption[] = ["default", "muted", "primary", "danger"];
const INITIAL_LIMIT = 96;

export function IconsPage() {
  const terminal = platform.idiom === "terminal";
  const query = signal("");
  const category = signal<IconCategory>("All");
  const size = signal<SizeOption>("lg");
  const tone = signal<ToneOption>("default");
  const showAll = signal(false);
  const copied = signal<string | null>(null);

  const filtered = () => {
    const q = query().trim().toLowerCase();
    const cat = category();
    return PIXEL_ICON_CATALOG.filter((entry) => {
      if (cat !== "All" && entry.category !== cat) return false;
      if (q && !entry.name.includes(q)) return false;
      return true;
    });
  };

  const visible = () => {
    const list = filtered();
    if (showAll() || query().trim().length > 0 || category() !== "All") {
      return list;
    }
    return list.slice(0, INITIAL_LIMIT);
  };

  const copyUsage = (name: string) => {
    const snippet = `<PixelIcon name="${name}" size="${size()}" tone="${tone()}" />`;
    void Clipboard.writeText(snippet).then(() => copied.set(name));
  };

  if (terminal) {
    return (
      <View class="gap-3">
        <View class="gap-1">
          <View class="flex-row flex-wrap items-center gap-2">
            <Text
              role="header"
              accessibilityLevel={1}
              class="font-mono text-sm font-bold tracking-[0.18em] text-foreground"
            >
              :: PIXEL ICONS
            </Text>
            <Badge label={`${PIXEL_ICON_CATALOG.length} ICONS`} variant="accent" />
            <Badge label={ICON_SOURCE.license} variant="outline" />
          </View>
          <Text class="font-mono text-[11px] leading-relaxed text-muted-foreground">
            {`24×24 pixel icons as inline SVG · ${ICON_SOURCE.name} / ${ICON_SOURCE.author}`}
          </Text>
        </View>

        <View class="gap-2 border border-border bg-card p-2">
          <Input
            placeholder={`Search ${PIXEL_ICON_CATALOG.length} pixel icons...`}
            value={query()}
            accessibilityLabel="Search pixel icons"
            onChange={(event) => {
              query.set(event.value);
            }}
          />
          <View class="flex-row flex-wrap items-center gap-2">
            <View class="flex-row flex-wrap items-center gap-1">
              {SIZES.map((s) => (
                <Button
                  label={s === "xs" ? "XS" : s === "sm" ? "SM" : s === "md" ? "MD" : s === "lg" ? "LG" : "XL"}
                  size="xs"
                  variant={size() === s ? "default" : "outline"}
                  onPress={() => size.set(s)}
                />
              ))}
            </View>
            <View class="flex-row flex-wrap items-center gap-1">
              {TONES.map((t) => (
                <Button
                  label={t}
                  size="xs"
                  variant={tone() === t ? "default" : "outline"}
                  onPress={() => tone.set(t)}
                />
              ))}
            </View>
          </View>
          <View class="flex-row flex-wrap items-center gap-1">
            {ICON_CATEGORIES.map((cat) => (
              <Button
                label={cat}
                size="xs"
                variant={category() === cat ? "default" : "outline"}
                onPress={() => category.set(cat)}
              />
            ))}
          </View>
        </View>

        <View class="flex-row flex-wrap items-center justify-between gap-2">
          <Text class="font-mono text-[11px] text-muted-foreground">
            {`${visible().length}/${filtered().length} icons · press a tile to copy JSX`}
          </Text>
          {copied() ? (
            <Text class="font-mono text-[11px] font-bold text-primary">
              {`Copied ${copied()}`}
            </Text>
          ) : (
            <Text class="font-mono text-[11px] text-muted-foreground">
              {`${ICON_SOURCE.name} · ${ICON_SOURCE.license}`}
            </Text>
          )}
        </View>

        {visible().length === 0 ? (
          <View class="items-center justify-center gap-1 border border-border bg-card p-4">
            <Text class="font-mono text-xs font-bold text-foreground">No matching icons</Text>
            <Text class="font-mono text-[11px] text-muted-foreground">
              Try a shorter keyword or switch back to the All category.
            </Text>
          </View>
        ) : (
          <View class="flex-row flex-wrap gap-1">
            {visible().map((entry) => {
              const isCopied = () => copied() === entry.name;
              return (
                <View
                  role="button"
                  accessibilityLabel={`Copy ${entry.name} icon`}
                  focusable
                  onPress={() => copyUsage(entry.name)}
                  class={`w-[96px] cursor-pointer focus:bg-muted focus:text-foreground flex-col items-center justify-center gap-1 border p-1 ${
                    isCopied()
                      ? "border-primary bg-secondary"
                      : "border-border bg-card"
                  }`}
                >
                  <PixelIcon name={entry.name} size={size()} tone={tone()} />
                  <Text class="w-full truncate text-center font-mono text-[11px] text-muted-foreground">
                    {entry.name}
                  </Text>
                </View>
              );
            })}
          </View>
        )}

        {!showAll() && query().trim().length === 0 && category() === "All" && filtered().length > INITIAL_LIMIT ? (
          <View class="items-center">
            <Button
              label={`Show all ${filtered().length} icons`}
              size="xs"
              variant="outline"
              onPress={() => showAll.set(true)}
            />
          </View>
        ) : null}
      </View>
    );
  }

  return (
    <View class="gap-8">
      <View class="gap-3">
        <View class="flex-row flex-wrap items-center gap-2">
          <Eyebrow>ICONS / OPEN-SOURCE PIXEL LIBRARY</Eyebrow>
          <Badge label={`${PIXEL_ICON_CATALOG.length} ICONS`} variant="accent" />
          <Badge label={ICON_SOURCE.license} variant="outline" />
        </View>
        <Text role="header" accessibilityLevel={1} class="font-display text-4xl font-bold tracking-tight">
          Pixel Icons
        </Text>
        <Muted class="max-w-[740px]">
          {`24×24 crisp pixel icons rendered as inline vector SVG with currentColor theme tinting. Sourced from ${ICON_SOURCE.name} by ${ICON_SOURCE.author} (${ICON_SOURCE.license}, ${ICON_SOURCE.url}).`}
        </Muted>
      </View>

      <View class="gap-4 border border-border bg-card p-4">
        <View class="flex-row flex-wrap items-center gap-3">
          <View class="min-w-[240px] flex-1">
            <Input
              placeholder="Search 704 pixel icons (e.g. terminal, wifi, arrow, lock)..."
              value={query()}
              accessibilityLabel="Search pixel icons"
              onChange={(event) => {
                query.set(event.value);
              }}
            />
          </View>
          <View class="flex-row flex-wrap items-center gap-1">
            {SIZES.map((s) => (
              <Button
                label={s === "xs" ? "XS" : s === "sm" ? "SM" : s === "md" ? "MD" : s === "lg" ? "LG" : "XL"}
                size="sm"
                variant={size() === s ? "default" : "outline"}
                onPress={() => size.set(s)}
              />
            ))}
          </View>
          <View class="flex-row flex-wrap items-center gap-1">
            {TONES.map((t) => (
              <Button
                label={t}
                size="sm"
                variant={tone() === t ? "default" : "outline"}
                onPress={() => tone.set(t)}
              />
            ))}
          </View>
        </View>

        <View class="flex-row flex-wrap items-center gap-2">
          {ICON_CATEGORIES.map((cat) => (
            <Button
              label={cat}
              size="sm"
              variant={category() === cat ? "default" : "ghost"}
              onPress={() => category.set(cat)}
            />
          ))}
        </View>

        <View class="flex-row flex-wrap items-center justify-between gap-2 border-t border-border pt-3">
          <Text class="font-mono text-xs text-muted-foreground">
            {`Showing ${visible().length} of ${filtered().length} icons · Click any tile to copy JSX`}
          </Text>
          {copied() ? (
            <Text class="font-mono text-xs font-bold text-primary">
              {`Copied <PixelIcon name="${copied()}" />`}
            </Text>
          ) : (
            <Text class="font-mono text-[11px] text-muted-foreground">
              {`Attribution: ${ICON_SOURCE.name} · ${ICON_SOURCE.author} · ${ICON_SOURCE.license}`}
            </Text>
          )}
        </View>
      </View>

      {visible().length === 0 ? (
        <View class="items-center justify-center gap-2 border border-border bg-card p-10">
          <PixelIcon name="search" size="xl" tone="muted" />
          <Text class="font-display text-lg font-bold">No matching icons</Text>
          <Muted>Try a shorter keyword or switch back to the All category.</Muted>
        </View>
      ) : (
        <View class="flex-row flex-wrap gap-2">
          {visible().map((entry) => {
            const isCopied = () => copied() === entry.name;
            return (
              <View
                role="button"
                accessibilityLabel={`Copy ${entry.name} icon`}
                onPress={() => copyUsage(entry.name)}
                class={`w-[132px] cursor-pointer flex-col items-center justify-center gap-2.5 border p-3 ${
                  isCopied()
                    ? "border-primary bg-secondary"
                    : "border-border bg-card hover:border-foreground hover:bg-secondary"
                }`}
              >
                <PixelIcon name={entry.name} size={size()} tone={tone()} />
                <Text class="w-full truncate text-center font-mono text-[11px] text-muted-foreground">
                  {entry.name}
                </Text>
              </View>
            );
          })}
        </View>
      )}

      {!showAll() && query().trim().length === 0 && category() === "All" && filtered().length > INITIAL_LIMIT ? (
        <View class="items-center pt-2">
          <Button
            label={`Show all ${filtered().length} icons`}
            variant="outline"
            onPress={() => showAll.set(true)}
          />
        </View>
      ) : null}
    </View>
  );
}
