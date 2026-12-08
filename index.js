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
const errorMessage = document.getElementById("error-message");
const library = document.getElementById("library");

let emu = null;
let audio = null;
let nextAudioTime = 0;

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

function powerOff(error) {
    const crashed = error instanceof WebAssembly.RuntimeError;
    if (!crashed) {
        saveGame();
        emu?.free();
    }
    emu = null;
    screenBox.classList.remove("on");
    romName.textContent = "INSERT ROM";
    errorMessage.textContent = crashed ? "The emulator crashed." : error.message;
    errorDialog.showModal();
}

function startAudio() {
    audio ??= new AudioContext();
    audio.resume();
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

    romName.textContent = name ?? (emu.title().trim() || "CUSTOM ROM");
    screenBox.classList.add("on");
}

romName.addEventListener("click", () => library.showModal());

document.getElementById("rom").addEventListener("change", async (event) => {
    const file = event.target.files[0];
    event.target.value = "";
    if (!file) return;

    library.close();
    startAudio();
    start(new Uint8Array(await file.arrayBuffer()));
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
    source.connect(audio.destination);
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

function loop(now) {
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
