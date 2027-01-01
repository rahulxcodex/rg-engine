const { app, BrowserWindow, protocol, net } = require("electron");
const path = require("node:path");
const { pathToFileURL } = require("node:url");
protocol.registerSchemesAsPrivileged([
  {
    scheme: "karst",
    privileges: {
      standard: true,
      secure: true,
      supportFetchAPI: true,
      stream: true,
    },
  },
]);
app.whenReady().then(() => {
  protocol.handle("karst", (request) => {
    const url = new URL(request.url);
    if (
      url.host !== "valley" ||
      !/^\/(?:(?:pkg\/(?:(?:ktx2\/)?(?:districts\/)?)?)?[\w.-]+\.(html|js|glb|jpg|png|wav|json|bin|wasm|css|ktx2)|assets\/audio\/second-bell\/staging\/[a-z0-9_]+\.ogg|pkg\/basis\/basis_transcoder\.(js|wasm))$/.test(
        url.pathname,
      )
    )
      return new Response(null, { status: 404 });
    return net.fetch(pathToFileURL(path.join(__dirname, url.pathname)).href);
  });
  const win = new BrowserWindow({
    ...(require("./package.json").fullscreen ? { fullscreen: true } : { width: 1440, height: 900 }),
    show: false,
    backgroundColor: "#101917",
    webPreferences: {
      sandbox: true,
      contextIsolation: true,
      nodeIntegration: false,
    },
  });
  win.removeMenu();
  win.once("ready-to-show", () => win.show());
  win.webContents.setWindowOpenHandler(() => ({ action: "deny" }));
  win.webContents.on("will-navigate", (e) => e.preventDefault());
  win.loadURL("karst://valley/index.html");
});
app.on("window-all-closed", () => app.quit());
