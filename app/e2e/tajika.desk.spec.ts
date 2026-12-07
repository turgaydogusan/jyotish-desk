// Varshaphala II akışı (Plan 28): yıl lordu dökümü ve saham tablosu. Ayrı dosyadır:
// `desk.spec.ts` ve `varsha.desk.spec.ts` değişmez; "e2e" projesi adı `desk.spec.ts` ile biten
// her dosyayı koşar.
import { expect, test } from "@playwright/test";
import { ipcCalls, mockIpc } from "./ipc";

test("varshaphala: the year lord with its candidates and the saham table follow the selected year", async ({ page }) => {
  await mockIpc(page, { session: true });
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1, name: "Örnek Danışan" })).toBeVisible();
  await page.keyboard.press("Meta+k");
  const palette = page.getByRole("dialog", { name: "Komut paleti" });
  await palette.getByRole("combobox").fill("varshaphala");
  await palette.getByRole("option", { name: /Varshaphala panelini aç\/kapat/ }).click();
  const panel = page.getByRole("region", { name: "Varshaphala" });
  await expect(panel.getByRole("table", { name: "Varshaphala: yılın olguları" })).toBeVisible();

  // Delhi fikstürünün 27. yılı: gündüz yılı; lagnaya bakan tek aday Satürn.
  await expect(panel.getByText(/^Doğrulanmamış tablo: hadda tablosu/)).toBeVisible();
  await expect(panel.getByText("Gündüz yılı: dönüş anında Güneş ufkun üstünde.")).toBeVisible();
  await expect(panel.getByText("Yıl lordu: Satürn. Yıl lagnasına bakan adayların balası en yüksek olanı.")).toBeVisible();
  const candidates = panel.getByRole("table", { name: "Yıl lordu adayları: panchavargiya bala" });
  await expect(candidates.locator("tbody tr")).toHaveCount(5);
  await expect(candidates.locator("tbody tr[data-chosen] th")).toHaveText("Satürn (yıl lordu)");
  await expect(candidates.locator('tbody tr[data-candidate="Saturn"] td').last()).toHaveText("3. burç · gizli dost bakış");
  await expect(candidates.locator('tbody tr[data-candidate="Sun"]').locator("th, td")).toHaveText([
    "Güneş",
    "muntha lordu",
    "7.50 · Jüpiter, düşman",
    "7.39",
    "3.75 · Venüs, düşman",
    "5.00 · Ay, nötr",
    "5.00 · Güneş, kendi dilimi",
    "28.64",
    "7.16",
    "12. burç · bakış yok",
  ]);
  const sahams = panel.getByRole("table", { name: "Sahamlar" });
  await expect(sahams.locator("tbody tr")).toHaveCount(12);
  await expect(sahams.locator('tbody tr[data-saham="Punya"]').locator("th, td")).toHaveText(["Punya", "İki", "20°32′", "Merkür", "6", "Ay − Güneş + lagna", "eklenmedi"]);
  await expect(sahams.locator('tbody tr[data-saham="Yashas"]').locator("th, td")).toHaveText(["Yashas", "Kov", "28°38′", "Satürn", "2", "Jüpiter − Punya + lagna", "30° eklendi"]);
  await expect(panel.getByText("Yöntem: varsha.tajika_v1")).toBeVisible();
  // Geniş tablo klavyeyle kaydırılır.
  const scroll = panel.getByRole("group", { name: "Yıl lordu adayları: panchavargiya bala" });
  await scroll.focus();
  await expect(scroll).toBeFocused();

  // Sonraki yıl: aynı istek yeni yılın bölümünü de getirir (ayrı komut yoktur).
  await panel.getByRole("button", { name: "Sonraki yıl" }).click();
  await expect(panel.getByText("Yıl lordu: Jüpiter. Yıl lagnasına bakan adayların balası en yüksek olanı.")).toBeVisible();
  await expect(candidates.locator("tbody tr")).toHaveCount(3);
  await expect(candidates.locator("tbody tr").first().locator("td").first()).toHaveText("muntha lordu, doğum lagnasının lordu");
  await expect(sahams.locator('tbody tr[data-saham="Punya"] td').first()).toHaveText("Bal");
  expect(((await ipcCalls(page, "compute_varsha")) as { age: number | null }[]).map((c) => c.age)).toEqual([null, 27]);
});
