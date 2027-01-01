import type { BackdropOptions } from "./design/components.mjs";

/**
 * promptpad's backdrop in the design system: halftone, the style for
 * writing, seeded with the app's name. The edge of the main window and
 * the dialogs draw it.
 */
export const BACKDROP: BackdropOptions = { style: "halftone", seed: "promptpad" };
