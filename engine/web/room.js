import { MobileResolution } from "./resolution.mjs";
import init, { WebRoom } from "./pkg/rg_demo.js";

const canvas = document.querySelector("#room");
const welcome = document.querySelector("#welcome");
const status = document.querySelector("#status");
const enter = document.querySelector("#enter");
const checkpoint = document.querySelector("#checkpoint");
let readback = false;
let context;
const shortcuts = { KeyF: "smoke", KeyV: "optic", KeyQ: "quality" };
const touch = matchMedia("(pointer: coarse)").matches;
const bit = { crouch: 2, sprint: 4, zoom: 32, smoke: 64, optic: 128 };
const pressIndex = { jump: 0, door: 1, lift: 2 };
const keys = new Set();
let room;
let playing = false;
let yaw = 0;
let pitch = 0;
let drag;
let stickPointer;
const held = new Map();
const presses = new Uint8Array(3);
let toggles = 0;
let zoomMouse = 0;
const resolution = new MobileResolution();
let lowQuality = false;
let qualityDirty = false;
let lastTime;
let movement = [0, 0];

function message(text, enabled = true) {
    status.textContent = text;
    enter.disabled = !enabled;
}
function clearInput() {
    keys.clear();
    drag = stickPointer = undefined;
    held.clear();
    zoomMouse = 0;
    presses.fill(0);
    room?.clear_presses();
    movement = [0, 0];
    document.querySelector("#stick div").style.transform = "";
}
function setPlaying(active) {
    playing = active;
    welcome.hidden = active;
    document.body.classList.toggle("playing", active);
    if (!active) clearInput();
}
function queueEdge(name) {
    const index = pressIndex[name];
    presses[index] = Math.min(255, presses[index] + 1);
}
function look(dx, dy) {
    yaw = (yaw - dx * 0.0024) % (Math.PI * 2);
    pitch = Math.min(1.49, Math.max(-1.49, pitch - dy * 0.0024));
}

