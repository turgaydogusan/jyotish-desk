import { screen, within } from "@testing-library/react";
import { beforeEach, expect, test, vi } from "vitest";

vi.mock("../api", () => ({ api: { computeVarsha: vi.fn(), saveVarshaChart: vi.fn(), setAppPrefs: vi.fn(), searchPlaces: vi.fn() } }));

import { api } from "../api";
import type { TajikaReport } from "../bindings";
import { en } from "../i18n/en";
import { fr } from "../i18n/fr";
import { tr } from "../i18n/tr";
import type { Panel } from "../layout/model";
import { VarshaPanel } from "../panels/VarshaPanel";
import { fixture, unknownTimeOpened } from "../test/fixture";
import { renderWithStores } from "../test/render";
import { PANCHA_PARTS, TajikaSections } from "./TajikaSections";
import { resetVarshaAge } from "./yearStore";

/** Delhi fikstürünün süren yılı (27. yıl): gündüz; beş ayrı aday; yıl lordu Satürn. */
const current = (): TajikaReport => {
  const tajika = fixture().varsha.current.report.tajika;
  if (tajika === null) throw new Error("the fixture carries the tajika section");
  return tajika;
};
const cells = (row: HTMLElement) => [...row.querySelectorAll("th, td")].map((c) => c.textContent);
const rows = (table: HTMLElement) => within(table).getAllByRole("row").slice(1).map(cells);
const candidates = () => screen.getByRole("table", { name: "Yıl lordu adayları: panchavargiya bala" });
const sahams = () => screen.getByRole("table", { name: "Sahamlar" });
const PANEL: Panel = { id: "vp", kind: "varsha", x: 0, y: 0, w: 7, h: 24, settings: {} };

beforeEach(() => {
  resetVarshaAge();
  for (const f of Object.values(api)) vi.mocked(f).mockReset();
});

test("names day or night, the year lord and the rule that chose it, under the unverified note", () => {
  renderWithStores(<TajikaSections tajika={current()} />);
  expect(screen.getByRole("note")).toHaveTextContent(/^Doğrulanmamış tablo: hadda tablosu, panchavargiya puanları/);
  expect(screen.getByText("Gündüz yılı: dönüş anında Güneş ufkun üstünde.")).toBeInTheDocument();
  const lord = screen.getByText("Yıl lordu: Satürn. Yıl lagnasına bakan adayların balası en yüksek olanı.");
  expect(lord).toHaveAttribute("data-year-lord", "Saturn");
  expect(screen.getByText("Yöntem: varsha.tajika_v1")).toBeInTheDocument();
  expect(screen.getByText(/^Bala yirmi üzerindendir/)).toBeInTheDocument();
});

test("lists every candidate with its offices, the five parts, the bala and the aspect on the lagna", () => {
  renderWithStores(<TajikaSections tajika={current()} />);
  const table = candidates();
  expect(within(table).getAllByRole("columnheader").map((h) => h.textContent)).toEqual(["Aday", "Görevler", "Kshetra", "Uccha", "Hadda", "Drekkana", "Navamsha", "Toplam", "Bala", "Yıl lagnasına bakış"]);
  const body = rows(table);
  expect(body.map((r) => r[0])).toEqual(["Güneş", "Merkür", "Satürn (yıl lordu)", "Mars", "Jüpiter"]);
  // Güneş Yay'da (lordu Jüpiter, Güneş'ten 7. burçta: düşman → 7,5); yıl lagnası Oğlak'tan
  // 12. burç: bakış yok. Kalemler: 7,5 + 7,39 + 3,75 + 5 + 5 = 28,64; bala 7,16.
  expect(body[0]).toEqual(["Güneş", "muntha lordu", "7.50 · Jüpiter, düşman", "7.39", "3.75 · Venüs, düşman", "5.00 · Ay, nötr", "5.00 · Güneş, kendi dilimi", "28.64", "7.16", "12. burç · bakış yok"]);
  // Satürn Balık'ta, Oğlak'tan 3. burç: gizli dost bakış; lagnaya bakan tek adaydır.
  expect(body[2]).toEqual([
    "Satürn (yıl lordu)",
    "yıl lagnasının lordu",
    "7.50 · Jüpiter, düşman",
    "5.34",
    "3.75 · Venüs, düşman",
    "10.00 · Satürn, kendi dilimi",
    "3.75 · Ay, dost",
    "30.34",
    "7.58",
    "3. burç · gizli dost bakış",
  ]);
  expect(body.map((r) => r[1])).toEqual(["muntha lordu", "doğum lagnasının lordu", "yıl lagnasının lordu", "üçlülük lordu", "gün-gece lordu"]);
  // Seçilen aday sözcükle ve satır özniteliğiyle işaretlidir; renk anlam taşımaz (C9).
  expect(table.querySelectorAll("tr[data-chosen]")).toHaveLength(1);
  expect(table.querySelector('tr[data-candidate="Saturn"]')).toHaveAttribute("data-chosen", "true");
  expect(screen.getByRole("group", { name: "Yıl lordu adayları: panchavargiya bala" })).toHaveAttribute("tabindex", "0");
});

