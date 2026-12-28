import { marked, type Tokens } from "marked";
import type { Plugin } from "vite";

/**
 * Lets the frontend import a Markdown file as HTML. Images are bundled.
 * Links to web pages become plain text with the address, because following
 * one would replace the page in the application window.
 */
export function markdown(): Plugin {
  return {
    name: "markdown",
    enforce: "pre",
    async transform(source, id) {
      if (!id.endsWith(".md")) return null;
      const images: string[] = [];
      const renderer = {
        image({ href, text }: Tokens.Image) {
          images.push(href);
          return `<img src="@@image${images.length - 1}@@" alt="${text}">`;
        },
        link({ href, text }: Tokens.Link) {
          return `${text} (<code>${href}</code>)`;
        },
      };
      const html = await marked.use({ renderer }).parse(source);
      const imports = images.map((href, i) => `import image${i} from "./${href}";`);
      const code = JSON.stringify(html).replace(/@@image(\d+)@@/g, '" + image$1 + "');
      return `${imports.join("\n")}\nexport default ${code};`;
    },
  };
}
