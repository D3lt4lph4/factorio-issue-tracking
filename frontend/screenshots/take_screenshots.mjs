// Takes screenshots of the running app (dev server on 5174, back end with sample data) with headless Chrome, into screenshots/out/.
// Fails on a console error, a page error or a failed request. Usage: npm run screenshots [-- base-url]
import { mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";

const baseUrl = process.argv[2] ?? "http://localhost:5174/";
const chrome = process.env.CHROME_PATH ?? "C:/Program Files (x86)/Google/Chrome/Application/chrome.exe";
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

async function open(browser, viewport, touch) {
  const context = await browser.newContext({
    viewport,
    deviceScaleFactor: touch ? 2 : 1,
    hasTouch: touch,
    isMobile: touch,
    reducedMotion: "reduce",
  });
  const page = await context.newPage();
  watch(page);
  await page.goto(baseUrl);
  await page.waitForSelector('[data-rendered="true"]', { timeout: 20000 }).catch(() => {
    throw new Error(`the floor did not render${problems.length ? `:\n  ${problems.join("\n  ")}` : ""}`);
  });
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

async function shoot(page, name) {
  const path = join(out, `${name}.png`);
  await page.screenshot({ path });
  check(name);
  console.log(`saved ${path}`);
}

const browser = await chromium.launch({
  executablePath: chrome,
  headless: true,
  args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"],
});
try {
  {
    const { context, page } = await open(browser, { width: 1440, height: 900 }, false);
    await shoot(page, "desktop-initial");
    await tapStation(page, "development", "dev::review", false);
    await shoot(page, "desktop-review-selected");
    await page.locator("button.card").first().click();
    await page.waitForTimeout(300);
    await shoot(page, "desktop-feature-selected");
    await context.close();
  }
  {
    const { context, page } = await open(browser, { width: 390, height: 844 }, true);
    await shoot(page, "phone-initial");
    await tapStation(page, "development", "dev::review", true);
    await shoot(page, "phone-station-selected");
    await context.close();
  }
} finally {
  await browser.close();
}
check("end");