test("a candidate with several offices lists them in the office order", () => {
  // 28. yıl (fikstürün `next` raporu): Merkür iki, Venüs iki görev tutar; yıl lordu Jüpiter.
  const next = fixture().varsha.next.report.tajika!;
  renderWithStores(<TajikaSections tajika={next} />);
  const body = rows(candidates());
  expect(body.map((r) => [r[0], r[1]])).toEqual([
    ["Merkür", "muntha lordu, doğum lagnasının lordu"],
    ["Venüs", "yıl lagnasının lordu, üçlülük lordu"],
    ["Jüpiter (yıl lordu)", "gün-gece lordu"],
  ]);
  expect(body[2][9]).toBe("4. burç · gizli düşman bakış");
});

test("lists the twelve sahams with sign, degree, lord, house, the formula used and the 30° rule", () => {
  renderWithStores(<TajikaSections tajika={current()} />);
  const table = sahams();
  expect(within(table).getAllByRole("columnheader").map((h) => h.textContent)).toEqual(["Saham", "Burç", "Derece", "Lord", "Ev", "Formül", "30° kuralı"]);
  const body = rows(table);
  // Saham adları transliterasyondur ve çevrilmez (K11).
  expect(body.map((r) => r[0])).toEqual(["Punya", "Vidya", "Yashas", "Mahatmya", "Bhratri", "Pitri", "Matri", "Putra", "Vivaha", "Karma", "Roga", "Shatru"]);
  // Punya 80,54° → İkizler 20°32′; Oğlak lagnasından 6. ev.
  expect(body[0]).toEqual(["Punya", "İki", "20°32′", "Merkür", "6", "Ay − Güneş + lagna", "eklenmedi"]);
  // Yashas, Punya'yı terim olarak kullanır; 328,65° → Kova 28°38′; 30° eklenmiş.
  expect(body[2]).toEqual(["Yashas", "Kov", "28°38′", "Satürn", "2", "Jüpiter − Punya + lagna", "30° eklendi"]);
  // Roga'nın eksileni lagnadır.
  expect(body[10]).toEqual(["Roga", "Baş", "29°10′", "Merkür", "9", "lagna − Ay + lagna", "eklenmedi"]);
  expect(screen.getByRole("group", { name: "Sahamlar" })).toHaveAttribute("tabindex", "0");
});

test("a night year says so and marks the sahams that use the night form", () => {
  const base = current();
  const night: TajikaReport = {
    ...base,
    day: false,
    year_lord: { ...base.year_lord, lord: "Sun", rule: "MunthaLord" },
    sahams: base.sahams.map((s) => (s.id === "Punya" ? { ...s, swapped: true, minuend: s.subtrahend, subtrahend: s.minuend } : s)),
  };
  renderWithStores(<TajikaSections tajika={night} />);
  expect(screen.getByText("Gece yılı: dönüş anında Güneş ufkun altında.")).toBeInTheDocument();
  expect(screen.getByText("Yıl lordu: Güneş. Hiçbir aday yıl lagnasına bakmıyor: muntha lordu.")).toBeInTheDocument();
  expect(rows(sahams())[0][5]).toBe("Güneş − Ay + lagna (gece biçimi)");
  expect(rows(sahams())[1][5]).toBe("Güneş − Ay + lagna");
  expect(rows(candidates())[0][0]).toBe("Güneş (yıl lordu)");
});

