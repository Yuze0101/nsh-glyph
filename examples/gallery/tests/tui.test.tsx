import { expect, open, test } from "nsh/test";
import { shownPages } from "../src/catalog";

interface TuiCell {
  symbol: string;
}

interface TuiPicture {
  format: string;
  version: number;
  width: number;
  height: number;
  rows: TuiCell[][];
}

async function screen(app: Awaited<ReturnType<typeof open>>) {
  const bytes = await app.screenshot();
  const picture = JSON.parse(
    new TextDecoder().decode(new Uint8Array(bytes)),
  ) as TuiPicture;
  const rows = picture.rows.map((row) => row.map((cell) => cell.symbol).join(""));
  return { picture, rows };
}

async function openGallery() {
  const app = await open("../App.tsx", { width: 1280, height: 800 });
  if (!app.shows("id:terminal-root")) return null;
  await app.waitFor("Native UI components for Rust and TSX.");
  await app.press("Components >> nth=0");
  await app.waitFor("TUI component previews");
  return app;
}

async function openComponent(
  app: Awaited<ReturnType<typeof open>>,
  title: string,
  description: string,
) {
  await app.press(`${title} >> nth=0`);
  await app.waitFor(description);
  await app.wait(50);
}

test(
  "terminal: the components index previews each component in the Cell dialect",
  async () => {
    const app = await openGallery();
    if (!app) return;
    const texts = app.texts();
    expect(texts).toContain("TUI component previews");
    expect(texts).toContain("TUI SPECIMEN 001");
    for (const title of [
      "Button",
      "Card",
      "Avatar",
      "Skeleton",
      "Dot Matrix",
      "Pixel Motion",
      "Plot",
    ]) {
      expect(texts).toContain(title);
    }
    const { picture, rows } = await screen(app);
    expect(picture.format).toBe("nsh-tui-cells");
    expect(picture.version).toBe(1);
    expect(rows.some((row) => row.includes("Button"))).toBe(true);
    expect(rows.some((row) => row.includes("> Open_"))).toBe(true);
  },
  60000,
);

test(
  "terminal: every component page renders a live preview",
  async () => {
    const app = await openGallery();
    if (!app) return;
    const missing: string[] = [];
    const thin: string[] = [];
    for (const item of shownPages) {
      await app.press(`${item.title} >> nth=0`);
      try {
        await app.waitFor(item.description, { timeout: 4000 });
        await app.wait(30);
      } catch {
        missing.push(item.title);
        continue;
      }
      const { rows } = await screen(app);
      const main = rows
        .slice(4)
        .map((line) => line.slice(30, 152))
        .join("");
      const chars = main.replace(/\s/g, "").length;
      if (chars < 250) thin.push(`${item.title} (${chars})`);
    }
    expect(missing).toEqual([]);
    expect(thin).toEqual([]);
  },
  600000,
);

