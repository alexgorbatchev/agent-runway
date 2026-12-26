"use strict";

const REFRESH_MS = 60_000;
const formatter = new Intl.DateTimeFormat(undefined, {
    weekday: "short", day: "numeric", month: "short", hour: "2-digit", minute: "2-digit",
});
const formatTime = (seconds) => formatter.format(new Date(seconds * 1000));

// Private windows can refuse storage. The choice then lasts until the page closes.
const theme = document.getElementById("theme");
const applyTheme = (choice) => {
    theme.value = choice;
    if (choice === "system") delete document.documentElement.dataset.theme;
    else document.documentElement.dataset.theme = choice;
};
try {
    const saved = localStorage.getItem("theme");
    applyTheme(["light", "dark"].includes(saved) ? saved : "system");
} catch {
    applyTheme("system");
}
theme.addEventListener("change", () => {
    applyTheme(theme.value);
    try {
        localStorage.setItem("theme", theme.value);
    } catch {}
});

// Every time on the page is shown in the reader's own time zone.
const localizeTimes = () => {
    for (const element of document.querySelectorAll("time")) {
        element.textContent = formatTime(Date.parse(element.dateTime) / 1000);
    }
};

/** Readings, then the projection's end, as [seconds, percent, projected]. */
const readings = (plot) => {
    const points = JSON.parse(plot.dataset.points).map(([at, used]) => [at, used, false]);
    if (plot.dataset.end) {
        const [endAt, endUsed] = JSON.parse(plot.dataset.end);
        const [lastAt, lastUsed] = points.at(-1);
        const steps = 40;
        for (let step = 1; step <= steps; step++) {
            const share = step / steps;
            points.push([
                lastAt + (endAt - lastAt) * share,
                lastUsed + (endUsed - lastUsed) * share,
                true,
            ]);
        }
    }
    return points;
};

const showPoint = (plot, point) => {
    const start = Number(plot.dataset.start);
    const left = ((point[0] - start) / (Number(plot.dataset.reset) - start)) * 100;
    const crosshair = plot.querySelector(".crosshair");
    const tooltip = plot.querySelector(".tooltip");
    const value = document.createElement("strong");
    value.textContent = `${point[1].toFixed(1)}% ${point[2] ? "projected" : "used"}`;
    tooltip.replaceChildren(value, formatTime(point[0]));
    crosshair.style.left = `${left}%`;
    tooltip.style.left = left < 50 ? `calc(${left}% + 10px)` : "auto";
    tooltip.style.right = left < 50 ? "auto" : `calc(${100 - left}% + 10px)`;
    crosshair.hidden = tooltip.hidden = false;
};

const hidePoint = (plot) => {
    plot.querySelector(".crosshair").hidden = plot.querySelector(".tooltip").hidden = true;
};

const prepareCharts = () => {
    for (const plot of document.querySelectorAll(".plot")) {
        const points = readings(plot);
        let index = points.findLastIndex((point) => !point[2]);
        plot.addEventListener("pointermove", (event) => {
            const box = plot.getBoundingClientRect();
            const start = Number(plot.dataset.start);
            const at = start + ((event.clientX - box.left) / box.width) * (Number(plot.dataset.reset) - start);
            index = points.reduce(
                (best, point, i) => (Math.abs(point[0] - at) < Math.abs(points[best][0] - at) ? i : best), 0,
            );
            showPoint(plot, points[index]);
        });
        plot.addEventListener("pointerleave", () => hidePoint(plot));
        plot.addEventListener("focus", () => showPoint(plot, points[index]));
        plot.addEventListener("blur", () => hidePoint(plot));
        plot.addEventListener("keydown", (event) => {
            const move = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
            if (!move) return;
            event.preventDefault();
            index = Math.min(points.length - 1, Math.max(0, index + move));
            showPoint(plot, points[index]);
        });
    }
};

const refresh = async () => {
    // Replacing the page would take away what the reader is looking at.
    const main = document.querySelector("main");
    if (document.hidden || main.querySelector("details[open], .plot:hover, .plot:focus")) return;
    const offline = document.getElementById("offline");
    try {
        const response = await fetch("/", { signal: AbortSignal.timeout(10_000) });
        if (!response.ok) throw new Error(`status ${response.status}`);
        const next = new DOMParser().parseFromString(await response.text(), "text/html");
        main.replaceWith(next.querySelector("main"));
        offline.hidden = true;
        localizeTimes();
        prepareCharts();
    } catch {
        offline.hidden = false;
    }
};

localizeTimes();
prepareCharts();
setInterval(refresh, REFRESH_MS);
document.addEventListener("visibilitychange", refresh);
