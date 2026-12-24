// The single-file build supplies data URLs. Hosted builds stream the same files.
export function asset(name) {
  return typeof EMBEDDED_ASSETS === "undefined"
    ? "./" + name
    : EMBEDDED_ASSETS[name];
}