test("the Varshaphala panel shows the section under the annual chart, and a note when the birth time is unknown", async () => {
  vi.mocked(api.computeVarsha).mockResolvedValue({ status: "ok", data: fixture().varsha.current });
  const known = renderWithStores(<VarshaPanel panel={PANEL} />);
  await screen.findByRole("table", { name: "Varshaphala: yılın olguları" });
  expect(screen.getAllByRole("table").map((t) => t.querySelector("caption")?.textContent)).toEqual(["Varshaphala: yılın olguları", "Yıllık harita konumları", "Yıl lordu adayları: panchavargiya bala", "Sahamlar"]);
  expect(screen.queryByText("Yıl lordu ve sahamlar da lagna ister: hesaplanmadı.")).toBeNull();
  // Bölüm yeni bir istek yapmaz: aynı raporun alanıdır.
  expect(api.computeVarsha).toHaveBeenCalledTimes(1);
  known.unmount();

  vi.mocked(api.computeVarsha).mockResolvedValue({ status: "ok", data: fixture().varsha.time_unknown });
  renderWithStores(<VarshaPanel panel={PANEL} />, { opened: unknownTimeOpened() });
  await screen.findByRole("table", { name: "Varshaphala: yılın olguları" });
  expect(screen.getByText("Yıl lordu ve sahamlar da lagna ister: hesaplanmadı.")).toBeInTheDocument();
  expect(screen.queryByRole("table", { name: "Sahamlar" })).toBeNull();
  expect(screen.queryByText(/^Doğrulanmamış tablo: hadda/)).toBeNull();
});

test("the texts exist in three languages; classical names are not translated", () => {
  expect(PANCHA_PARTS).toEqual(["Kshetra", "Uccha", "Hadda", "Drekkana", "Navamsha"]);
  for (const lang of [tr, en, fr]) {
    expect(Object.keys(lang.tajika.rule)).toEqual(["Strongest", "MoreOffices", "OfficeOrder", "MunthaLord"]);
    expect(Object.keys(lang.tajika.office)).toEqual(["MunthaLord", "NatalLagnaLord", "AnnualLagnaLord", "TrirashiLord", "DayNightLord"]);
    expect(Object.keys(lang.tajika.standing)).toEqual(["Own", "Friend", "Neutral", "Enemy"]);
    expect(Object.keys(lang.tajika.aspect)).toEqual(["OpenFriend", "SecretFriend", "SecretEnemy", "OpenEnemy", "none"]);
    expect(lang.tajika.sahamCol.saham).toBe("Saham");
    expect(lang.tajika.col.bala).toBe("Bala");
    expect(lang.tajika.lagna).toBe("lagna");
  }
  expect([tr.tajika.unverified, en.tajika.unverified, fr.tajika.unverified].map((s) => s.split(":")[0].trim())).toEqual(["Doğrulanmamış tablo", "Unverified table", "Table non vérifiée"]);
  expect(tr.tajika.unverified).toContain("Tajika drekkana lordları");
  expect(tr.tajika.unverified).toContain("gündüz-gece okuması");
  expect(en.tajika.unverified).toContain("Tajika drekkana lords");
  expect(en.tajika.unverified).toContain("day or night reading");
  expect(fr.tajika.unverified).toContain("maîtres des drekkana Tajika");
  expect(fr.tajika.unverified).toContain("lecture du jour ou de la nuit");
  expect(tr.tajika.aspectValue).toBe("{{house}}. burç · {{kind}}");
  expect(en.tajika.aspectValue).toBe("{{house}} from the lagna · {{kind}}");
  expect(fr.tajika.aspectValue).toBe("{{house}}ᵉ depuis le lagna · {{kind}}");
  // Fransızca metinler tipografik kesme işareti kullanır (C12).
  expect(JSON.stringify(fr.tajika)).not.toContain("'");
});