test(
  "terminal: the dialect adapts LED dots, skeleton fills and controls to Cells",
  async () => {
    const app = await openGallery();
    if (!app) return;

    await openComponent(
      app,
      "Dot Matrix",
      "Unicode shade, 2x4 Braille and physical LED dot-matrix renderer.",
    );
    let { rows } = await screen(app);
    const ledHeader = rows.findIndex((row) => row.includes("LED / FLIP-DOT PIXELS"));
    expect(ledHeader).toBeGreaterThan(0);
    const ledColumn = rows[ledHeader].indexOf("LED / FLIP-DOT PIXELS");
    const ledPanel = rows
      .slice(ledHeader + 2, ledHeader + 7)
      .map((row) => row.slice(ledColumn, ledColumn + 30))
      .join("\n");
    expect(/[\u2800-\u28FF]/.test(ledPanel)).toBe(true);

    await openComponent(app, "Dot Digits", "5x7 matrix-dot numerals and telemetry readouts in LED, Braille or Unicode.");
    rows = (await screen(app)).rows;
    expect(rows.join("\n")).toContain("LED / ACCENT TELEMETRY");

    await openComponent(app, "Skeleton", "A stepped placeholder for loading content.");
    rows = (await screen(app)).rows;
    const filledRows = rows.filter((row) => /[░▒▓]{6,}/.test(row)).length;
    expect(filledRows).toBeGreaterThanOrEqual(10);

    await openComponent(app, "Radio Group", "One choice from a visible, keyboard-native group.");
    rows = (await screen(app)).rows;
    const radioRow = rows.find((row) => row.includes("Pixel terminal"));
    expect(radioRow).toBeDefined();
    expect(radioRow).toContain("[●] Pixel terminal");
    expect(rows.join("\n")).toContain("[ ] Printed system");

    await openComponent(app, "Progress", "A solid native progress indicator on the pixel grid.");
    rows = (await screen(app)).rows;
    expect(rows.join("\n")).toContain("━");
    expect(rows.join("\n")).toContain("─");

    await openComponent(app, "Spinner", "A stepped dot-matrix activity indicator with five frame families.");
    const spinnerTexts = app.texts();
    for (const label of ["braille", "matrix", "dots", "led", "ascii"]) {
      expect(spinnerTexts.some((text) => text.includes(label))).toBe(true);
    }

    await openComponent(app, "Separator", "A quiet semantic division between groups.");
    rows = (await screen(app)).rows;
    const verticalRow = rows.find(
      (row) => row.includes("BEFORE") && row.includes("AFTER"),
    );
    expect(verticalRow).toBeDefined();
    if (verticalRow) {
      const between = verticalRow.slice(
        verticalRow.indexOf("BEFORE") + "BEFORE".length,
        verticalRow.indexOf("AFTER"),
      );
      expect(between).toContain("│");
    }

    await openComponent(app, "Slider", "A native range control with a readable value.");
    rows = (await screen(app)).rows;
    expect(rows.some((row) => row.includes("●") && row.includes("━") && row.includes("─"))).toBe(true);

    await openComponent(app, "Status Line", "A single-line health and runtime status row.");
    rows = (await screen(app)).rows;
    expect(rows.some((row) => row.includes("● Engine"))).toBe(true);
    expect(rows.join("\n")).toContain("○ Queue");
  },
  180000,
);

test(
  "terminal: CodeBlock language and FileIcon render terminal-safe output",
  async () => {
    const app = await openGallery();
    if (!app) return;
    await openComponent(
      app,
      "Code Block",
      "A titled code block with a copy button, line numbers and diff line states.",
    );
    let content = (await screen(app)).rows.join("\n");
    expect(content).toContain("fn");
    expect(content).toContain("main");
    await openComponent(
      app,
      "File Icon",
      "A file-type icon derived from a path or file name, with directory mode and terminal glyph fallbacks.",
    );
    content = (await screen(app)).rows.join("\n");
    expect(content).toContain("src/main.rs");
    expect(content).toContain("package.json");
    expect(content).toContain("#");
    expect(content).toContain("≡");
  },
  120000,
);

test(
  "terminal: composer reports pasted text and keeps file paste degraded cleanly",
  async () => {
    const app = await openGallery();
    if (!app) return;
    await openComponent(app, "Composer", "Prompt composer");
    await app.paste("id:paste-composer", {
      text: "terminal ",
      files: ["examples/gallery/icon.png"],
      uris: ["file:///tmp/shot.png"],
    });
    await app.waitFor("ORDER / PC");
    expect(app.value("id:paste-composer")).toContain("terminal ");
    expect(
      app
        .texts()
        .some((value) => value.includes("PASTE / terminal  / files: / too: / uris:")),
    ).toBe(true);

    await app.type("id:list-composer", "- tui");
    await app.keyboard.press("shift+enter");
    expect(app.value("id:list-composer")).toBe("- tui\n- ");

    await openComponent(app, "Attachment Strip", "Staged attachments");
    const attachmentRows = (await screen(app)).rows.join("\n");
    expect(attachmentRows).toContain("screenshot.png");
    expect(attachmentRows).toContain("[IMG]");
  },
  120000,
);

