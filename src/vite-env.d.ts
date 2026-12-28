/// <reference types="vite/client" />

declare module "*.vue" {
  import type { DefineComponent } from "vue";
  const component: DefineComponent<{}, {}, any>;
  export default component;
}

/** Markdown becomes HTML at build time, see `vite.config.ts`. */
declare module "*.md" {
  const html: string;
  export default html;
}
