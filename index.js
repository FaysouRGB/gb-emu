import init, { Emulator, Button } from "./pkg/gb_emu.js";

const FRAME_MS = (70224 / 4194304) * 1000; // ~16.74 ms

const KEYS = {
    ArrowUp: Button.Up,
    ArrowDown: Button.Down,
    ArrowLeft: Button.Left,
    ArrowRight: Button.Right,
    KeyX: Button.A,
    KeyZ: Button.B,
    Backspace: Button.Select,
    Enter: Button.Start,
};

const screen = document.getElementById("gb-screen").getContext("2d");
const screenBox = document.getElementById("screen");
const romName = document.getElementById("rom-name");
const errorDialog = document.getElementById("error");
const errorTitle = document.getElementById("error-title");
const errorMessage = document.getElementById("error-message");
const library = document.getElementById("library");
const screenButtons = document.getElementById("screen-buttons");

const PAD_BUTTONS = {
    0: "KeyZ",
    1: "KeyX",
    8: "Backspace",
    9: "Enter",
    12: "ArrowUp",
    13: "ArrowDown",
    14: "ArrowLeft",
    15: "ArrowRight",
};

let emu = null;
let audio = null;
let volume = null;
let muted = localStorage.getItem("muted") === "1";
let nextAudioTime = 0;
let padHeld = {};
let idleTimer = 0;

if ("serviceWorker" in navigator) navigator.serviceWorker.register("sw.js");

await init();

function saveGame() {
    const ram = emu?.save_data();
    if (ram) localStorage.setItem(`save:${emu.title()}`, ram.toBase64());
}

function loadSave() {
    const text = localStorage.getItem(`save:${emu.title()}`);
    if (text) emu.load_save(Uint8Array.fromBase64(text));
}

window.addEventListener("pagehide", saveGame);
document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "hidden") saveGame();
});

function showError(title, message) {
    errorTitle.textContent = title;
    errorMessage.textContent = message;
    errorDialog.showModal();
}

function powerOff(error) {
    const crashed = error instanceof WebAssembly.RuntimeError;
    if (!crashed) {
        saveGame();
        emu?.free();
    }
    emu = null;
    screenBox.classList.remove("on");
    romName.textContent = "INSERT ROM";
    showError("GAME STOPPED", crashed ? "The emulator crashed." : error.message);
}

function startAudio() {
    if (!audio) {
        audio = new AudioContext();
        volume = audio.createGain();
        volume.connect(audio.destination);
        applyMute();
    }
    audio.resume();
}

function applyMute() {
    screenBox.classList.toggle("muted", muted);
    if (volume) volume.gain.value = muted ? 0 : 1;
}

applyMute();

const muteButton = document.getElementById("mute");
muteButton.addEventListener("click", () => {
    muteButton.blur();
    muted = !muted;
    localStorage.setItem("muted", muted ? "1" : "0");
    applyMute();
});

function wake() {
    screenBox.classList.add("awake");
    clearTimeout(idleTimer);
    idleTimer = setTimeout(() => {
        if (!screenButtons.matches(":hover")) screenBox.classList.remove("awake");
    }, 2000);
}

screenBox.addEventListener("pointermove", wake);
screenBox.addEventListener("pointerdown", wake);
screenBox.addEventListener("pointerleave", (event) => {
    if (event.pointerType !== "mouse") return;
    clearTimeout(idleTimer);
    screenBox.classList.remove("awake");
});

function trackRomLoad(name) {
    name = name.toLowerCase().replace(/[^a-z0-9]/g, "_");
    const body = {
        name,
        isNewPlayer: !localStorage.getItem(`is_new_player`),
        isFirstPlay: !localStorage.getItem(`is_first_play:${name}`),
    };

    fetch("/api/play", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(body),
    }).then((response) => {
        if (!response.ok) return;
        localStorage.setItem(`is_first_play:${name}`, "1");
        localStorage.setItem(`is_new_player`, "1");
    }).catch(() => {});
}

function start(rom, name) {
    saveGame();
    emu?.free();
    emu = new Emulator();
    emu.set_sample_rate(audio.sampleRate);
    try {
        emu.load_rom(rom);
    } catch (error) {
        powerOff(error);
        return;
    }
    loadSave();

    const title = name ?? (emu.title().trim() || "CUSTOM ROM");
    document.title = `${title} - Faycal's Game Boy`;

    romName.textContent = title;
    screenBox.classList.add("on");

    trackRomLoad(title);
}

romName.addEventListener("click", () => library.showModal());

const controls = document.getElementById("controls");
document.getElementById("controls-button").addEventListener("click", () => controls.showModal());

const fullscreenButton = document.getElementById("fullscreen");
fullscreenButton.addEventListener("click", () => {
    fullscreenButton.blur();
    if (!screenBox.classList.contains("full")) {
        screenBox.classList.add("full");
        screenBox.requestFullscreen?.().catch(() => {});
    } else if (document.fullscreenElement) {
        document.exitFullscreen();
    } else {
        screenBox.classList.remove("full");
    }
});

