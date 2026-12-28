const MODIFIER_KEYS = ["Control", "Shift", "Alt", "AltGraph", "Meta", "OS"];

/**
 * The shortcut a key press stands for, e.g. "Ctrl+Shift+Space". Null if it
 * is only a modifier so far, or a key without one: that would no longer
 * reach any other application.
 */
export function shortcutFrom(event: KeyboardEvent): string | null {
  if (MODIFIER_KEYS.includes(event.key)) return null;
  const isFunctionKey = /^F\d+$/.test(event.code);
  if (!event.ctrlKey && !event.altKey && !event.metaKey && !isFunctionKey) return null;

  const modifiers = [
    event.ctrlKey && "Ctrl",
    event.altKey && "Alt",
    event.shiftKey && "Shift",
    event.metaKey && "Super",
  ].filter(Boolean);
  // The letter on the key, since `code` has the one of a US keyboard.
  const key = /^[a-z]$/i.test(event.key)
    ? event.key.toUpperCase()
    : event.code.replace(/^(Key|Digit)/, "");
  return [...modifiers, key].join("+");
}
