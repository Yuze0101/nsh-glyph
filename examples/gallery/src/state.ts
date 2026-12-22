import { signal } from "nsh";

export const presses = signal(0);
export const command = signal("status --watch");
export const lastCommand = signal("status --watch");
export const progress = signal(74);
export const checkBuild = signal(true);
export const checkAscii = signal(true);
export const checkMotion = signal(false);
export const switchOn = signal(true);
export const radioChoice = signal("pixel");
export const toggleOn = signal(true);
export const notes = signal("A tiny terminal interface with native behavior.");
export const step = signal(2);
export const tab = signal("tokens");
export const toggleGroup = signal<string[]>(["grid"]);
export const otp = signal("");
export const slider = signal(52);
export const effort = signal(2);
export const nativeSelect = signal("core");
export const page = signal(3);
export const selectValue = signal("core");
export const comboValue = signal<string[]>([]);

export const viewer = signal(false);
