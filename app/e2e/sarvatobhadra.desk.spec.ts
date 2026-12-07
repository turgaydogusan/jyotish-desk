// Sarvatobhadra akışı (Plan 31). Ayrı dosyadır: `desk.spec.ts` eşzamanlı planlarla paylaşılır;
// "e2e" projesi adı `desk.spec.ts` ile biten her dosyayı koşar.
import { expect, test } from "@playwright/test";
import { FIXTURE, ipcCalls, mockIpc } from "./ipc";

type SbcCall = { input: { jd_ut: number; time_known: boolean }; transitJdUt: number | null };

test("sarvatobhadra: a palette panel that places the natal and transit grahas in the eighty-one cells", async ({ page }) => {
  await mockIpc(page, { session: true });
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1, name: "Örnek Danışan" })).toBeVisible();
  const calls = async () => (await ipcCalls(page, "compute_sarvatobhadra")) as SbcCall[];
  // Rapor panel açılmadan istenmez (ileri modüller spec'i K1).
  expect(await calls()).toHaveLength(0);

  await page.keyboard.press("Meta+k");
  const palette = page.getByRole("dialog", { name: "Komut paleti" });
  await palette.getByRole("combobox").fill("sarvatobhadra");
  await palette.getByRole("option", { name: /Sarvatobhadra panelini aç\/kapat/ }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  const panel = page.getByRole("region", { name: "Sarvatobhadra" });
  await expect(panel).toBeFocused();
  await expect(panel).toBeInViewport();

  // Izgara dokuz satır dokuz sütundur ve panel bellekten yazılmış tabloyu açıkça söyler (Y4).
  const table = panel.getByRole("table");
  await expect(table.locator("tbody tr")).toHaveCount(9);
  await expect(table.locator("tbody tr").first().locator("td")).toHaveCount(9);
  await expect(panel.getByText(/^Doğrulanmamış tablo:/)).toBeVisible();
  await expect(panel.getByText("Yöntem: sarvatobhadra.grid_v1")).toBeVisible();

  // Doğum Ay'ı Swati'de (28'li sırada 15), geçiş Ay'ı Krittika'dadır (3).
  await expect(table.locator('td[data-nakshatra="15"]').getByRole("button", { name: "Doğum Ay" })).toBeVisible();
  await expect(table.locator('td[data-nakshatra="3"]').getByRole("button", { name: "Geçiş Ay" })).toBeVisible();
  const sent = await calls();
  // İstek doğum haritasını ve deponun anını taşır; an panel açılmadan okunmuştur.
  expect(sent[0].input).toMatchObject({ jd_ut: FIXTURE.opened.chart.jd_ut, time_known: true });
  expect(sent.at(-1)!.transitJdUt).toBe(FIXTURE.transit.snapshot.jd_ut);
});

test("sarvatobhadra: the selected graha's vedha line is marked and the struck natal graha is pinned", async ({ page }) => {
  await mockIpc(page, { session: true });
  await page.goto("/");
  await page.keyboard.press("Meta+k");
  const palette = page.getByRole("dialog", { name: "Komut paleti" });
  await palette.getByRole("combobox").fill("sarvatobhadra");
  await palette.getByRole("option", { name: /Sarvatobhadra panelini aç\/kapat/ }).click();
  const panel = page.getByRole("region", { name: "Sarvatobhadra" });
  const table = panel.getByRole("table");

  // Varsayılan seçim Ay'dır (D21) ve ileri gider: yalnızca karşı vedha, Shravana (23).
  await expect(panel.getByLabel("Vedha çizgisi")).toHaveValue("Moon");
  await expect(table.locator("td[data-vedha]")).toHaveCount(1);
  await expect(table.locator('td[data-vedha="Front"][data-nakshatra="23"]')).toBeVisible();
  await expect(panel.getByText("Ay (Krittika) vedha veriyor: karşı vedha Shravana")).toBeVisible();

  // Vurulan doğum grahası sabitlenir: vurgu panolar arasında ortaktır.
  const struck = panel.getByRole("button", { name: "Ketu", exact: true });
  await struck.click();
  await expect(struck).toHaveAttribute("aria-pressed", "true");

  // Geri giden graha üç yöne de vedha verir.
  await panel.getByLabel("Vedha çizgisi").selectOption("Saturn");
  await expect(table.locator("td[data-vedha]")).toHaveCount(3);
  await expect(panel.getByText("Satürn (Uttara Bhadrapada) vedha veriyor: karşı vedha Hasta; sağ vedha Chitra; sol vedha Uttara Phalguni")).toBeVisible();

  // Düğüm seçilince işaret kalkar ve panel nedenini söyler (D15).
  await panel.getByLabel("Vedha çizgisi").selectOption("Rahu");
  await expect(table.locator("td[data-vedha]")).toHaveCount(0);
  await expect(panel.getByText("Rahu düğümdür: vedha vermez.")).toBeVisible();
});
