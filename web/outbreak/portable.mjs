import { files } from "./inventory.mjs";
// Package the built game for file:// play without a server or network access.
import { readFileSync, readdirSync, writeFileSync } from "node:fs";
import { extname } from "node:path";
const read = (name) => readFileSync("dist/" + name, "utf8");
const mime = {
  ".woff": "font/woff",
  ".woff2": "font/woff2",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".ogg": "audio/ogg",
  ".wasm": "application/wasm",
  ".glb": "model/gltf-binary",
  ".hdr": "application/octet-stream",
};
const url = (name) =>
  "data:" +
  mime[extname(name)] +
  ";base64," +
  readFileSync("dist/" + name, "base64");
const css = read("main.css").replace(
  /url\("?\.\/([^")]+)"?\)/g,
  (_, name) => 'url("' + url(name) + '")',
);
const assets = { "outbreak.wasm": url("outbreak.wasm") };
for (const name of files) {
  if (name !== "valley.png") assets["assets/" + name] = url("assets/" + name);
}
const licenses = readdirSync("dist/licenses")
  .map((name) => read("licenses/" + name))
  .join("\n");
const script =
  "const EMBEDDED_ASSETS=" + JSON.stringify(assets) + ";\n" + read("main.js");
const html = read("index.html")
  .replace(
    '<link rel="stylesheet" href="./main.css" />',
    () => "<style>" + css + "</style>",
  )
  .replace(
    '<script type="module" src="main.js"></script>',
    () =>
      '<script type="module">' +
      script.replace(/<\/script/gi, "<\\/script") +
      "</script>",
  )
  .replace(
    "</body>",
    () =>
      "<pre hidden>" +
      licenses.replaceAll("&", "&amp;").replaceAll("<", "&lt;") +
      "</pre></body>",
  );
if (
  !html.includes("<style>") ||
  !html.includes("data:image/png;base64,") ||
  !html.includes("const EMBEDDED_ASSETS=")
) {
  throw new Error("Missing embedded stylesheet, cover art or game script");
}
writeFileSync("../../target/Deadzone.html", html);