enter.addEventListener("click", async () => {
    if (touch) setPlaying(true);
    else {
        try { await canvas.requestPointerLock(); }
        catch { message("Mouse capture is unavailable. Click and drag to look."); setPlaying(true); }
    }
});
document.addEventListener("pointerlockchange", () => setPlaying(document.pointerLockElement === canvas));
window.addEventListener("blur", clearInput);
document.addEventListener("visibilitychange", () => { lastTime = undefined; if (document.hidden) clearInput(); });
document.addEventListener("keydown", event => {
    if (!playing) return;
    if (["Space", "KeyW", "KeyA", "KeyS", "KeyD"].includes(event.code)) event.preventDefault();
    keys.add(event.code);
    if (!event.repeat) {
        const toggle = shortcuts[event.code];
        if (toggle) document.querySelector(`[data-toggle="${toggle}"]`).click();
        if (event.code === "Space") queueEdge("jump");
        if (event.code === "KeyE") queueEdge("door");
        if (event.code === "KeyL") queueEdge("lift");
        if (event.code === "Escape" && !document.pointerLockElement) setPlaying(false);
    }
});
document.addEventListener("keyup", event => keys.delete(event.code));
canvas.addEventListener("contextmenu", event => event.preventDefault());
canvas.addEventListener("pointerdown", event => {
    if (!playing) return;
    if (event.button === 2) zoomMouse = bit.zoom;
    if (event.pointerType === "touch" || !document.pointerLockElement) canvas.setPointerCapture(event.pointerId);
});
document.addEventListener("pointerup", event => { if (event.button === 2) zoomMouse = 0; });
document.addEventListener("mousemove", event => {
    if (playing && (document.pointerLockElement === canvas || (event.target === canvas && event.buttons === 1))) {
        look(event.movementX, event.movementY);
    }
});
canvas.addEventListener("pointerdown", event => {
    if (playing && event.pointerType === "touch" && !drag) drag = { id: event.pointerId, x: event.clientX, y: event.clientY };
});
canvas.addEventListener("pointermove", event => {
    if (!playing || drag?.id !== event.pointerId) return;
    look((event.clientX - drag.x) * 1.4, (event.clientY - drag.y) * 1.4);
    drag = { id: event.pointerId, x: event.clientX, y: event.clientY };
});
for (const name of ["pointerup", "pointercancel", "lostpointercapture"]) {
    canvas.addEventListener(name, event => { if (drag?.id === event.pointerId) drag = undefined; });
}
for (const button of document.querySelectorAll("[data-toggle]")) {
    button.addEventListener("click", () => {
        if (!room) return;
        const name = button.dataset.toggle;
        if (name === "door" || name === "lift") queueEdge(name);
        else if (name === "quality") {
            lowQuality = !lowQuality;
            qualityDirty = true;
            resolution.reset();
            button.setAttribute("aria-pressed", lowQuality);
        } else {
            const flag = name === "optic" ? bit.optic | bit.zoom : bit[name];
            toggles ^= flag;
            button.setAttribute("aria-pressed", (toggles & flag) !== 0);
        }
    });
}
const stick = document.querySelector("#stick");
function moveStick(event) {
    const bounds = stick.getBoundingClientRect();
    const x = (event.clientX - bounds.left - bounds.width / 2) / (bounds.width * 0.37);
    const y = (event.clientY - bounds.top - bounds.height / 2) / (bounds.height * 0.37);
    const length = Math.max(1, Math.hypot(x, y));
    movement = [x / length, -y / length];
    stick.firstElementChild.style.transform = `translate(${28 * movement[0]}px,${-28 * movement[1]}px)`;
}
const releaseEvents = ["pointerup", "pointercancel", "lostpointercapture"];
stick.addEventListener("pointerdown", event => {
    if (!playing || stickPointer !== undefined) return;
    stick.setPointerCapture(event.pointerId);
    stickPointer = event.pointerId;
    moveStick(event);
});
stick.addEventListener("pointermove", event => {
    if (stickPointer === event.pointerId) moveStick(event);
});
for (const type of releaseEvents) {
    stick.addEventListener(type, event => {
        if (stickPointer !== event.pointerId) return;
        stickPointer = undefined;
        movement = [0, 0];
        stick.firstElementChild.style.transform = "";
    });
}
for (const button of document.querySelectorAll("[data-hold]")) {
    const name = button.dataset.hold;
    button.addEventListener("pointerdown", event => {
        if (!playing) return;
        button.setPointerCapture(event.pointerId);
        if (name === "jump") queueEdge(name);
        else held.set(event.pointerId, bit[name]);
    });
    for (const type of releaseEvents) {
        button.addEventListener(type, event => held.delete(event.pointerId));
    }
}
async function frame(time) {
    const delta = lastTime === undefined ? 0 : time - lastTime;
    lastTime = time;
    const scale = readback ? Math.min(1, 1024 / Math.max(1, canvas.clientWidth))
        : touch ? resolution.scale(canvas.clientWidth, canvas.clientHeight, devicePixelRatio)
        : Math.min(devicePixelRatio, 1.75);
    const width = Math.round(canvas.clientWidth * scale);
    const height = Math.round(canvas.clientHeight * scale);
    let touches = 0;
    for (const flag of held.values()) touches |= flag;
    const mask = toggles | zoomMouse | touches | (keys.has("KeyC") ? bit.crouch : 0)
        | (keys.has("ShiftLeft") || keys.has("ShiftRight") ? bit.sprint : 0);
    try {
        if (qualityDirty) { room.set_low_quality(lowQuality); qualityDirty = false; }
        const x = Number(keys.has("KeyD")) - Number(keys.has("KeyA")) + movement[0];
        const y = Number(keys.has("KeyW")) - Number(keys.has("KeyS")) + movement[1];
        if (context && width && height) {
            const pixels = room.take_pixels(width, height);
            if (pixels?.length === width * height * 4) {
                // Setting either dimension clears the canvas. Preserve the
                // previous frame until the resized readback is actually ready.
                if (canvas.width !== width || canvas.height !== height) {
                    canvas.width = width;
                    canvas.height = height;
                }
                context.putImageData(new ImageData(pixels, width, height), 0, 0);
                canvas.dataset.presented = Number(canvas.dataset.presented ?? 0) + 1;
            }
        }
        const visible = room.frame(delta, width, height, x, y, yaw, pitch, mask, presses);
        presses.fill(0);
        if (touch && !readback && !document.hidden) resolution.observe(delta, visible > 0);
        if (visible > 0) canvas.dataset.visible = visible;
        canvas.dataset.tick = room.tick();
        checkpoint.hidden = !room.checkpoint();
    } catch (error) {
        if (String(error).includes("device was lost")) {
            clearInput();
            let recovered = false;
            for (let attempt = 0; attempt < 3; attempt += 1) {
                try {
                    await room.recover();
                    lastTime = undefined;
                    recovered = true;
                    break;
                } catch (failure) {
                    if (attempt === 2) message(String(failure), false);
                    else await new Promise(resolve => setTimeout(resolve, 300));
                }
            }
            if (!recovered) { setPlaying(false); return; }
        } else {
            setPlaying(false);
            message(String(error), false);
            console.error(error);
            return;
        }
    }
    requestAnimationFrame(frame);
}
try {
    if (!navigator.gpu) throw new Error("This room needs WebGPU on a secure origin.");
    // Chromium's software compositor can present a blank direct WebGPU
    // canvas. Keep the direct path on hardware and allow either path in QA.
    const requested = new URLSearchParams(location.search).get("readback");
    if (requested === null) {
        const adapter = await navigator.gpu.requestAdapter();
        readback = adapter?.info?.architecture === "swiftshader";
    } else {
        readback = requested === "1";
    }
    if (readback) {
        context = canvas.getContext("2d");
        if (!context) throw new Error("Unable to create a readback canvas.");
    }
    canvas.dataset.presentation = readback ? "readback" : "direct";
    await init();
    room = await WebRoom.create(canvas, readback);
    message(touch ? "Use the left stick to move and drag to look." : "Click to capture the mouse. Press Esc to release it.");
    requestAnimationFrame(frame);
} catch (error) {
    message(String(error), false);
    console.error(error);
}
