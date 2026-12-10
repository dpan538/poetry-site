const active = new WeakMap();
const modules = new Map();
const moduleRetries = new Map();
const renderers = new Map();
const plates = new Map();
const emptyPlate = new Uint8Array();

// wasm-bindgen places this file two directories below the shared asset bundle.
const sceneAsset = path => new URL(`../../manifold/${path}`, import.meta.url).href;
const wasmAssets = {
    atmospheres: sceneAsset("atmospheres_bg.wasm"),
    originals: sceneAsset("originals_bg.wasm"),
    paintings: sceneAsset("paintings_bg.wasm"),
};

const retryDelay = () => new Promise(resolve => setTimeout(resolve, 180));

// Dynamic imports cannot be aborted. Fence a late response off and use a
// distinct URL on retry so the browser cannot reuse a rejected module.
async function importWithTimeout(url) {
    let timer;
    try {
        return await Promise.race([
            import(url),
            new Promise((_, reject) => {
                timer = setTimeout(() => reject(new Error("Scene module timed out")), 10000);
            }),
        ]);
    } finally {
        clearTimeout(timer);
    }
}

function importScene(path) {
    if (!modules.has(path)) {
        modules.set(path, (async () => {
            for (let attempt = 0; ; attempt++) {
                const retry = moduleRetries.get(path) ?? 0;
                try {
                    return await importWithTimeout(retry ? `${path}?retry=${retry}` : path);
                } catch (error) {
                    moduleRetries.set(path, retry + 1);
                    if (attempt === 1) throw error;
                    await retryDelay();
                }
            }
        })().catch(error => {
            modules.delete(path);
            throw error;
        }));
    }
    return modules.get(path);
}

async function fetchScene(path, decode) {
    for (let attempt = 0; ; attempt++) {
        const controller = new AbortController();
        // A slow connection can still be making progress. Only abandon a
        // download if the headers or the next chunk stop arriving.
        let timer;
        const progress = () => {
            clearTimeout(timer);
            timer = setTimeout(() => controller.abort(), 25000);
        };
        progress();
        try {
            const response = await fetch(path, {
                cache: attempt ? "reload" : "default",
                signal: controller.signal,
            });
            if (!response.ok) throw new Error(`Scene asset unavailable: ${path}`);
            progress();
            if (!response.body || typeof TransformStream === "undefined") {
                return await decode(response);
            }
            const body = response.body.pipeThrough(new TransformStream({
                transform(chunk, output) {
                    progress();
                    output.enqueue(chunk);
                },
                flush() { clearTimeout(timer); },
            }));
            return await decode(new Response(body, { headers: response.headers }));
        } catch (error) {
            if (attempt) throw error;
            await retryDelay();
        } finally {
            clearTimeout(timer);
        }
    }
}

async function compileRenderer(response) {
    if (WebAssembly.compileStreaming && response.headers.get("Content-Type") === "application/wasm") {
        return WebAssembly.compileStreaming(response);
    }
    return WebAssembly.compile(await response.arrayBuffer());
}

function loadRenderer(name) {
    if (!renderers.has(name)) {
        renderers.set(name, Promise.all([
            importScene(sceneAsset(`${name}.js`)),
            fetchScene(wasmAssets[name], compileRenderer),
        ]).then(async ([module, compiled]) => {
            await module.default({ module_or_path: compiled });
            return module;
        }).catch(error => {
            renderers.delete(name);
            throw error;
        }));
    }
    return renderers.get(name);
}

function loadPlate(path) {
    if (!path) return emptyPlate;
    if (!plates.has(path)) {
        plates.set(path, fetchScene(path, response => response.arrayBuffer())
            .then(bytes => new Uint8Array(bytes))
            .catch(error => {
                plates.delete(path);
                throw error;
            }));
    }
    return plates.get(path);
}

function sceneRenderer(dialog) {
    if (dialog.hasAttribute("data-atmosphere")) return "atmospheres";
    if (dialog.hasAttribute("data-original")) return "originals";
    if (dialog.hasAttribute("data-painting")) return "paintings";
}

