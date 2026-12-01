export const isWindows = typeof navigator !== "undefined" && navigator.userAgent.includes("Windows");
export const modLabel = isWindows ? "Ctrl+" : "⌘";
export const shiftModLabel = isWindows ? "Ctrl+Shift+" : "⇧⌘";
export const altModLabel = isWindows ? "Ctrl+Alt+" : "⌥⌘";
