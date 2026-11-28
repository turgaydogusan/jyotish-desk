// Tutulma satırları akışı (Plan 30). Ayrı dosyadır: `desk.spec.ts` eşzamanlı planlarla paylaşılır;
// "e2e" projesi adı `desk.spec.ts` ile biten her dosyayı koşar.
import { expect, test } from "@playwright/test";
import { FIXTURE, ipcCalls, mockIpc } from "./ipc";

type EventCall = { spec: { kinds: string[]; grahas: string[]; natal: { jd_ut: number } | null }; searchId: number };

test("eclipses: the event search lists solar and lunar eclipses with their type, places, visibility and a row that moves the transit date", async ({ page }) => {
  await mockIpc(page, { session: true });
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1, name: "Örnek Danışan" })).toBeVisible();
  await page.keyboard.press("Meta+k");
  const palette = page.getByRole("dialog", { name: "Komut paleti" });
  await palette.getByRole("combobox").fill("olay ara");
  await palette.getByRole("option", { name: /Olay araması panelini aç\/kapat/ }).click();
  await expect(page.getByRole("dialog")).toHaveCount(0);
  const panel = page.getByRole("region", { name: "Olay araması" });

  // Varsayılan seçim değişmedi: tutulmalar işaretsizdir. Yalnızca tutulmalar seçilir; graha
  // seçimi boşaltılsa da aranabilir.
  const solar = panel.getByRole("checkbox", { name: "Güneş tutulması" });
  const lunar = panel.getByRole("checkbox", { name: "Ay tutulması" });
  await expect(solar).not.toBeChecked();
  await expect(lunar).not.toBeChecked();
  for (const name of ["Burç girişi", "R başlangıcı", "R bitişi"]) await panel.getByRole("checkbox", { name, exact: true }).uncheck();
  for (const name of ["Jüpiter", "Satürn", "Rahu"]) await panel.getByRole("checkbox", { name, exact: true }).uncheck();
  await solar.check();
  await lunar.check();
  await panel.getByRole("button", { name: "Ara", exact: true }).click();

  const view = FIXTURE.eclipses.year;
  const table = panel.getByRole("table", { name: "Olaylar" });
  await expect(table.locator("tbody tr")).toHaveCount(view.events.length);
  const eclipses = table.locator('tbody tr[data-event$="Eclipse"]');
  await expect(eclipses).toHaveCount(4);
  // 8 Nisan 2024 tam güneş tutulması: İstanbul'dan görünmez; Güneş ve Ay Balık'ta, Revati'de.
  const total = eclipses.nth(1);
  await expect(total.locator("td").first()).toContainText("Güneş tutulması (tam)");
  await expect(total.locator("li")).toHaveText(["Seçilen yerden görünmez"]);
  await expect(total.locator("td").nth(1)).toHaveText("Güneş: Bal · Revati; Ay: Bal · Revati");
  // 18 Eylül 2024 parçalı ay tutulması: görünür; yerel en büyük evre ve büyüklük yazılır.
  const partial = eclipses.nth(2);
  await expect(partial.locator("td").first()).toContainText("Ay tutulması (parçalı)");
  await expect(partial.locator("li")).toHaveText(["Seçilen yerden görünür: yerel en büyük evre 05:44, büyüklük 0,09"]);
  await expect(panel.getByText(/doğum grahalarına yakınlık orbu 3°/)).toBeVisible();

  const calls = (await ipcCalls(page, "event_search")) as EventCall[];
  expect(calls).toHaveLength(1);
  expect(calls[0].spec).toMatchObject({ kinds: ["SolarEclipse", "LunarEclipse"], grahas: [] });
  // Doğum verisi yakınlık olguları için gider.
  expect(calls[0].spec.natal).toMatchObject({ jd_ut: FIXTURE.opened.chart.jd_ut });

  // Satırdaki an (en büyük evre) transit tarihini o ana götürür; odak yerinde durur.
  const before = (await ipcCalls(page, "transits_at")).length;
  const button = total.getByRole("button").first();
  await button.focus();
  await page.keyboard.press("Enter");
  await expect.poll(async () => (await ipcCalls(page, "transits_at")).length).toBe(before + 1);
  const moved = (await ipcCalls(page, "transits_at")).at(-1) as { at: { Jd: number } };
  expect(moved.at).toEqual({ Jd: view.eclipses[1].facts.max_jd_ut });
  await expect(button).toBeFocused();
});
