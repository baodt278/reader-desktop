// macOS: the ⌘ key and the system's own window buttons (traffic lights) instead of drawn ones
export const isMac = /Mac/i.test(navigator.userAgent);
export const KEY = isMac ? "⌘" : "Ctrl";
export const kbd = (k: string) => (isMac ? `⌘${k}` : `Ctrl ${k}`);