test(
  "terminal: TextView renders math and fenced code without dropping content",
  async () => {
    const app = await openGallery();
    if (!app) return;
    await openComponent(app, "Text View", "Document / text view");
    const content = (await screen(app)).rows.join("\n");
    expect(content).toContain("Release notes");
    expect(content).toContain("Inline math");
    expect(content).toContain("fn main");
    expect(app.texts()).toContain(
      "系统提示词与启动上下文注入策略，包含 provider 配置、工具说明和会话初始化",
    );
    expect(content).toContain("┌");
  },
  120000,
);

test(
  "terminal: discrete slider shows step labels and the current value readout",
  async () => {
    const app = await openGallery();
    if (!app) return;
    await openComponent(
      app,
      "Slider",
      "A native range control with a readable value.",
    );
    const content = (await screen(app)).rows.join("\n");
    expect(content).toContain("AUTO");
    expect(content).toContain("MEDIUM");
    expect(content).toContain("ULTRA");
    expect(content).toContain("●");
  },
  120000,
);

test(
  "terminal: menus and selects show the base marks instead of pixel wells",
  async () => {
    const app = await openGallery();
    if (!app) return;

    await openComponent(
      app,
      "Dropdown Menu",
      "An anchored action menu with keyboard navigation.",
    );
    await app.press("More");
    await app.waitFor("Snap to pixels");
    let { rows } = await screen(app);
    expect(rows.some((row) => row.includes("Show grid") && row.includes("✓"))).toBe(true);
    expect(rows.some((row) => row.includes("Comfortable") && row.includes("●"))).toBe(true);
    expect(rows.some((row) => row.includes("Compact"))).toBe(true);
    await app.keyboard.press("escape");

    await openComponent(
      app,
      "Native Select",
      "A native selector styled as part of the system.",
    );
    await app.press("Core");
    await app.waitFor("Forms");
    rows = (await screen(app)).rows;
    expect(rows.some((row) => row.includes("Core") && row.includes("✓"))).toBe(true);
  },
  120000,
);

test(
  "terminal: chat text and empty descriptions wrap across Cell rows",
  async () => {
    const app = await open("../App.tsx", { width: 800, height: 1000 });
    if (!app.shows("id:terminal-root")) return;
    const letters = (value: string) => value.replace(/[^A-Za-z0-9]/g, "");

    await app.waitFor("Native UI components for Rust and TSX.");
    await app.press("Components >> nth=0");
    await app.waitFor("TUI component previews");

    await openComponent(app, "Bubble", "Grouped / reactions / delivery");
    const bubbleParagraph =
      "I can group messages, switch sides, and keep the thread easy to scan. A longer reply should continue onto as many rows as it needs while the bubble itself stays aligned with the conversation column.";
    let { rows } = await screen(app);
    let start = rows.findIndex((row) => row.includes("I can group messages"));
    let end = rows.findIndex((row) => row.includes("conversation column."));
    expect(start).toBeGreaterThanOrEqual(0);
    expect(end).toBeGreaterThan(start);
    if (start >= 0 && end > start) {
      const wrapped = rows.slice(start, end + 1).join("\n");
      expect(wrapped).not.toContain("…");
      expect(letters(wrapped)).toContain(letters(bubbleParagraph));
    }

    await app.press("Components >> nth=0");
    await app.waitFor("TUI component previews");
    await openComponent(
      app,
      "Empty",
      "A composable empty view with media, title, description and actions.",
    );
    const emptyDescription =
      "You have not created any projects yet. Get started by creating your first project.";
    ({ rows } = await screen(app));
    start = rows.findIndex((row) =>
      row.includes("You have not created any projects"),
    );
    end = rows.findIndex((row) => row.includes("first project."));
    expect(start).toBeGreaterThanOrEqual(0);
    expect(end).toBeGreaterThan(start);
    if (start >= 0 && end > start) {
      const wrapped = rows.slice(start, end + 1).join("\n");
      expect(wrapped).not.toContain("…");
      expect(letters(wrapped)).toContain(letters(emptyDescription));
    }
  },
  180000,
);