document.addEventListener("fullscreenchange", () => {
    if (!document.fullscreenElement) screenBox.classList.remove("full");
});

document.addEventListener("keydown", (e) => {
    if (e.code === "Escape" && !document.fullscreenElement) screenBox.classList.remove("full");
});

async function loadFile(file) {
    library.close();
    if (!file.name.toLowerCase().endsWith(".gb")) {
        showError("WRONG FILE", `${file.name} is not a .gb file.`);
        return;
    }
    startAudio();
    start(new Uint8Array(await file.arrayBuffer()));
}

document.getElementById("rom").addEventListener("change", (event) => {
    const file = event.target.files[0];
    event.target.value = "";
    if (file) loadFile(file);
});

document.addEventListener("dragover", (event) => {
    event.preventDefault();
    document.body.classList.add("dragging");
});

document.addEventListener("dragleave", (event) => {
    if (!event.relatedTarget) document.body.classList.remove("dragging");
});

document.addEventListener("drop", (event) => {
    event.preventDefault();
    document.body.classList.remove("dragging");
    const file = event.dataTransfer.files[0];
    if (file) loadFile(file);
});

const rowTemplate = document.getElementById("game-row");
const games = await fetch("games/games.json").then((response) => response.json());

for (const game of games) {
    const row = rowTemplate.content.firstElementChild.cloneNode(true);
    row.querySelector("img").src = game.cover;
    row.querySelector(".title").textContent = game.title;
    row.querySelector(".credit").textContent = game.credit;
    row.addEventListener("click", async () => {
        library.close();
        startAudio();
        const response = await fetch(game.rom);
        if (!response.ok) {
            powerOff(new Error(`Couldn't download ${game.title}.`));
            return;
        }
        start(new Uint8Array(await response.arrayBuffer()), game.title);
    });
    document.getElementById("games").append(row);
}

function setKey(code, down) {
    const button = KEYS[code];
    if (button === undefined) return false;

    for (const el of document.querySelectorAll(`[data-key="${code}"]`)) {
        el.classList.toggle("pressed", down);
    }
    if (down) emu?.press(button);
    else emu?.release(button);
    return true;
}

document.addEventListener("keydown", (e) => {
    if (document.querySelector("dialog[open]")) return;
    if (setKey(e.code, true)) e.preventDefault();
});
document.addEventListener("keyup", (e) => setKey(e.code, false));

window.addEventListener("blur", () => Object.keys(KEYS).forEach((code) => setKey(code, false)));

for (const el of document.querySelectorAll("[data-key]")) {
    const code = el.dataset.key;
    el.addEventListener("pointerdown", () => setKey(code, true));
    for (const type of ["pointerup", "pointercancel", "pointerleave"]) {
        el.addEventListener(type, () => setKey(code, false));
    }
    el.addEventListener("contextmenu", (e) => e.preventDefault());
}

function playSamples(samples) {
    const frames = samples.length / 2;
    if (frames === 0) return;

    const now = audio.currentTime;
    if (nextAudioTime < now) nextAudioTime = now + 0.05; // fell behind: restart slightly ahead
    if (nextAudioTime > now + 0.2) return; // too far ahead: drop this chunk

    const buffer = audio.createBuffer(2, frames, audio.sampleRate);
    const left = buffer.getChannelData(0);
    const right = buffer.getChannelData(1);
    for (let i = 0; i < frames; i++) {
        left[i] = samples[2 * i];
        right[i] = samples[2 * i + 1];
    }

    const source = audio.createBufferSource();
    source.buffer = buffer;
    source.connect(volume);
    source.start(nextAudioTime);
    nextAudioTime += buffer.duration;
}

let last = performance.now();
let lag = 0;

function runFrames() {
    while (lag >= FRAME_MS) {
        emu.run_frame();
        lag -= FRAME_MS;
    }
    playSamples(emu.take_samples());
    const pixels = new Uint8ClampedArray(emu.frame_rgba());
    screen.putImageData(new ImageData(pixels, 160, 144), 0, 0);
}

function pollGamepads() {
    const held = {};
    for (const pad of navigator.getGamepads?.() ?? []) {
        if (!pad) continue;
        for (const [index, code] of Object.entries(PAD_BUTTONS)) {
            if (pad.buttons[index]?.pressed) held[code] = true;
        }
        const [x = 0, y = 0] = pad.axes;
        if (x < -0.5) held.ArrowLeft = true;
        if (x > 0.5) held.ArrowRight = true;
        if (y < -0.5) held.ArrowUp = true;
        if (y > 0.5) held.ArrowDown = true;
    }
    for (const code of Object.values(PAD_BUTTONS)) {
        if (!held[code] !== !padHeld[code]) setKey(code, !!held[code]);
    }
    padHeld = held;
}

function loop(now) {
    pollGamepads();
    lag += now - last;
    last = now;

    if (!emu) {
        lag = 0;
    } else {
        if (lag > 250) lag = FRAME_MS;

        if (lag >= FRAME_MS) {
            try {
                runFrames();
            } catch (error) {
                powerOff(error);
            }
        }
    }
    requestAnimationFrame(loop);
}
requestAnimationFrame(loop);
