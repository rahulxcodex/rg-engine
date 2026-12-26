// Run after build.sh. Keep the generated WebAssembly and JavaScript together
// so a browser cannot accidentally load an older set of bindings.
import { readFileSync, writeFileSync } from "node:fs";
import { strict as assert } from "node:assert";

const read = (path) => readFileSync(new URL(path, import.meta.url));
const moduleUrl = (path) =>
  "data:text/javascript;base64," + read(path).toString("base64");
const wasm = read("./pkg/second_bell_bg.wasm");
assert(WebAssembly.validate(wasm), "Build the Wasm module first");
const source = read("room.js")
  .toString()
  .replace("./pkg/second_bell.js", moduleUrl("./pkg/second_bell.js"))
  .replace("./street.js", moduleUrl("./street.js"))
  .replace(
    "await init();",
    () =>
      `await init({module_or_path:Uint8Array.from(atob('${wasm.toString("base64")}'), c => c.charCodeAt(0))});`,
  );
assert(source.includes("module_or_path:") && !/from ['"]\.\//.test(source));
const html = read("index.html")
  .toString()
  .replace(
    '<script type="module" src="room.js"></script>',
    () =>
      '<script type="module">' +
      source.replace(/<\/script/gi, "<\\/script") +
      "</script>",
  );
assert(html.includes(source.slice(0, 100)));
writeFileSync(new URL("../target/Second-Bell.html", import.meta.url), html);