function loadScene(dialog, renderer) {
    if (renderer) {
        return Promise.all([loadRenderer(renderer), loadPlate(dialog.dataset.scenePlate)]);
    }
    return Promise.all([
        importScene(sceneAsset("mount.js")),
        importScene(sceneAsset(`pieces/${dialog.dataset.piece}.js`)),
    ]);
}

export function preloadManifold(dialog) {
    loadScene(dialog, sceneRenderer(dialog)).catch(() => {});
}

// On a direct link the reader and the requested scene can load concurrently.
// Normal reading never downloads a scene until the reader shows intent.
if (location.hash === "#manifold") {
    const dialog = document.querySelector("dialog#manifold");
    if (dialog) preloadManifold(dialog);
}

function mountAtmosphere(module, dialog, plate) {
    const canvas = dialog.querySelector("canvas");
    const reduced = matchMedia("(prefers-reduced-motion: reduce)");
    let animation = module.mount_atmosphere(canvas, dialog.dataset.piece, plate);
    let width = canvas.clientWidth, dpr = devicePixelRatio, resizeTask;
    const duration = animation.duration();
    const completion = duration == null || reduced.matches ? null : setInterval(() => {
        if (animation.elapsed() < duration) return;
        clearInterval(completion);
        dialog.dispatchEvent(new Event("manifold-ended"));
    }, 100);
    const resize = new ResizeObserver(() => {
        if (Math.abs(canvas.clientWidth - width) < 0.5 && devicePixelRatio === dpr) return;
        clearTimeout(resizeTask);
        resizeTask = setTimeout(() => {
            const time = animation.elapsed();
            animation.free();
            animation = module.mount_atmosphere(canvas, dialog.dataset.piece, plate);
            animation.seek(time);
            if (document.hidden || reduced.matches) animation.pause();
            width = canvas.clientWidth;
            dpr = devicePixelRatio;
        }, 100);
    });
    const visibility = () => document.hidden || reduced.matches ? animation.pause() : animation.play();
    resize.observe(canvas.parentElement);
    document.addEventListener("visibilitychange", visibility);
    visibility();
    return () => {
        clearTimeout(resizeTask);
        clearInterval(completion);
        resize.disconnect();
        document.removeEventListener("visibilitychange", visibility);
        animation.free();
    };
}

export function stopManifold(dialog) {
    const playback = active.get(dialog);
    active.delete(dialog);
    playback?.unmount?.();
}

export async function playManifold(dialog) {
    stopManifold(dialog);
    const playback = {};
    active.set(dialog, playback);
    const renderer = sceneRenderer(dialog);
    const isCurrent = () => dialog.open && !dialog.hasAttribute("data-closing") && active.get(dialog) === playback;
    const control = dialog.querySelector("[data-manifold-playback]");
    try {
        const [module, scene] = await loadScene(dialog, renderer);
        if (!isCurrent()) return;

        const canvas = dialog.querySelector("canvas");
        switch (renderer) {
            case "atmospheres":
                playback.unmount = mountAtmosphere(module, dialog, scene);
                break;
            case "originals": {
                const animation = module.mount_original(canvas, dialog.dataset.piece);
                playback.unmount = () => animation.free();
                break;
            }
            case "paintings": {
                const animation = module.mount_painting(canvas, dialog.dataset.piece);
                playback.unmount = () => animation.free();
                break;
            }
            default: {
                const { cols, rows, cell = 2 } = scene.meta;
                canvas.parentElement.style.setProperty("--scene-ratio", `${cols} / ${rows * cell}`);
                playback.unmount = module.mount(canvas, scene);
            }
        }
        dialog.setAttribute("data-scene-ready", "");
        control.hidden = matchMedia("(prefers-reduced-motion: reduce)").matches;
    } catch (error) {
        if (isCurrent()) {
            plates.delete(dialog.dataset.scenePlate);
            dialog.setAttribute("data-scene-error", "");
            dialog.removeAttribute("data-scene-ready");
            control.hidden = true;
            console.warn("Could not load the Manifold scene", error);
        }
    }
}
