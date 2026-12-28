import { getCurrentWindow } from "@tauri-apps/api/window";
import guide from "../docs/user-guide.md";
import "./styles.css";
import "./guide.css";

// Our own document, turned into HTML by the build (see vite.config.ts).
document.querySelector("#guide")!.innerHTML = guide;

window.addEventListener("keydown", (event) => {
  if (event.key === "Escape") void getCurrentWindow().close();
});
