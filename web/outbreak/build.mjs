import { files } from "./inventory.mjs";
import { build } from "esbuild";
import { cp, mkdir } from "node:fs/promises";
await mkdir("dist", { recursive: true });
await build({
  entryPoints: ["main.js"],
  bundle: true,
  format: "esm",
  minify: true,
  define: { REVIEW: JSON.stringify(process.env.REVIEW === "1") },
  outdir: "dist",
  loader: { ".woff2": "file", ".woff": "file" },
  external: ["./assets/*"],
});
await cp("index.html", "dist/index.html");
await cp(
  "../../target/wasm32-unknown-unknown/release/examples/outbreak.wasm",
  "dist/outbreak.wasm",
);
await Promise.all(
  files.map((name) => cp("assets/" + name, "dist/assets/" + name)),
);
await cp("credits.txt", "dist/licenses/deadzone.txt");
for (const name of [
  "three",
  "lucide",
  "@fontsource/anton",
  "@fontsource/barlow-condensed",
  "@fontsource/ibm-plex-mono",
]) {
  await cp(
    "node_modules/" + name + "/LICENSE",
    "dist/licenses/" + name.split("/").pop() + ".txt",
  );
}
