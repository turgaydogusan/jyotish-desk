// Tauri IPC taklidi: `@tauri-apps/api/core` `window.__TAURI_INTERNALS__.invoke` çağırır.
// Yanıtlar gerçek veri fikstüründen (ui/test/fixtures/delhi.json, ui_fixture.rs üretir);
// her çağrı `window.__ipcCalls`'a yazılır, testler kayıtları buradan okur.
import { readFileSync } from "node:fs";
import type { Page } from "@playwright/test";
import type { EventSearchSpec, EventSearchView } from "../ui/bindings";

export const FIXTURE = JSON.parse(readFileSync(new URL("../ui/test/fixtures/delhi.json", import.meta.url), "utf8"));
// Geçiş araçlarının fikstürleri (Plan 26) ayrı dosyalardadır; taklit onları `fixture.transit_tools` altında görür.
FIXTURE.transit_tools = { sankranti: JSON.parse(readFileSync(new URL("../ui/test/fixtures/sankranti.json", import.meta.url), "utf8")) };
FIXTURE.transit_tools.ephemeris = JSON.parse(readFileSync(new URL("../ui/test/fixtures/ephemeris.json", import.meta.url), "utf8"));
// Sarvatobhadra (Plan 31) da ayrı bir dosyadadır: taklit onu `fixture.sarvatobhadra` altında görür.
FIXTURE.sarvatobhadra = JSON.parse(readFileSync(new URL("../ui/test/fixtures/sarvatobhadra.json", import.meta.url), "utf8"));
// Tutulma fikstürü (Plan 30) ayrı dosyadadır; taklit onu `fixture.eclipses` altında görür.
FIXTURE.eclipses = JSON.parse(readFileSync(new URL("../ui/test/fixtures/eclipses.json", import.meta.url), "utf8"));
FIXTURE.mundane = JSON.parse(readFileSync(new URL("../ui/test/fixtures/mundane.json", import.meta.url), "utf8"));

export interface IpcOptions {
  /** `restore_session` dönüşü: `true` Delhi haritası, `false` oturum yok. */
  session: boolean;
  /** Doğum saati bilinmeyen harita: uyarı ve notlar basılır (baskının en uzun sayfaları). */
  unknownTime?: boolean;
  /** Uyum: eş haritanın (Ayşe) doğum saati bilinmiyor; `chart_input` `time_known: false` döner. */
  partnerUnknownTime?: boolean;
  /** Açık harita Placidus ayarlıdır (`bhava.chart_placidus`): chalit görünümünde üç graha yer değiştirir. */
  placidus?: boolean;
}

