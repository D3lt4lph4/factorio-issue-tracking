// Takes screenshots of the running app (dev server on 5174, back end with sample data) with headless Chrome, into screenshots/out/.
// Stills with reduced motion and with motion, a close-up of the stations and of the storage tank, the storage panel, the simplified zoomed-out floor, a motion sequence, a stress measurement with 300 items,
// and, when FACTORY_DB_CONTAINER names the Postgres container, a travel sequence after moving work items in the database.
// Fails on a console error, a page error or a failed request. Usage: npm run screenshots [-- base-url]
import { execFileSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";

const baseUrl = process.argv[2] ?? "http://localhost:5174/";
const chrome = process.env.CHROME_PATH ?? "C:/Program Files (x86)/Google/Chrome/Application/chrome.exe";
const databaseContainer = process.env.FACTORY_DB_CONTAINER ?? null;
const out = join(dirname(fileURLToPath(import.meta.url)), "out");
mkdirSync(out, { recursive: true });

const problems = [];

function watch(page) {
  page.on("console", (message) => {
    if (message.type() === "error") {
      problems.push(`console error: ${message.text()} (${message.location().url ?? ""})`);
    }
  });
  page.on("pageerror", (error) => problems.push(`page error: ${error.message}`));
  page.on("requestfailed", (request) => problems.push(`request failed: ${request.url()} ${request.failure()?.errorText ?? ""}`));
  page.on("response", (response) => {
    if (response.status() >= 400) {
      problems.push(`request answered ${response.status()}: ${response.url()}`);
    }
  });
}

function check(step) {
  if (problems.length > 0) {
    throw new Error(`${step}:\n  ${problems.join("\n  ")}`);
  }
}

async function waitForFloor(page) {
  await page.waitForSelector('[data-rendered="true"]', { timeout: 20000 }).catch(() => {
    throw new Error(`the floor did not render${problems.length ? `:\n  ${problems.join("\n  ")}` : ""}`);
  });
}

async function open(browser, viewport, touch, motion = false, prepare = null) {
  const context = await browser.newContext({
    viewport,
    deviceScaleFactor: touch ? 2 : 1,
    hasTouch: touch,
    isMobile: touch,
    reducedMotion: motion ? "no-preference" : "reduce",
  });
  if (prepare) {
    await prepare(context);
  }
  const page = await context.newPage();
  watch(page);
  await page.goto(baseUrl);
  await waitForFloor(page);
  await page.waitForTimeout(300);
  return { context, page };
}

/** Taps (or clicks) the station on the canvas, where the floor says it is drawn. */
async function tapStation(page, lineKey, stepLabel, touch) {
  const point = await page.evaluate(
    ([line, step]) => window.issueFactoryFloor?.stationScreenCentre(line, step) ?? null,
    [lineKey, stepLabel],
  );
  if (!point) {
    throw new Error(`station ${lineKey} ${stepLabel} is not on the floor`);
  }
  const canvas = await page.locator(".canvas-host canvas").boundingBox();
  const x = canvas.x + point.x;
  const y = canvas.y + point.y;
  if (touch) {
    await page.touchscreen.tap(x, y);
  } else {
    await page.mouse.click(x, y);
  }
  await page.waitForSelector("aside.panel", { timeout: 5000 }).catch(() => {
    throw new Error(`tapping ${stepLabel} at ${Math.round(x)},${Math.round(y)} did not open the station panel`);
  });
  await page.waitForTimeout(400);
}

/** Taps (or clicks) the line's storage tank and waits for the storage panel. */
async function tapStorage(page, lineKey, touch) {
  const point = await page.evaluate((line) => window.issueFactoryFloor?.storageScreenCentre(line) ?? null, lineKey);
  if (!point) {
    throw new Error(`the storage of ${lineKey} is not on the floor`);
  }
  const canvas = await page.locator(".canvas-host canvas").boundingBox();
  const x = canvas.x + point.x;
  const y = canvas.y + point.y;
  if (touch) {
    await page.touchscreen.tap(x, y);
  } else {
    await page.mouse.click(x, y);
  }
  await page.waitForSelector('aside.panel[aria-label="Storage"]', { timeout: 5000 }).catch(() => {
    throw new Error(`tapping the storage of ${lineKey} at ${Math.round(x)},${Math.round(y)} did not open the storage panel`);
  });
  await page.waitForTimeout(400);
}

/** Centres the view on the line's storage tank at `pixelsPerTile`, read at a known zoom like lookAtLine. */
async function lookAtStorage(page, lineKey, pixelsPerTile) {
  await page.evaluate(
    ([line, pixels]) => {
      const floor = window.issueFactoryFloor;
      floor.lookAt(0, 0, 40);
      const host = document.querySelector(".canvas-host").getBoundingClientRect();
      const tank = floor.storageScreenCentre(line);
      floor.lookAt((tank.x - host.width / 2) / 40 + 2.5, (tank.y - host.height / 2) / 40, pixels);
    },
    [lineKey, pixelsPerTile],
  );
  await page.waitForTimeout(250);
}

async function shoot(page, name) {
  const path = join(out, `${name}.png`);
  const image = await page.screenshot({ path });
  check(name);
  console.log(`saved ${path}`);
  return image;
}

/** Centres the view between two stations of a line at `pixelsPerTile`; station positions are read at a known zoom (40 pixels per tile, view centred on the floor's origin). */
async function lookAtLine(page, lineKey, firstStep, lastStep, pixelsPerTile) {
  await page.evaluate(
    ([line, first, last, pixels]) => {
      const floor = window.issueFactoryFloor;
      floor.lookAt(0, 0, 40);
      const host = document.querySelector(".canvas-host").getBoundingClientRect();
      const toTiles = (point) => ({ x: (point.x - host.width / 2) / 40, y: (point.y - host.height / 2) / 40 });
      const from = toTiles(floor.stationScreenCentre(line, first));
      const to = toTiles(floor.stationScreenCentre(line, last));
      floor.lookAt((from.x + to.x) / 2, (from.y + to.y) / 2 + 0.6, pixels);
    },
    [lineKey, firstStep, lastStep, pixelsPerTile],
  );
  await page.waitForTimeout(250);
}

// The user and the database are those the container was started with, whichever compose file started it.
function psql(sql) {
  return execFileSync("docker", ["exec", databaseContainer, "sh", "-c", 'exec psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -At -c "$1"', "sh", sql], { encoding: "utf8", timeout: 20000 }).trim();
}

const browser = await chromium.launch({
  executablePath: chrome,
  headless: true,
  args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"],
});
try {
  // Stills with reduced motion, as before.
  {
    const { context, page } = await open(browser, { width: 1440, height: 900 }, false);
    await shoot(page, "desktop-initial");
    await tapStation(page, "development", "dev::review", false);
    await shoot(page, "desktop-review-selected");
    await tapStorage(page, "development", false);
    await shoot(page, "desktop-storage-selected");
    await page.locator(".card button.select").first().click();
    await page.waitForTimeout(300);
    await shoot(page, "desktop-feature-selected");
    await context.close();
  }
  {
    const { context, page } = await open(browser, { width: 390, height: 844 }, true);
    await shoot(page, "phone-initial");
    await tapStation(page, "development", "dev::review", true);
    await shoot(page, "phone-station-selected");
    await tapStorage(page, "development", true);
    await shoot(page, "phone-storage-selected");
    await context.close();
  }

  // With motion: the first-load slide, the settled floor, a close-up, a motion sequence and the simplified level.
  {
    const { context, page } = await open(browser, { width: 1440, height: 900 }, false, true);
    await shoot(page, "desktop-motion-initial");
    await page.waitForTimeout(1500);
    await shoot(page, "desktop-motion-settled");

    await lookAtStorage(page, "development", 72);
    await shoot(page, "desktop-closeup-storage");

    await lookAtLine(page, "development", "dev::doing", "dev::release", 72);
    await shoot(page, "desktop-closeup-development");
    const frames = [];
    for (let frame = 1; frame <= 4; frame += 1) {
      frames.push(await shoot(page, `motion-${frame}`));
      await page.waitForTimeout(250);
    }
    const distinct = new Set(frames.map((image) => image.toString("base64"))).size;
    console.log(`motion frames: ${distinct} of 4 distinct`);
    if (distinct < 4) {
      throw new Error("the motion frames do not differ: nothing moves");
    }

    // Hovering an item shows its card.
    const review = await page.evaluate(() => window.issueFactoryFloor.stationScreenCentre("development", "dev::review"));
    const canvas = await page.locator(".canvas-host canvas").boundingBox();
    // The pile waits left of the station, its centre line 1.1 tiles below the point given: hover the item nearest the entrance.
    await page.mouse.move(canvas.x + review.x - 72 * 2, canvas.y + review.y + 72 * 1.1 - 72 * 0.22);
    await page.waitForTimeout(200);
    await shoot(page, "desktop-hover-work-item");

    await page.evaluate(() => window.issueFactoryFloor.lookAt(19, 11, 14));
    await page.waitForTimeout(300);
    const detail = await page.evaluate(() => window.issueFactoryFloor.stats().detail);
    console.log(`zoomed out: detail level ${detail}`);
    await shoot(page, "desktop-simplified");
    await context.close();
  }
  {
    const { context, page } = await open(browser, { width: 390, height: 844 }, true, true);
    await page.waitForTimeout(1500);
    await shoot(page, "phone-motion-initial");
    await context.close();
  }

  // Travel: move work items in the database, reload the snapshot as after a sync, and catch them on their way.
  if (databaseContainer) {
    const { context, page } = await open(browser, { width: 1440, height: 900 }, false, true);
    await page.waitForTimeout(1500);
    const floor = await page.evaluate(() => fetch("/api/floor").then((response) => response.json()));
    const station = (label) => floor.line_floors.flatMap((lineFloor) => lineFloor.station_floors).find((each) => each.step_label === label);
    const crossing = station("technical::validation").floor_work_items[0];
    const exiting = station("functional::validation").floor_work_items[0];
    const moves = [
      { id: crossing.work_item_id, forward: "array_replace(labels, 'technical::validation', 'dev::doing')", back: "array_replace(labels, 'dev::doing', 'technical::validation')" },
      { id: exiting.work_item_id, forward: "array_append(labels, 'functional::no-dev')", back: "array_remove(labels, 'functional::no-dev')" },
    ];
    try {
      for (const move of moves) {
        psql(`UPDATE work_item SET labels = ${move.forward} WHERE id = ${move.id}`);
      }
      await page.evaluate(() => window.issueFactoryReload());
      for (let frame = 1; frame <= 4; frame += 1) {
        await page.waitForTimeout(frame === 1 ? 150 : 250);
        await shoot(page, `travel-${frame}`);
      }
      const travelling = await page.evaluate(() => window.issueFactoryFloor.stats().travelling);
      console.log(`still travelling after the fourth frame: ${travelling}`);
    } finally {
      for (const move of moves) {
        psql(`UPDATE work_item SET labels = ${move.back} WHERE id = ${move.id}`);
      }
    }
    await context.close();
  } else {
    console.log("FACTORY_DB_CONTAINER is not set: no travel sequence");
  }

  // Stress: the floor with 300 made-up items, served instead of /api/floor; frame time measured with motion.
  {
    const probe = await open(browser, { width: 1440, height: 900 }, false);
    const stress = await probe.page.evaluate(async () => {
      const { stressSnapshot } = await import("/src/floor/layout/fixtures/stressSnapshot.ts");
      const floorPlan = await fetch("/api/floor-configuration?only=floor-plan").then((response) => response.json());
      return stressSnapshot(floorPlan, 300);
    });
    await probe.context.close();
    const { context, page } = await open(browser, { width: 1440, height: 900 }, false, true, (fresh) =>
      fresh.route("**/api/floor", (route) => route.fulfill({ json: stress })),
    );
    await page.waitForTimeout(1500);
    const measure = () =>
      page.evaluate(
        () =>
          new Promise((resolve) => {
            const gaps = [];
            let last = performance.now();
            const started = last;
            const step = () => {
              const now = performance.now();
              gaps.push(now - last);
              last = now;
              if (now - started < 3000) {
                requestAnimationFrame(step);
              } else {
                gaps.sort((a, b) => a - b);
                const mean = gaps.reduce((sum, gap) => sum + gap, 0) / gaps.length;
                resolve({ ...window.issueFactoryFloor.stats(), measuredFrames: gaps.length, meanMs: mean, p95Ms: gaps[Math.floor(gaps.length * 0.95)] });
              }
            };
            requestAnimationFrame(step);
          }),
      );
    console.log(`stress (300 items), whole floor: ${JSON.stringify(await measure())}`);
    await shoot(page, "stress-300-work-items");
    await lookAtStorage(page, "development", 60);
    await shoot(page, "stress-storage-overflowing");
    await page.evaluate(() => window.issueFactoryFloor.lookAt(30, 12, 40));
    await page.waitForTimeout(500);
    console.log(`stress (300 items), detailed at 40 px per tile: ${JSON.stringify(await measure())}`);
    await shoot(page, "stress-300-work-items-detailed");
    await context.close();
  }
} finally {
  await browser.close();
}
check("end");