test(
  "terminal: pixel icons render as one-cell text glyphs instead of Braille SVGs",
  async () => {
    const app = await openGallery();
    if (!app) return;
    const braille = /[\u2800-\u28FF]/;
    const pageText = async () => (await screen(app)).rows.join("\n");

    await openComponent(
      app,
      "Pixel Icon",
      "704 open-source 24x24 pixel icons from Pixelarticons (MIT) with currentColor theme tinting.",
    );
    let content = await pageText();
    expect(content).not.toMatch(braille);
    for (const glyph of ["H", ">", "/", "~", "▣", "≡", "⚙", "!", "▸", "☼", "◐", "✓"]) {
      expect(content).toContain(glyph);
    }

    await app.press("Components >> nth=0");
    await app.waitFor("TUI component previews");
    await openComponent(
      app,
      "Button",
      "Seven treatments, eight sizes, truncating labels and visible press feedback.",
    );
    content = await pageText();
    for (const glyph of ["+", "▣", "→", "✓", "↑"]) {
      expect(content).toContain(glyph);
    }

    await app.press("Components >> nth=0");
    await app.waitFor("TUI component previews");
    await openComponent(
      app,
      "Empty",
      "A composable empty view with media, title, description and actions.",
    );
    content = await pageText();
    expect(content).not.toMatch(braille);
    expect(content).toContain("▰");
    expect(content).toContain("○");

    await app.press("Components >> nth=0");
    await app.waitFor("TUI component previews");
    await openComponent(
      app,
      "Avatar",
      "Images, initials, badges and overlapping groups in one avatar family.",
    );
    content = await pageText();
    expect(content).not.toMatch(braille);
    expect(content).toContain("+");

    await app.press("Components >> nth=0");
    await app.waitFor("TUI component previews");
    await openComponent(
      app,
      "Toggle",
      "A two-state action with icon, label, variants and four sizes.",
    );
    content = await pageText();
    expect(content).not.toMatch(braille);
    for (const glyph of ["☆", "*", "★", "▣"]) {
      expect(content).toContain(glyph);
    }

    await app.press("Components >> nth=0");
    await app.waitFor("TUI component previews");
    await openComponent(
      app,
      "Pagination",
      "One-based page navigation with current and ellipsis states.",
    );
    content = await pageText();
    expect(content).not.toMatch(braille);
    for (const glyph of ["‹", "›", "…"]) {
      expect(content).toContain(glyph);
    }

    await app.press("Components >> nth=0");
    await app.waitFor("TUI component previews");
    await openComponent(
      app,
      "Marker",
      "A system note, status row or labeled separator.",
    );
    content = await pageText();
    expect(content).not.toMatch(braille);
    for (const glyph of ["├", "◌", "/", "▤", "↶"]) {
      expect(content).toContain(glyph);
    }

    await app.press("Components >> nth=0");
    await app.waitFor("TUI component previews");
    await openComponent(
      app,
      "Native Select",
      "A native selector styled as part of the system.",
    );
    content = await pageText();
    expect(content).not.toMatch(braille);
    expect(content).toContain("▾");

    await app.press("Components >> nth=0");
    await app.waitFor("TUI component previews");
    await openComponent(
      app,
      "Select",
      "A compact option list with a controlled value.",
    );
    content = await pageText();
    expect(content).not.toMatch(braille);
    expect(content).toContain("▾");

    await app.press("Components >> nth=0");
    await app.waitFor("TUI component previews");
    await openComponent(
      app,
      "Accordion",
      "Stacked disclosure headings with native expanded state.",
    );
    const accordion = (await screen(app)).rows;
    content = accordion.join("\n");
    expect(content).not.toMatch(braille);
    const productRow = accordion.find((row) => row.includes("Product information"));
    expect(productRow).toBeDefined();
    if (productRow) {
      expect(productRow).toContain("▾");
      expect(productRow).not.toContain("▾▾");
    }
    const shippingRow = accordion.find((row) => row.includes("Shipping details"));
    expect(shippingRow).toBeDefined();
    if (shippingRow) {
      expect(shippingRow).toContain("▸");
      expect(shippingRow).not.toContain("▸▸");
    }

    await app.press("Components >> nth=0");
    await app.waitFor("TUI component previews");
    await openComponent(
      app,
      "Date Picker",
      "A calendar picker for dates, ranges and optional time.",
    );
    content = await pageText();
    expect(content).not.toMatch(braille);
    expect(content).toContain("▾");
  },
  180000,
);