export async function mockIpc(page: Page, { session, unknownTime = false, partnerUnknownTime = false, placidus = false }: IpcOptions) {
  await page.addInitScript(
    ({ fixture, session, unknownTime, partnerUnknownTime, placidus }) => {
      if (placidus) {
        fixture.opened.chart = fixture.bhava.chart_placidus;
        fixture.opened.calc_settings = fixture.bhava.chart_placidus.meta.settings;
      }
      if (unknownTime) {
        fixture.opened.chart_record.birth.time = null;
        fixture.opened.chart_record.birth.time_certainty = "Unknown";
        fixture.opened.chart_record.resolved.warnings = ["TimeUnknownNoon"];
      }
      const calls: { cmd: string; args: unknown }[] = [];
      Object.assign(window, { __ipcCalls: calls });
      // İkinci danışan: aynı hesaplanmış harita, başka kimlik ve ad (arayüz hesap yapmaz).
      const ayse = structuredClone(fixture.opened);
      ayse.client = { ...ayse.client, id: 2, uuid: "00000000-0000-4000-8000-000000000003", name: "Ayşe Yılmaz", last_chart_id: 20 };
      ayse.chart_record = { ...ayse.chart_record, id: 20, client_id: 2, uuid: "00000000-0000-4000-8000-000000000004" };
      ayse.recent_notes = [];
      // Ayşe'nin haritası uyum fikstürünün eş haritasıdır: girdisi ve raporlar fikstürden gelir.
      const partnerUuid: string = ayse.chart_record.uuid;
      const isOpenChart = (input: { jd_ut: number }) => input.jd_ut === fixture.opened.chart.jd_ut;
      const opened: Record<number, typeof ayse> = { 1: fixture.opened, 2: ayse };
      const clients = () => [opened[2].client, opened[1].client];
      // Notlar bellek içi; kimlik ve zaman sırayla artar.
      const notes: { id: number; uuid: string; client_id: number; chart_id: number | null; body: string; created_at: string; updated_at: string }[] = [];
      let noteSeq = 0;
      // Etiketler bellek içi: harita kimliği → etiketler (Rust normalleştirmesi taklit edilmez).
      const tags: Record<number, string[]> = {};
      // Tercihler ve kayıtlı muhurta süzgeçleri bellek içi: bulunulan yer penceresi ve süzgeç
      // kaydı gerçek bir gidiş dönüş görür.
      let prefs = fixture.prefs.prefs;
      let muhurtaFilters: unknown[] = [];
      // Kayıtlı aramalar bellek içi: yalnızca ad ve sorgu.
      let savedSearches: { id: number; name: string; query: unknown; updated_at: string }[] = [];
      // Bu oturumda kurulan prashna haritaları: harita kimliği → açılan kayıt.
      const prashnas: Record<number, typeof ayse> = {};
      const mundaneCharts: (typeof ayse.chart_record)[] = [];
      const chartOf = (clientId: number) => opened[clientId].chart_record.id;
      const stamp = () => new Date(Date.UTC(2026, 10, 25, 10, 0, noteSeq)).toISOString();
      const respond: Record<string, (args: Record<string, unknown>) => unknown> = {
        open_client: (args) => opened[args.clientId as number],
        list_clients: (args) => clients().slice(0, args.limit as number),
        list_clients_by_tag: (args) => clients().filter((c) => (tags[chartOf(c.id)] ?? []).includes(String(args.tag))).slice(0, args.limit as number),
        search_clients: (args) => {
          const q = String(args.query).toLocaleLowerCase("tr");
          return clients()
            .filter((c) => c.name.toLocaleLowerCase("tr").includes(q))
            .map((client) => ({ client, matched: "Name", snippet: null }))
            .slice(0, args.limit as number);
        },
        list_tags: () => {
          const count = new Map<string, number>();
          for (const list of Object.values(tags)) for (const t of list) count.set(t, (count.get(t) ?? 0) + 1);
          return [...count].map(([name, charts]) => ({ name, charts }));
        },
        list_charts: (args) => [...mundaneCharts.filter((chart) => chart.client_id === args.clientId), opened[args.clientId as number].chart_record],
        set_chart_tags: (args) => {
          tags[args.chartId as number] = (args.tags as string[]).filter((t) => t.trim() !== "");
          return tags[args.chartId as number];
        },
        list_notes: (args) => notes.filter((n) => n.client_id === args.clientId).reverse(),
        add_note: (args) => {
          noteSeq += 1;
          const n = { id: noteSeq, uuid: `note-${noteSeq}`, client_id: args.clientId as number, chart_id: args.chartId as number | null, body: String(args.body), created_at: stamp(), updated_at: stamp() };
          notes.push(n);
          return n;
        },
        update_note: (args) => {
          const n = notes.find((x) => x.id === args.noteId)!;
          n.body = String(args.body);
          return n;
        },
        delete_note: (args) => {
          const at = notes.findIndex((x) => x.id === args.noteId);
          if (at < 0) throw { code: "ipc", params: { detail: `no note ${String(args.noteId)}` } };
          notes.splice(at, 1);
          return null;
        },
        restore_session: () => (session ? fixture.opened : null),
        load_panel_layout: () => null,
        get_app_prefs: () => ({ ...fixture.prefs, prefs }),
        set_app_prefs: (args) => {
          prefs = args.prefs as typeof prefs;
          return null;
        },
        // Yeniden hesap taklit edilmez: aynı harita, yeni ayarların kopyasıyla döner.
        save_calc_settings: (args) => ({ ...fixture.opened.chart, meta: { ...fixture.opened.chart.meta, settings: args.settings } }),
        save_panel_layout: () => null,
        save_view_state: () => null,
        keep_stored_moment: () => fixture.opened,
        update_client: (args) => ({ ...opened[args.clientId as number].client, name: args.name, gender: args.gender }),
        create_client: () => fixture.opened,
        update_chart: () => fixture.opened,
        search_places: (args) => {
          if (args.query !== "Dallas") return fixture.places;
          const { place, tz } = fixture.mundane.place_eclipse;
          return [{ ...place, geoname_id: 4684888, timezone: tz.Iana }];
        },
        preview_moment: () => fixture.preview,
        dasha_children: (args) =>
          JSON.stringify(args.path) === JSON.stringify(fixture.dasha_children.path) ? fixture.dasha_children.periods : [],
        transits_at: () => fixture.transit,
        // Geçiş araçları (Plan 26): fikstürdeki gerçek sonuçlar. Liste yıla göre yeniden hesaplanmaz:
        // istenen yıl yanıtın `year` alanına yazılır.
        sankranti_list: (args) => ({ ...fixture.transit_tools.sankranti.list, year: args.year ?? fixture.transit_tools.sankranti.list.year }),
        // Tablo aya göre yeniden hesaplanmaz: istenen ay yanıtın `month` alanına yazılır.
        ephemeris_month: (args) => ({ ...fixture.transit_tools.ephemeris.month, month: args.month ?? fixture.transit_tools.ephemeris.month.month }),
        // Adım aritmetiği taklit edilmez (Rust testlerindedir): her birim sabit bir gün sayısıdır.
        transit_step: (args) => {
          const request = args.request as { jd_ut: number; unit: "Hour" | "Day" | "Week" | "Month" | "Year"; count: number };
          const days = { Hour: 1 / 24, Day: 1, Week: 7, Month: 30, Year: 365 }[request.unit];
          const jd = request.jd_ut + request.count * days;
          return { jd_ut: jd, utc: new Date((jd - 2440587.5) * 86_400_000).toISOString() };
        },
        // Bakış tablosu yeniden hesaplanmaz: fikstürdeki gerçek sonuç döner.
        compute_drishti: () => fixture.drishti,
        // Bhava tablosu ve Sudarshana chakra (Plan 25): fikstürdeki gerçek sonuçlar. Tablo
        // girdinin ev sistemine göre seçilir; saat bilinmiyorsa Rust tabloyu `null`, chakrayı
        // lagna halkası olmadan döner.
        compute_bhava_table: (args) => {
          const input = args.input as { time_known: boolean; settings: { house_system: string } };
          if (!input.time_known) return null;
          if (input.settings.house_system === "Sripati") return fixture.bhava.table_sripati;
          return input.settings.house_system === "Placidus" ? fixture.bhava.table_placidus : fixture.bhava.table;
        },
        compute_sudarshana: (args) => ((args.input as { time_known: boolean }).time_known ? fixture.bhava.sudarshana : fixture.bhava.sudarshana_time_unknown),
        // Jaimini raporu: fikstürdeki gerçek sonuç; saat bilinmiyorsa Rust padaları boş döner.
        compute_jaimini: (args) =>
          (args.input as { time_known: boolean }).time_known ? fixture.jaimini : { ...fixture.jaimini, arudhas: null },
        // Chara dasha: fikstürdeki gerçek sonuç; saat bilinmiyorsa Rust dashayı `null`, alt
        // dönemleri boş liste, anın yolunu `null` döner. 3. seviye yalnızca fikstürde bulunan iki
        // yol için vardır; transit anının yolu sabittir.
        compute_chara_dasha: (args) => ((args.input as { time_known: boolean }).time_known ? fixture.chara_dasha : null),
        chara_dasha_children: (args) => {
          if (!(args.input as { time_known: boolean }).time_known) return [];
          const asked = JSON.stringify([args.cycle, args.path]);
          if (asked === JSON.stringify([fixture.chara_dasha_children.cycle, fixture.chara_dasha_children.path])) return fixture.chara_dasha_children.periods;
          if (asked === JSON.stringify([fixture.chara_dasha_at.cycle, fixture.chara_dasha_at.signs.slice(0, 2)])) return fixture.chara_dasha_at_children;
          return [];
        },
        chara_dasha_at: (args) => ((args.input as { time_known: boolean }).time_known ? fixture.chara_dasha_at : null),
        // Shadbala: fikstürdeki gerçek sonuç; saat bilinmiyorsa Rust `null` döner.
        compute_shadbala: (args) => ((args.input as { time_known: boolean }).time_known ? fixture.shadbala : null),
        // Doğum anı ekleri (Plan 23): fikstürdeki gerçek sonuçlar. Navatara transit anı verilmezse
        // yalnızca doğum tablosunu döner (Rust'taki gibi).
        compute_panchang_extras: () => fixture.natal_extras.panchang_extras,
        compute_navatara: (args) => (args.transitJdUt === null ? { ...fixture.natal_extras.navatara, transit: null, transit_jd_ut: null } : fixture.natal_extras.navatara),
        compute_vimshopaka: () => fixture.natal_extras.vimshopaka,
        // Sarvatobhadra (Plan 31): fikstürdeki gerçek sonuçlar. Transit anı verilmezse yalnızca
        // doğum yerleşimi döner (Rust'taki gibi); verilirse yanıt istenen anı taşır.
        compute_sarvatobhadra: (args) => (args.transitJdUt === null ? fixture.sarvatobhadra.natal : { ...fixture.sarvatobhadra.with_transit, transit_jd_ut: args.transitJdUt }),
        // Yogalar: fikstürdeki iki gerçek sonuç (doğum saati bilinen ve bilinmeyen girdi).
        compute_yogas: (args) => ((args.input as { time_known: boolean }).time_known ? fixture.yogas : fixture.yogas_time_unknown),
        // Avasthalar: fikstürdeki iki gerçek sonuç (doğum saati bilinen ve bilinmeyen girdi).
        compute_avasthas: (args) => ((args.input as { time_known: boolean }).time_known ? fixture.avasthas : fixture.avasthas_time_unknown),
        // Varshaphala (Plan 27): fikstürdeki gerçek sonuçlar. Doğum saati bilinmiyorsa Rust yıllık
        // haritayı ve munthayı boş döner; 27 yaşı sonraki yıldır, öteki her istek (yaşsız istek
        // dahil) süren yıldır. Kayıt, açık haritanın kaydından türetilmiş bir olay haritası döner.
        compute_varsha: (args) => {
          if (!(args.input as { time_known: boolean }).time_known) return fixture.varsha.time_unknown;
          return args.age === 27 ? fixture.varsha.next : fixture.varsha.current;
        },
        save_varsha_chart: (args) => ({ ...fixture.opened.chart_record, id: 900 + (args.age as number), uuid: "00000000-0000-4000-8000-000000000031", kind: "Event", label: `Varshaphala ${args.age === 27 ? 2027 : 2026}-01-01` }),
        // Uyum: eş haritanın girdisi ve kısa kimliği; başka kimlik `null` döner (harita yok).
        // Rapor yeniden hesaplanmaz, rollerden seçilir: açık harita damat rolündeyse `report`,
        // gelin rolündeyse `report_swapped`; gelin rolündeki eşin doğum saati bilinmiyorsa
        // `report_time_unknown`. Bu ikisinin birleşimi fikstürde yoktur ve hata verir.
        chart_input: (args) => (args.chartUuid === partnerUuid ? { ...fixture.compat.input, time_known: !partnerUnknownTime } : null),
        chart_brief: (args) => (args.chartUuid === partnerUuid ? { ...fixture.compat.brief, client_name: ayse.client.name } : null),
        compute_compat: (args) => {
          const groom = args.groom as { jd_ut: number; time_known: boolean };
          const bride = args.bride as { jd_ut: number; time_known: boolean };
          if (!isOpenChart(groom)) {
            // Fikstürde roller değişmişken eşin doğum saatinin bilinmediği rapor yoktur: yaklaşık
            // olmayan rapor sessizce dönmez.
            if (!groom.time_known) throw { code: "ipc", params: { detail: "no fixture: swapped roles with an unknown birth time" } };
            return fixture.compat.report_swapped;
          }
          return bride.time_known ? fixture.compat.report : fixture.compat.report_time_unknown;
        },
        // Muhurta: gün yeniden hesaplanmaz, fikstürdeki gerçek gün döner. Arama fikstürün üç
        // dilimini imlecin sırasıyla verir (ilk çağrıda imleç yoktur).
        day_panchang: () => fixture.muhurta.day,
        muhurta_search: (args) => {
          const cursor = args.cursor as { cursor: { chunk: number } } | null;
          return fixture.muhurta.pages[cursor === null ? 0 : cursor.cursor.chunk];
        },
        // Transit takvimi (Plan 29): ay yeniden hesaplanmaz, fikstürün ayları döner. Ay verilmemişse
        // ya da Kasım 2026 ise bugünün ayı (süzgeç Ay'ı ya da doğum boylamına gelişleri içeriyorsa
        // bütün olaylarıyla), Aralık 2026 ise sonraki ay; başka bir ay Rust'taki gibi alan adlı hatadır.
        month_calendar: (args) => {
          const request = args.request as { month: { year: number; month: number } | null; filter: { kinds: string[]; moon: boolean } };
          const asked = request.month;
          if (asked !== null && asked.year === 2026 && asked.month === 12) return fixture.calendar.month_next;
          if (asked !== null && !(asked.year === 2026 && asked.month === 11)) throw { code: "invalid_calendar_input", params: { field: "month" } };
          return request.filter.moon || request.filter.kinds.includes("TransitToNatal") ? fixture.calendar.month_full : fixture.calendar.month;
        },
        load_muhurta_filters: () => muhurtaFilters,
        save_muhurta_filters: (args) => {
          muhurtaFilters = args.filters as unknown[];
          return muhurtaFilters;
        },
        // Prashna: harita yeniden hesaplanmaz. Sayı verilmişse fikstürün sayı prashnası (54),
        // verilmemişse zaman prashnası döner; soru ve odak evi isteğinkidir. Açılan harita
        // danışanın haritaları arasına girer; soru ve odak evi kaydı bellek içidir.
        create_prashna: (args) => {
          const request = args.request as { client_id: number | null; number: number | null; question: string; focus_house: number | null };
          const base = structuredClone(request.number === null ? fixture.prashna.opened : fixture.prashna.opened_number);
          base.prashna = { ...base.prashna, number: request.number, question: request.question.trim(), focus_house: request.focus_house };
          if (request.client_id === null) base.client = { ...base.client, id: 9, uuid: "00000000-0000-4000-8000-000000000009", name: "Prashna", last_chart_id: base.chart_record.id };
          // İstenen danışan: harita onun altına girer; olmayan danışan Rust'taki gibi reddedilir.
          else if (!opened[request.client_id]) throw { code: "not_found", params: { what: "client", id: String(request.client_id) } };
          else base.client = structuredClone(opened[request.client_id].client);
          base.chart_record = { ...base.chart_record, client_id: base.client.id };
          opened[base.client.id] = base;
          prashnas[base.chart_record.id] = base;
          return base;
        },
        update_prashna: (args) => {
          const target = prashnas[args.chartId as number];
          if (!target) throw { code: "not_found", params: { what: "prashna", id: String(args.chartId) } };
          const edit = args.edit as { question: string; focus_house: number | null };
          target.prashna = { ...target.prashna, question: edit.question.trim(), focus_house: edit.focus_house };
          return target.prashna;
        },
        // Olgular fikstürden: sayı prashnası, odak evi seçilmemiş ve odak evli zaman prashnası.
        // Fikstürde yalnızca 7. evin olguları vardır; başka bir ev aynı olguları o evin
        // numarasıyla döner (arayüz hesap yapmaz, numarayı çizer).
        compute_prashna_facts: (args) => {
          const input = args.input as { lagna_number: number | null };
          const focus = args.focusHouse as number | null;
          if (focus === null) return fixture.prashna.facts_no_focus;
          const facts = structuredClone(input.lagna_number === null ? fixture.prashna.facts : fixture.prashna.facts_number);
          facts.focus.house = focus;
          return facts;
        },
        // Arama (Plan 22): sonuçlar fikstürden. Harita araması kapsamın prashna seçimine göre
        // fikstürün iki sayfasından birini döner (arayüz hesap yapmaz); etiketleme ve kayıtlı
        // aramalar bellek içidir.
        chart_search: (args) => {
          const query = args.query as { scope: { exclude_prashna: boolean } };
          const page = structuredClone(query.scope.exclude_prashna ? fixture.search.page : fixture.search.page_all_charts);
          page.search_id = args.searchId as number;
          return page;
        },
        chart_search_cancel: () => null,
        tag_charts: (args) => {
          const request = args.request as { chart_ids: number[]; tag: string };
          for (const id of request.chart_ids) tags[id] = [...new Set([...(tags[id] ?? []), request.tag.trim()])];
          return request.chart_ids.length;
        },
        list_saved_searches: () => savedSearches,
        save_search: (args) => {
          const request = args.request as { name: string; query: unknown };
          const existing = savedSearches.find((x) => x.name.toLowerCase() === request.name.toLowerCase());
          if (existing) {
            existing.query = request.query;
            return existing;
          }
          const saved = { id: savedSearches.length + 1, name: request.name, query: request.query, updated_at: stamp() };
          savedSearches.push(saved);
          return saved;
        },
        delete_saved_search: (args) => {
          savedSearches = savedSearches.filter((x) => x.id !== args.searchId);
          return null;
        },
        // Tutulma türü seçiliyse İstanbul 2024 fikstüründen yalnızca istenen türler döner.
        event_search: (args) => {
          const { kinds } = args.spec as EventSearchSpec;
          if (!kinds.includes("SolarEclipse") && !kinds.includes("LunarEclipse")) return fixture.search.events;
          const view = fixture.eclipses.year as EventSearchView;
          const events = view.events.filter(({ event }) => kinds.includes(event.kind));
          const eclipses = view.eclipses.filter(({ facts }) => {
            const kind = facts.kind === "Solar" ? "SolarEclipse" : "LunarEclipse";
            return events.some(({ event }) => event.kind === kind && event.jd_ut === facts.max_jd_ut);
          });
          return { ...view, events, eclipses };
        },
        event_search_cancel: () => null,
        mundane_chart: (args) => {
          if (args.event === null) return fixture.mundane.default;
          const event = args.event as { kind: string; jd_ut: number };
          if (event.kind === fixture.mundane.eclipse.event.kind && Math.abs(event.jd_ut - fixture.mundane.eclipse.event.jd_ut) < 1 / 86_400) {
            return { ...fixture.mundane.eclipse, event };
          }
          throw { code: "ipc", params: { detail: "no fixture for this event" } };
        },
        save_mundane_chart: (args) => {
          const request = args.request as { chart_id: number; chart_uuid: string; place: typeof fixture.mundane.place; label: string };
          const source = Object.values(opened).find((entry) => entry.chart_record.id === request.chart_id && entry.chart_record.uuid === request.chart_uuid);
          if (!source) throw { code: "not_found", params: { what: "chart", id: String(request.chart_id) } };
          const chart = {
            ...source.chart_record,
            id: 950 + mundaneCharts.length,
            kind: "Event",
            label: request.label,
            birth: { ...source.chart_record.birth, ...request.place },
          };
          mundaneCharts.unshift(chart);
          return chart;
        },
        print_window: () => null,
        // Güncelleme: sahte yayın; ağ yoktur. Kurulum yalnızca denetimin bildirdiği sürümü kabul eder.
        app_info: () => ({ version: "0.9.0", updaterConfigured: true }),
        check_for_update: () => ({ version: "0.9.1", notes: "- Baskı düzeltmesi", published: "2026-12-01" }),
        install_update: (args) => {
          if (args.version !== "0.9.1") throw { code: "update_changed", params: {} };
          return null;
        },
      };
      Object.assign(window, {
        __TAURI_INTERNALS__: {
          invoke: async (cmd: string, args: Record<string, unknown> = {}) => {
            calls.push({ cmd, args });
            const handler = respond[cmd];
            if (!handler) throw { code: "ipc", params: { detail: `no mock for ${cmd}` } };
            return structuredClone(handler(args));
          },
          transformCallback: () => 0,
          unregisterCallback: () => {},
          metadata: { currentWindow: { label: "main" }, currentWebview: { label: "main", windowLabel: "main" } },
        },
      });
    },
    { fixture: FIXTURE, session, unknownTime, partnerUnknownTime, placidus },
  );
}

export async function ipcCalls(page: Page, cmd: string): Promise<unknown[]> {
  return page.evaluate((c) => (window as unknown as { __ipcCalls: { cmd: string; args: unknown }[] }).__ipcCalls.filter((x) => x.cmd === c).map((x) => x.args), cmd);
}
