import { expect, test, type Page } from "@playwright/test";

function collectBrowserFaults(page: Page): string[] {
  const faults: string[] = [];
  page.on("console", (message) => {
    if (message.type() === "error" || message.type() === "warning") faults.push(`console:${message.type()}:${message.text()}`);
  });
  page.on("pageerror", (error) => faults.push(`page:${error.message}`));
  page.on("requestfailed", (request) => faults.push(`request:${request.url()}:${request.failure()?.errorText ?? "unknown"}`));
  return faults;
}

test.beforeEach(async ({ page }) => {
  await page.goto("/");
  await page.evaluate(() => localStorage.clear());
  await page.reload();
  await expect(page.getByRole("heading", { name: "Find the thing you built." })).toBeVisible();
});

test("happy path traces remembered intent to the canonical origin", async ({ page }, testInfo) => {
  const faults = collectBrowserFaults(page);
  const query = page.getByLabel("What do you remember?");
  await query.fill("agent that monitors research papers and avoids duplicate ideas using sqlite");
  await page.getByText("Trace it").click();
  const first = page.locator(".result-card").first();
  await expect(first).toContainText("Frontier Research Scout");
  await expect(first.getByRole("link", { name: /Open original/ })).toHaveAttribute("href", /^https:\/\/github\.com\//);
  await expect(page.locator(".constellation")).toBeVisible();
  await expect(page.locator("#receipt-detail")).toContainText("wherebuilt-epoch-7");
  if (testInfo.project.name === "desktop") {
    await page.screenshot({ path: "docs/screenshots/desktop.png", fullPage: true, animations: "disabled" });
  } else {
    await page.screenshot({ path: "docs/screenshots/mobile.png", fullPage: true, animations: "disabled" });
  }
  expect(faults).toEqual([]);
});

test("adversarial import preserves the last accepted corpus, then recovery succeeds", async ({ page }) => {
  const faults = collectBrowserFaults(page);
  await expect(page.locator("#corpus-label")).toContainText("epoch 7");
  await page.locator("#file-import").setInputFiles({
    name: "oversized-field.json",
    mimeType: "application/json",
    buffer: Buffer.from('{"version":1,"epoch":9,"label":"broken"}'),
  });
  await expect(page.locator("#notice")).toContainText("not changed");
  await expect(page.locator("#corpus-label")).toContainText("epoch 7");
  await page.locator("#file-import").setInputFiles({
    name: "memory-note.html",
    mimeType: "text/html",
    buffer: Buffer.from("<html><body><h1>Vector memory note</h1><p>Agent recall uses an immutable event log and exact replay.</p><script>window.bad=true</script></body></html>"),
  });
  await expect(page.locator("#notice")).toContainText("accepted locally");
  await expect(page.locator("#corpus-label")).toContainText("epoch 8");
  await page.getByLabel("What do you remember?").fill("immutable event log exact replay");
  await page.getByText("Trace it").click();
  await expect(page.locator(".result-card").first()).toContainText("memory-note.html");
  expect(faults).toEqual([]);
});

test("imported metadata is rendered as text, never markup", async ({ page }) => {
  const faults = collectBrowserFaults(page);
  const corpus = {
    version: 1,
    epoch: 8,
    label: "adversarial metadata corpus",
    refreshed_at: 1_800_000_000,
    artifacts: [{
      id: "malicious-language",
      project_id: "safe-project",
      title: "Safe metadata fixture",
      body: "unique porcupine project recall fixture",
      source: "local_manifest",
      kind: "file",
      canonical_ref: "/tmp/safe-project.json",
      openable: false,
      language: '<img class="injected" src="/spoof.png">',
      updated_at: 1_800_000_000,
      state: "current",
      tags: ["fixture"],
    }],
    relationships: [],
  };
  await page.locator("#file-import").setInputFiles({
    name: "adversarial-metadata.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify(corpus)),
  });
  await expect(page.locator("#notice")).toContainText("accepted locally");
  await page.getByLabel("What do you remember?").fill("unique porcupine project recall");
  await page.getByText("Trace it").click();
  await expect(page.locator(".result-card").first()).toContainText("Safe metadata fixture");
  await expect(page.locator(".injected")).toHaveCount(0);
  await expect(page.locator(".result-meta")).toContainText('<img class="injected" src="/spoof.png">');
  expect(faults).toEqual([]);
});

test("feedback checkpoint and restart restore the exact local branch", async ({ page }) => {
  const faults = collectBrowserFaults(page);
  await page.getByLabel("What do you remember?").fill("bread proof curve sensor calibration");
  await page.getByText("Trace it").click();
  await expect(page.locator(".result-card").first()).toContainText("Loafline");
  const beforeReceipt = await page.locator("#receipt").textContent();
  await page.locator(".result-card").filter({ hasText: "Loafline" }).first().getByRole("button", { name: "This is it" }).click();
  await expect(page.locator("#notice")).toContainText("Local feedback saved");
  const confirmedReceipt = await page.locator("#receipt").textContent();
  expect(confirmedReceipt).not.toBe(beforeReceipt);
  let stored = await page.evaluate(() => JSON.parse(localStorage.getItem("wherebuilt.overlay.v1") ?? "null") as {
    child: Record<string, { confirmed: boolean; dismissed: boolean }>;
    checkpoints: unknown[];
  });
  expect(stored.child["loafline-repo"]).toMatchObject({ confirmed: true, dismissed: false });

  await page.getByText("Checkpoint feedback").click();
  stored = await page.evaluate(() => JSON.parse(localStorage.getItem("wherebuilt.overlay.v1") ?? "null"));
  expect(stored.checkpoints).toHaveLength(1);
  await page.locator(".result-card").filter({ hasText: "Loafline" }).first().getByRole("button", { name: "Not this" }).click();
  stored = await page.evaluate(() => JSON.parse(localStorage.getItem("wherebuilt.overlay.v1") ?? "null"));
  expect(stored.child["loafline-repo"]).toMatchObject({ confirmed: false, dismissed: true });

  await page.getByText("Rollback").click();
  await expect(page.locator("#notice")).toContainText("rolled back");
  stored = await page.evaluate(() => JSON.parse(localStorage.getItem("wherebuilt.overlay.v1") ?? "null"));
  expect(stored.child["loafline-repo"]).toMatchObject({ confirmed: true, dismissed: false });
  await expect(page.locator(".result-card").first()).toContainText("Loafline");
  expect(await page.locator("#receipt").textContent()).toBe(confirmedReceipt);

  await page.reload();
  await expect(page.locator(".result-card").first()).toContainText("Loafline");
  stored = await page.evaluate(() => JSON.parse(localStorage.getItem("wherebuilt.overlay.v1") ?? "null"));
  expect(stored.child["loafline-repo"]).toMatchObject({ confirmed: true, dismissed: false });
  expect(await page.locator("#receipt").textContent()).toBe(confirmedReceipt);
  expect(faults).toEqual([]);
});

test("keyboard focus and reduced motion remain usable", async ({ page }) => {
  const faults = collectBrowserFaults(page);
  await page.emulateMedia({ reducedMotion: "reduce" });
  await page.keyboard.press("Tab");
  await expect(page.locator(".skip-link")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page.locator("#main")).toBeInViewport();
  const overflow = await page.evaluate(() => document.documentElement.scrollWidth - document.documentElement.clientWidth);
  expect(overflow).toBe(0);
  const animations = await page.locator(".node-pulse").evaluateAll((nodes) => nodes.map((node) => getComputedStyle(node).animationDuration));
  expect(animations.every((duration) => Number.parseFloat(duration) <= 0.001)).toBe(true);
  expect(faults).toEqual([]);
});

test("loading, empty results, semantics, and base contrast stay explicit", async ({ page }) => {
  const faults = collectBrowserFaults(page);
  await page.evaluate(() => {
    (window as Window & { sawLoading?: boolean }).sawLoading = false;
    const observer = new MutationObserver(() => {
      if (document.querySelector(".loading-card")) (window as Window & { sawLoading?: boolean }).sawLoading = true;
    });
    const results = document.querySelector("#results");
    if (!results) throw new Error("Results region is missing");
    observer.observe(results, { childList: true, subtree: true });
  });
  await page.getByLabel("What do you remember?").fill("zzzxxyy unrepresented impossible artifact");
  await page.getByText("Trace it").click();
  await expect(page.locator(".empty-card")).toContainText("No grounded match");
  expect(await page.evaluate(() => (window as Window & { sawLoading?: boolean }).sawLoading)).toBe(true);
  await expect(page.getByRole("main")).toBeVisible();
  await expect(page.getByRole("search")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Ranked evidence" })).toBeVisible();

  const contrast = await page.evaluate(() => {
    const channel = (value: number) => {
      const normalized = value / 255;
      return normalized <= 0.03928 ? normalized / 12.92 : ((normalized + 0.055) / 1.055) ** 2.4;
    };
    const luminance = (rgb: string) => {
      const channels = rgb.match(/[\d.]+/g);
      if (!channels) throw new Error(`Cannot parse color: ${rgb}`);
      const [red = 0, green = 0, blue = 0] = channels.slice(0, 3).map(Number);
      return 0.2126 * channel(red) + 0.7152 * channel(green) + 0.0722 * channel(blue);
    };
    const heading = document.querySelector("h1");
    if (!heading) throw new Error("Primary heading is missing");
    const foreground = luminance(getComputedStyle(heading).color);
    const background = luminance(getComputedStyle(document.body).backgroundColor);
    return (Math.max(foreground, background) + 0.05) / (Math.min(foreground, background) + 0.05);
  });
  expect(contrast).toBeGreaterThanOrEqual(4.5);
  expect(faults).toEqual([]);
});
