// Sarvatobhadra görsel regresyonu (Plan 31; yalnızca yerel: `pnpm e2e:visual`). Ayrı dosyadır:
// `visual.spec.ts` eşzamanlı planlarla paylaşılır; "visual" projesi adı `visual.spec.ts` ile biten
// her dosyayı koşar. Temel görüntüler `e2e/sarvatobhadra.visual.spec.ts-snapshots/` altındadır
// (darwin son ekli) ve yerelde üretilir: `pnpm --dir app exec playwright test --project=visual
// sarvatobhadra.visual --update-snapshots`.
import { expect, test, type Page } from "@playwright/test";
import { mockIpc } from "./ipc";

/** Paneli paletten açar ve ızgarayı döner. */
async function openGrid(page: Page) {
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1, name: "Örnek Danışan" })).toBeVisible();
  // Kenar çubuğu kapalı: temel görüntü ızgaranın kendisidir, pano genişliğine bağlı değil.
  await page.keyboard.press("Meta+Backslash");
  await expect(page.getByRole("complementary", { name: "Danışanlar" })).toHaveCount(0);
  await page.keyboard.press("Meta+k");
  const palette = page.getByRole("dialog", { name: "Komut paleti" });
  await palette.getByRole("combobox").fill("sarvatobhadra");
  await palette.getByRole("option", { name: /Sarvatobhadra panelini aç\/kapat/ }).click();
  const panel = page.getByRole("region", { name: "Sarvatobhadra" });
  const table = panel.locator("table.sbc-grid");
  await expect(table.locator("tbody tr")).toHaveCount(9);
  return { panel, table };
}

// Dokuz doğum ve dokuz geçiş grahasıyla ızgara, Ay'ın üç vedhası ve yan köşegenin yolu
// işaretli; açık ve koyu tema.
for (const theme of ["light", "dark"] as const) {
  test(`sarvatobhadra grid ${theme}`, async ({ page }) => {
    await mockIpc(page, { session: true });
    await page.addInitScript((t) => localStorage.setItem("jyotish-desk.theme.v1", t), theme);
    const { table } = await openGrid(page);
    await expect(table.locator("td[data-vedha]")).toHaveCount(3);
    await expect(table.locator("td[data-vedha-path]")).toHaveCount(6);
    await table.scrollIntoViewIfNeeded();
    await expect(table).toHaveScreenshot(`sbc-grid-${theme}.png`);
  });
}

// Başka bir grahanın köşegenleri: iki yanın yolu da üçer hücredir (biçimle ayrışır, renkle
// değil; C9).
test("sarvatobhadra grid with the two diagonal paths of another graha", async ({ page }) => {
  await mockIpc(page, { session: true });
  const { panel, table } = await openGrid(page);
  await panel.getByLabel("Vedha çizgisi").selectOption("Saturn");
  await expect(table.locator("td[data-vedha]")).toHaveCount(3);
  await expect(table.locator("td[data-vedha-path]")).toHaveCount(6);
  await table.scrollIntoViewIfNeeded();
  await expect(table).toHaveScreenshot("sbc-grid-diagonals.png");
});
