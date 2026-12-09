const stylesheets = page => [...page.head.querySelectorAll('link[rel="stylesheet"]')];
const styleHref = link => link.getAttribute("href");
const inlineStyles = page => [...page.head.querySelectorAll(":scope > style")];
const loadingStyles = new Map();

async function loadStyles(page) {
  const current = new Set(stylesheets(document).map(styleHref));
  await Promise.all(stylesheets(page).map(source => {
    const href = styleHref(source);
    if (loadingStyles.has(href)) return loadingStyles.get(href);
    if (current.has(href)) return;
    const ready = new Promise((resolve, reject) => {
      const link = document.importNode(source, true);
      link.media = "not all";
      link.addEventListener("load", resolve, { once: true });
      link.addEventListener("error", () => {
        link.remove();
        reject(new Error("Reader stylesheet unavailable"));
      }, { once: true });
      document.head.insertBefore(link, document.head.querySelector('link[data-reader-overrides]'));
    }).finally(() => loadingStyles.delete(href));
    loadingStyles.set(href, ready);
    return ready;
  }));
}

// Cache only source text. A prefetched poem cannot run scripts, change reading
// history, mount a scene or compete with the visible page for layout.
const pages = new Map();
let warmTimer;
function workSource(path, retry = false, speculative = false) {
  const cached = pages.get(path);
  if (!retry && cached && performance.now() - cached.at < 60000) return cached.source;
  const controller = new AbortController();
  const timeout = setTimeout(() => controller.abort(), speculative ? 5000 : 12000);
  const source = fetch(path, {
    credentials: "same-origin",
    cache: retry ? "reload" : "default",
    priority: speculative ? "low" : "high",
    signal: controller.signal,
  }).then(response => {
    if (!response.ok || new URL(response.url).origin !== location.origin) {
      throw new Error("Reader page unavailable");
    }
    return response.text();
  }).catch(error => {
    if (pages.get(path)?.source === source) pages.delete(path);
    throw error;
  }).finally(() => clearTimeout(timeout));
  pages.delete(path);
  pages.set(path, { source, at: performance.now() });
  if (pages.size > 5) pages.delete(pages.keys().next().value);
  return source;
}

export function warmReadingLinks() {
  clearTimeout(warmTimer);
  const connection = navigator.connection;
  if (connection?.saveData || /^(slow-)?2g$/.test(connection?.effectiveType)) return;
  warmTimer = setTimeout(() => {
    if (document.hidden || document.querySelector("dialog[open]")) return;
    for (const id of ["nav-next", "nav-prev"]) {
      const path = document.getElementById(id)?.getAttribute("href");
      if (path && /^\/(their-world|bless-you|still-life)\/[a-z0-9-]+$/.test(path)) {
        workSource(path, false, true).catch(() => {});
      }
    }
  }, 350);
}

// A deep link opens the dialog before the first warm-up timer runs.
document.addEventListener("close", event => {
  if (event.target.id === "manifold") warmReadingLinks();
}, true);

export async function readWork(path, done) {
  let page = null;
  for (let attempt = 0; attempt < 2; attempt++) {
    try {
      const source = await workSource(path, attempt > 0);
      const next = new DOMParser().parseFromString(source, "text/html");
      if (!next.querySelector(".site-body-stack")) break;
      const runtime = page => page.querySelector('script[type="module"][src$="/start.js"]')?.getAttribute('src');
      if (runtime(next) !== runtime(document)) break;
      await loadStyles(next);
      page = next;
      break;
    } catch {
      if (!attempt) await new Promise(resolve => setTimeout(resolve, 180));
    }
  }
  // Let Rust fall back to normal link navigation if the retry also fails.
  done(page);
}

export function applyReaderStyles(page) {
  const active = new Set(stylesheets(page).map(styleHref));
  for (const link of stylesheets(document)) {
    link.media = active.has(styleHref(link)) ? "" : "not all";
  }
  for (const style of inlineStyles(document)) style.remove();
  for (const style of inlineStyles(page)) {
    document.head.insertBefore(document.importNode(style, true), document.head.querySelector('link[data-reader-overrides]'));
  }
}

let activeTurn;

export function stopWorkTurn() {
  activeTurn?.skipTransition();
  activeTurn = undefined;
  delete document.documentElement.dataset.readingTurn;
}

export function showWork(update, direction) {
  stopWorkTurn();
  if (!document.startViewTransition || matchMedia("(prefers-reduced-motion: reduce)").matches) {
    update();
    return;
  }
  document.documentElement.dataset.readingTurn = direction < 0 ? "prev" : "next";
  const turn = document.startViewTransition(update);
  activeTurn = turn;
  turn.ready.catch(() => {});
  const clean = () => {
    if (activeTurn === turn) {
      activeTurn = undefined;
      delete document.documentElement.dataset.readingTurn;
    }
  };
  turn.finished.then(clean, clean);
}
