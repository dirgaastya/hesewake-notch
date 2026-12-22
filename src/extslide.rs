//! The slide of an extension (docs/extensions.md): draws the page the extension sent, the same way for every extension,
//! and turns clicks into messages back. The extension decides what to show, never how it looks. The hit boxes are
//! noted while drawing (like the Settings window does), so a click always lands on what was drawn.

#![allow(dead_code)] // wired up in the next steps of the extension host

use super::*;
use crate::extproto::{self as proto, Button, DetailMsg, Row, SlideMsg, State, Stepper, Tile, Tone};
use std::cell::RefCell;

const ROW_P: f32 = 26.0;
const ROW_H: f32 = 24.0;
const Y_HEAD: f32 = 10.0;
const HEAD_H: f32 = 22.0;
const Y_TABS: f32 = 38.0;
const TAB_H: f32 = 20.0;
const Y_ROWS: f32 = 38.0;
const Y_ROWS_TABS: f32 = 62.0;
/// Above the navigation dots, which start at 157.
const Y_FOOT: f32 = 143.0;
/// A page with tiles: the column of the tiles, the gap to the rows, and the lower rows beside it.
const TILE_W: f32 = 128.0;
const TILE_GAP: f32 = 8.0;
const TROW_P: f32 = 20.0;
const TROW_H: f32 = 18.0;
const Y_BODY: f32 = 42.0;
const LINE_P: f32 = 15.0;
const Y_BUTTONS: f32 = 118.0;
const BODY_BOTTOM: f32 = 114.0;
/// How long "Copied" stays up.
pub(crate) const COPIED_SECS: f32 = 1.6;

/// Something clickable on the page.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ExtHit {
    Tab(String),
    /// A header action, by position in the message.
    Action(usize),
    Row(String),
    Back,
    Step(i32),
    /// A button of the detail page, by position in the message.
    Button(usize),
    Retry,
    Setup,
}

/// What the notch remembers about the page it shows for one extension.
#[derive(Default)]
pub(crate) struct ExtView {
    /// Where things were drawn the last time (canvas coordinates, no slide offset).
    pub(crate) hits: RefCell<Vec<(f32, f32, f32, f32, ExtHit)>>,
    /// Rows scrolled off the top of the list, and lines scrolled off the top of a detail page.
    pub(crate) scroll: usize,
    pub(crate) dscroll: usize,
    /// The tab the user just clicked, until the extension answers with its own.
    pub(crate) tab_sel: Option<String>,
    pub(crate) copied: Option<Instant>,
    /// Indikator tab yang meluncur: (x, lebar) yang ditampilkan dan (x, lebar) tujuan; dan apakah ada animasi terus-menerus (penanda, skeleton).
    pub(crate) tab_ind: std::cell::Cell<(f32, f32, f32, f32)>,
    pub(crate) live_anim: std::cell::Cell<bool>,
    /// The picture of the page's hero, decoded once: what it was made from (a hash of its bytes) and the square.
    pub(crate) hero_pm: RefCell<Option<(u64, Pixmap)>>,
}

enum Item<'a> {
    Head(&'a str),
    Row(&'a Row),
}

/// Baris bayangan yang berkilau selagi isi dimuat.
fn skeleton(g: &mut Gfx, t: f32, ox: f32, al: f32) {
    for i in 0..3 {
        let y = Y_ROWS + i as f32 * ROW_P;
        g.fill(&rrect(LX + ox, y, CW, ROW_H, 10.0), &paint(255, 255, 255, 0.06 * al));
        let wd = [150.0, 110.0, 190.0][i];
        g.fill(&rrect(LX + 12.0 + ox, y + ROW_H / 2.0 - 4.0, wd, 8.0, 4.0), &paint(255, 255, 255, 0.10 * al));
        let sx = LX + (((t * 0.8 + i as f32 * 0.15) % 1.5) - 0.25) * CW;
        let (l, r) = (sx.max(LX + 4.0), (sx + 90.0).min(LX + CW - 4.0));
        if r > l {
            g.fill(&rrect(l + ox, y + 3.0, r - l, ROW_H - 6.0, 8.0), &paint(255, 255, 255, 0.07 * al));
        }
    }
}

fn items(s: &SlideMsg) -> Vec<Item<'_>> {
    let mut v = Vec::new();
    for sec in &s.sections {
        if !sec.title.is_empty() {
            v.push(Item::Head(&sec.title));
        }
        v.extend(sec.rows.iter().map(Item::Row));
    }
    v
}

/// The rows of a page in the order they are drawn, sections one after the other.
pub(crate) fn rows_of(s: &SlideMsg) -> Vec<&Row> {
    s.sections.iter().flat_map(|sec| sec.rows.iter()).collect()
}

/// How many list items fit under the header (one fewer line of them when there are tabs).
fn visible_items(s: &SlideMsg) -> usize {
    3 + usize::from(s.tabs.is_empty()) + usize::from(!s.tiles.is_empty())
}

fn tone_col(t: Tone) -> Option<[u8; 3]> {
    match t {
        Tone::Good => Some([100, 215, 140]),
        Tone::Warn => Some([255, 195, 80]),
        Tone::Muted => Some(TEXT_FAINT),
        Tone::None => None,
    }
}

fn fit(g: &mut Gfx, s: &str, size: f32, bold: bool, maxw: f32) -> String {
    if g.width_ex(s, size, bold) <= maxw {
        return s.to_string();
    }
    g.text.as_mut().map_or_else(String::new, |t| t.ellipsize(s, size, bold, maxw))
}

/// The column of numbers left of the rows: the first one big, the second one line under it.
fn draw_tiles(g: &mut Gfx, tiles: &[Tile], y0: f32, bottom: f32, ox: f32, al: f32) {
    let (x, w) = (LX + ox, TILE_W - 20.0);
    let small = if tiles.len() > 1 { 22.0 } else { 0.0 };
    if let Some(t) = tiles.first() {
        let h = bottom - y0 - if small > 0.0 { small + 3.0 } else { 0.0 };
        let c = g.acc.deep;
        g.fill(&rrect(x, y0, TILE_W, h, 10.0), &paint(c[0], c[1], c[2], 0.30 * al));
        let top = y0 + (h - 45.0) / 2.0;
        let (label, sub) = (fit(g, &t.label, 10.5, false, w), fit(g, &t.sub, 10.5, false, w));
        g.txt(&label, x + 10.0, top, 10.5, TEXT_DIM, al, w);
        // a long number gets smaller before it is cut
        let size = [20.0, 17.0, 14.0].into_iter().find(|&z| g.width_ex(&t.value, z, true) <= w).unwrap_or(13.0);
        let value = fit(g, &t.value, size, true, w);
        g.txtb(&value, x + 10.0, top + 10.0 + (20.0 - size) / 2.0, size, tone_col(t.tone).unwrap_or([255, 255, 255]), al, w + 2.0);
        g.txt(&sub, x + 10.0, top + 32.0, 10.5, TEXT_DIM, al, w);
    }
    if let Some(t) = tiles.get(1) {
        let y = bottom - small;
        g.fill(&rrect(x, y, TILE_W, small, 8.0), &paint(255, 255, 255, 0.08 * al));
        let value = fit(g, &t.value, 12.0, true, w * 0.6);
        let vw = g.width_ex(&value, 12.0, true);
        let label = fit(g, &t.label, 10.5, false, w - vw - 6.0);
        g.txt(&label, x + 10.0, y + ty(small, 10.5), 10.5, TEXT_DIM, al, w - vw);
        g.txtb(&value, x + TILE_W - 10.0 - vw, y + ty(small, 12.0), 12.0, tone_col(t.tone).unwrap_or([255, 255, 255]), al, vw + 2.0);
    }
}

/// A row beside the tiles: its bar fills it from the left behind the text, like the depth of an order book.
fn tile_row(g: &mut Gfx, r: &Row, rect: (f32, f32, f32, f32), hot: bool, ox: f32, al: f32) {
    let (x, y, w, h) = (rect.0 + ox, rect.1, rect.2, rect.3);
    let c = g.acc.bright;
    g.fill(&rrect(x, y, w, h, 6.0), &paint(255, 255, 255, if hot { 0.14 } else { 0.06 } * al));
    if let Some(b) = r.bar.filter(|b| *b > 0.0) {
        let c = if r.tone == Tone::Warn { [255, 195, 80] } else { c };
        g.fill(&rrect(x, y, (w * b).max(12.0), h, 6.0), &paint(c[0], c[1], c[2], if hot { 0.34 } else { 0.24 } * al));
    }
    let mut tx = x + 9.0;
    if let Some(c) = tone_col(r.tone).or(r.mark.then_some(c)) {
        g.circle(tx + 2.5, y + h / 2.0, 2.5, &paint(c[0], c[1], c[2], al));
        tx += 11.0;
    }
    let sub = fit(g, &r.sub, 11.0, false, w * 0.5);
    let sw = g.width(&sub, 11.0);
    g.txt(&sub, x + w - 9.0 - sw, y + ty(h, 11.0), 11.0, TEXT_DIM, al, sw + 2.0);
    let maxw = x + w - 9.0 - sw - 8.0 - tx;
    let text = fit(g, &r.text, 12.0, true, maxw);
    g.txtb(&text, tx, y + ty(h, 12.0), 12.0, [255, 255, 255], al, maxw + 2.0);
}

fn scrollbar(g: &mut Gfx, ox: f32, y0: f32, pitch: f32, shown: usize, total: usize, first: usize, al: f32) {
    if total <= shown {
        return;
    }
    let th = shown as f32 * pitch - 2.0;
    let thumb = (th * shown as f32 / total as f32).max(14.0);
    let ty0 = y0 + (th - thumb) * first as f32 / (total - shown) as f32;
    g.fill(&rrect(RX - 4.0 + ox, y0, 3.0, th, 1.5), &paint(255, 255, 255, 0.10 * al));
    g.fill(&rrect(RX - 4.0 + ox, ty0, 3.0, thumb, 1.5), &paint(255, 255, 255, 0.55 * al));
}

/// Where the page puts a hit box, if it is being drawn at rest (not while sliding in or out).
struct Hits<'a> {
    list: &'a RefCell<Vec<(f32, f32, f32, f32, ExtHit)>>,
    record: bool,
}

impl Hits<'_> {
    fn add(&self, r: (f32, f32, f32, f32), h: ExtHit) {
        if self.record {
            self.list.borrow_mut().push((r.0, r.1, r.2, r.3, h));
        }
    }
}

fn over(cur: Option<(f32, f32)>, r: (f32, f32, f32, f32)) -> bool {
    cur.is_some_and(|(cx, cy)| in_rect(cx, cy, r.0, r.1, r.2, r.3))
}

/// A small button: a pill with a centered label.
fn button(g: &mut Gfx, hits: &Hits, cur: Option<(f32, f32)>, r: (f32, f32, f32, f32), label: &str, hit: Option<ExtHit>, ox: f32, al: f32, strong: bool) {
    let hot = hit.is_some() && over(cur, (r.0, r.1, r.2, r.3));
    let a = if hit.is_none() { 0.05 } else if hot { 0.22 } else { 0.12 };
    if strong && hit.is_some() {
        let c = g.acc.deep;
        g.pill(r.0 + ox, r.1, r.2, r.3, c, if hot { 1.0 } else { 0.85 } * al, 1.0);
    } else {
        g.pill(r.0 + ox, r.1, r.2, r.3, [255, 255, 255], a * al, 1.0);
    }
    let col = if hit.is_some() { [255, 255, 255] } else { TEXT_FAINT };
    g.txt_c(label, r.0 + ox + r.2 / 2.0, r.1 + ty(r.3, 12.0), 12.0, col, al, r.2 - 4.0, true);
    if let Some(h) = hit {
        hits.add(r, h);
    }
}

/// The header: Back, the title (two colours at a `|`), the stepper and the actions. Returns nothing; the page below
/// starts at a fixed height.
fn header(g: &mut Gfx, hits: &Hits, cur: Option<(f32, f32)>, title: &str, back: bool, stepper: Option<&Stepper>, actions: &[Button], ox: f32, al: f32) {
    let x = LX;
    let mut lx = x;
    if back {
        button(g, hits, cur, (lx, Y_HEAD, 58.0, HEAD_H), tr("Back"), Some(ExtHit::Back), ox, al, false);
        lx += 66.0;
    }
    let mut rx = RX;
    for (i, a) in actions.iter().enumerate().rev() {
        let w = (g.width_ex(&a.label, 12.0, true) + 22.0).max(46.0);
        button(g, hits, cur, (rx - w, Y_HEAD, w, HEAD_H), &a.label, Some(ExtHit::Action(i)), ox, al, false);
        rx -= w + 6.0;
    }
    if let Some(st) = stepper {
        let lw = g.width_ex(&st.label, 12.0, true);
        let (next, prev) = ((rx - 24.0, Y_HEAD, 24.0, HEAD_H), (rx - 24.0 - lw - 18.0, Y_HEAD, 24.0, HEAD_H));
        button(g, hits, cur, next, "\u{203a}", st.next.then_some(ExtHit::Step(1)), ox, al, false);
        g.txt_c(&st.label, rx - 24.0 - 9.0 - lw / 2.0 + ox, Y_HEAD + ty(HEAD_H, 12.0), 12.0, [235, 235, 235], al, lw + 4.0, true);
        button(g, hits, cur, prev, "\u{2039}", st.prev.then_some(ExtHit::Step(-1)), ox, al, false);
        rx = prev.0 - 8.0;
    }
    let maxw = (rx - lx - 8.0).max(40.0);
    let (t1, t2) = title.split_once('|').unwrap_or((title, ""));
    let y = 12.0;
    let t1 = if g.width_ex(t1, 15.0, true) > maxw { ellipsize(g, t1, 15.0, maxw) } else { t1.to_string() };
    g.txtb(&t1, lx + ox, y, 15.0, [255, 255, 255], al, maxw);
    if !t2.is_empty() {
        let w1 = g.width_ex(&t1, 15.0, true);
        if w1 < maxw {
            let bright = g.acc.bright;
            g.txtb(t2, lx + w1 + ox, y, 15.0, bright, al, maxw - w1);
        }
    }
}

/// A message in the middle of the page, and an optional button under it.
fn centered(g: &mut Gfx, hits: &Hits, cur: Option<(f32, f32)>, line: &str, sub: &str, btn: Option<(&str, ExtHit)>, ox: f32, al: f32) {
    let cx = LX + CW / 2.0 + ox;
    let shown = if g.width(line, 13.0) > CW { ellipsize(g, line, 13.0, CW) } else { line.to_string() };
    g.txt_c(&shown, cx, 66.0, 13.0, TEXT_DIM, al, CW, false);
    if !sub.is_empty() {
        let sub = if g.width(sub, 11.0) > CW { ellipsize(g, sub, 11.0, CW) } else { sub.to_string() };
        g.txt_c(&sub, cx, 86.0, 11.0, TEXT_FAINT, al, CW, false);
    }
    if let Some((label, hit)) = btn {
        let w = (g.width_ex(label, 12.0, true) + 28.0).max(80.0);
        button(g, hits, cur, (LX + (CW - w) / 2.0, 106.0, w, 24.0), label, Some(hit), ox, al, true);
    }
}

/// The lines of a detail page, in order, with their look.
struct Ln {
    text: String,
    size: f32,
    col: [u8; 3],
    bold: bool,
    /// Space left before this line.
    gap: f32,
}

fn detail_lines(g: &mut Gfx, d: &DetailMsg) -> Vec<Ln> {
    let w = CW - 14.0;
    let mut v = Vec::new();
    // the meta pairs run on as one line (or two), not one line each: the room is for the description
    if !d.meta.is_empty() {
        let joined = d.meta.iter().map(|(k, val)| format!("{k}: {val}")).collect::<Vec<_>>().join("  \u{b7}  ");
        v.extend(wrap_lines(g, &joined, 12.0, w).into_iter().map(|l| Ln { text: l, size: 12.0, col: TEXT_DIM, bold: false, gap: 0.0 }));
    }
    for (i, l) in wrap_lines(g, &d.body, 12.0, w).into_iter().enumerate() {
        v.push(Ln { text: l, size: 12.0, col: [242, 242, 242], bold: false, gap: if i == 0 && !d.meta.is_empty() { 4.0 } else { 0.0 } });
    }
    for n in &d.notes {
        let head = if n.when.is_empty() { n.who.clone() } else { format!("{} \u{b7} {}", n.who, n.when) };
        v.push(Ln { text: head, size: 11.0, col: TEXT_FAINT, bold: false, gap: 6.0 });
        v.extend(wrap_lines(g, &n.text, 12.0, w).into_iter().map(|l| Ln { text: l, size: 12.0, col: [220, 220, 226], bold: false, gap: 0.0 }));
    }
    v
}

fn detail_room(buttons: bool) -> usize {
    (((if buttons { BODY_BOTTOM } else { Y_FOOT - 8.0 }) - Y_BODY) / LINE_P) as usize
}

impl App {
    /// The extension of the slide being shown, if it is one.
    pub(crate) fn cur_ext(&self) -> Option<usize> {
        match self.cur_id() {
            SlideId::Ext(i) => Some(i as usize),
            _ => None,
        }
    }

    /// Tombol dan baris extension yang bisa diklik (kursor tangan), dari daftar area yang dicatat saat menggambar.
    pub(crate) fn ext_hand(&self, i: usize, x: f32, y: f32) -> bool {
        self.ext.list.get(i).is_some_and(|e| e.view.hits.borrow().iter().any(|h| in_rect(x, y, h.0, h.1, h.2, h.3)))
    }

    pub(crate) fn ext_page_animating(&self) -> bool {
        self.expanded()
            && self.ext.list.iter().any(|e| {
                let (x, w, tx, tw) = e.view.tab_ind.get();
                e.page_t.is_some_and(|t| t.elapsed().as_secs_f32() < 0.3) || (x - tx).abs() > 0.3 || (w - tw).abs() > 0.3 || e.view.live_anim.get()
            })
    }

    pub(crate) fn slide_ext(&self, g: &mut Gfx, i: usize, ox: f32, al: f32) {
        let Some(e) = self.ext.list.get(i) else { return };
        let hits = Hits { list: &e.view.hits, record: ox.abs() < 0.5 };
        if hits.record {
            e.view.hits.borrow_mut().clear();
        }
        let cur = self.cursor_canvas();
        // Revamp: halaman daftar <-> detail bergeser 18 px sambil memudar (0,25 dtk).
        let (ox, al) = match e.page_t {
            Some(t) => {
                let k = (t.elapsed().as_secs_f32() / 0.25).clamp(0.0, 1.0);
                let k = k * k * (3.0 - 2.0 * k);
                (ox + (1.0 - k) * e.page_dir * 18.0, al * (0.35 + 0.65 * k))
            }
            None => (ox, al),
        };
        let name = e.manifest.as_ref().map_or("", |m| m.name.as_str());
        let sacc = Some(i);
        let _ = sacc;
        // not there yet: the notch speaks for the extension
        if !e.connected {
            header(g, &hits, cur, name, false, None, &[], ox, al);
            let (line, sub) = match (&e.problem, e.child_running()) {
                (Some(p), _) => (tr("Not running").to_string(), p.clone()),
                (None, true) => (tr("Starting\u{2026}").to_string(), String::new()),
                (None, false) => (tr("Not connected").to_string(), String::new()),
            };
            centered(g, &hits, cur, &line, &sub, None, ox, al);
            return;
        }
        if let Some(d) = &e.detail {
            self.draw_detail(g, e, d, &hits, cur, ox, al);
            return;
        }
        e.view.live_anim.set(false);
        let Some(s) = &e.slide else {
            header(g, &hits, cur, name, false, None, &[], ox, al);
            e.view.live_anim.set(true);
            skeleton(g, self.t, ox, al);
            return;
        };
        let title = if s.title.is_empty() { name } else { s.title.as_str() };
        header(g, &hits, cur, title, s.back, s.stepper.as_ref(), &s.actions, ox, al);
        match s.state {
            State::Loading => {
                e.view.live_anim.set(true);
                return skeleton(g, self.t, ox, al);
            }
            State::Empty if s.tiles.is_empty() => return centered(g, &hits, cur, if s.message.is_empty() { tr("Nothing here") } else { &s.message }, "", None, ox, al),
            State::Error => return centered(g, &hits, cur, &s.message, "", Some((tr("Retry"), ExtHit::Retry)), ox, al),
            State::Setup => {
                let label = if s.setup_label.is_empty() { tr("Open settings") } else { &s.setup_label };
                return centered(g, &hits, cur, &s.message, "", Some((label, ExtHit::Setup)), ox, al);
            }
            State::Ready | State::Empty => {}
        }
        let tabs = !s.tabs.is_empty();
        if tabs {
            let sel = e.view.tab_sel.as_deref().unwrap_or(&s.tab);
            let mut x = LX;
            let mut cells = Vec::new();
            for t in &s.tabs {
                let label = match t.count {
                    Some(n) => format!("{} {}", t.label, n),
                    None => t.label.clone(),
                };
                let w = g.width_ex(&label, 11.0, true) + 18.0;
                if x + w > RX {
                    break;
                }
                cells.push(((x, Y_TABS, w, TAB_H), label, t.id == sel, t.id.clone()));
                x += w + 6.0;
            }
            // indikator terpilih meluncur ke tab baru
            if let Some(c) = cells.iter().find(|c| c.2) {
                let (mut ix, mut iw, _, _) = e.view.tab_ind.get();
                if iw == 0.0 {
                    (ix, iw) = (c.0 .0, c.0 .2);
                } else {
                    ix += (c.0 .0 - ix) * 0.28;
                    iw += (c.0 .2 - iw) * 0.28;
                }
                e.view.tab_ind.set((ix, iw, c.0 .0, c.0 .2));
            }
            for c in cells.iter().filter(|c| !c.2) {
                let hot = over(cur, c.0);
                g.pill(c.0 .0 + ox, c.0 .1, c.0 .2, c.0 .3, [255, 255, 255], if hot { 0.2 } else { 0.1 } * al, 1.0);
            }
            let (ix, iw, _, _) = e.view.tab_ind.get();
            if iw > 0.0 {
                g.pill(ix + ox, Y_TABS, iw, TAB_H, g.acc.deep, 0.9 * al, 1.0);
            }
            for c in &cells {
                let r = c.0;
                g.txt_c(&c.1, r.0 + ox + r.2 / 2.0, r.1 + ty(TAB_H, 11.0), 11.0, if c.2 { [255, 255, 255] } else { [215, 215, 222] }, al, r.2, true);
                hits.add(r, ExtHit::Tab(c.3.clone()));
            }
        }
        let list = items(s);
        let (n, y0) = (visible_items(s), if tabs { Y_ROWS_TABS } else { Y_ROWS });
        let first = e.view.scroll.min(list.len().saturating_sub(n));
        let w = CW - if list.len() > n { 8.0 } else { 0.0 };
        if !s.tiles.is_empty() {
            draw_tiles(g, &s.tiles, y0, y0 + n as f32 * TROW_P - 2.0, ox, al);
            let left = TILE_W + TILE_GAP;
            let (x, w) = (LX + left, w - left);
            if list.is_empty() || s.state == State::Empty {
                let line = if s.message.is_empty() { tr("Nothing here") } else { &s.message };
                let lines = wrap_lines(g, line, 12.0, w - 24.0);
                let k = lines.len().min(4);
                let top = y0 + (n as f32 * TROW_P - k as f32 * LINE_P) / 2.0;
                for (i, l) in lines.iter().take(k).enumerate() {
                    g.txt_c(l, x + w / 2.0 + ox, top + i as f32 * LINE_P, 12.0, TEXT_DIM, al, w, false);
                }
                return self.draw_foot(g, e, &s.foot, ox, al);
            }
            for (vi, it) in list.iter().skip(first).take(n).enumerate() {
                let rect = (x, y0 + vi as f32 * TROW_P, w, TROW_H);
                match it {
                    Item::Head(t) => g.txtb(t, x + 2.0 + ox, rect.1 + ty(TROW_H, 10.5), 10.5, TEXT_FAINT, al, w),
                    Item::Row(r) => {
                        tile_row(g, r, rect, over(cur, rect), ox, al);
                        hits.add(rect, ExtHit::Row(r.id.clone()));
                    }
                }
            }
            scrollbar(g, ox, y0, TROW_P, n, list.len(), first, al);
            return self.draw_foot(g, e, &s.foot, ox, al);
        }
        for (vi, it) in list.iter().skip(first).take(n).enumerate() {
            let y = y0 + vi as f32 * ROW_P;
            match it {
                Item::Head(t) => g.txtb(&t.to_uppercase(), LX + 4.0 + ox, y + ty(ROW_H, 10.5), 10.5, TEXT_FAINT, al, w),
                Item::Row(r) => {
                    let rect = (LX, y, w, ROW_H);
                    let hot = over(cur, rect);
                    g.fill(&rrect(rect.0 + ox, y, w, ROW_H, 10.0), &paint(255, 255, 255, if hot { 0.14 } else { 0.08 } * al));
                    if hot {
                        let c = g.acc.bright;
                        g.fill(&rrect(rect.0 + ox, y + 5.0, 3.0, ROW_H - 10.0, 1.5), &paint(c[0], c[1], c[2], al));
                    }
                    let mut tx = LX + 12.0;
                    if r.mark {
                        let c = g.acc.bright;
                        e.view.live_anim.set(true);
                        let pu = 0.5 + 0.5 * (self.t * 4.0).sin();
                        g.circle(tx + 3.0 + ox, y + ROW_H / 2.0, 3.0 + 2.5 * pu, &paint(c[0], c[1], c[2], 0.18 * (1.0 - pu) * al));
                        g.circle(tx + 3.0 + ox, y + ROW_H / 2.0, 3.0, &paint(c[0], c[1], c[2], al));
                        tx += 12.0;
                    }
                    let sub_w = if r.sub.is_empty() { 0.0 } else { g.width(&r.sub, 11.0) + 10.0 };
                    if sub_w > 0.0 {
                        g.txt(&r.sub, LX + w - 12.0 - sub_w + 10.0 + ox, y + ty(ROW_H, 11.0), 11.0, TEXT_FAINT, al, sub_w);
                    }
                    let maxw = w - (tx - LX) - 12.0 - sub_w;
                    let text = if g.width(&r.text, 13.0) > maxw { ellipsize(g, &r.text, 13.0, maxw) } else { r.text.clone() };
                    g.txt(&text, tx + ox, y + ty(ROW_H, 13.0), 13.0, [242, 242, 242], al, maxw + 2.0);
                    hits.add(rect, ExtHit::Row(r.id.clone()));
                }
            }
        }
        scrollbar(g, ox, y0, ROW_P, n, list.len(), first, al);
        self.draw_foot(g, e, &s.foot, ox, al);
    }

    fn draw_foot(&self, g: &mut Gfx, e: &crate::extapp::Ext, foot: &str, ox: f32, al: f32) {
        if !foot.is_empty() {
            g.txt(foot, LX + 4.0 + ox, Y_FOOT, 11.0, TEXT_FAINT, al, CW - 90.0);
        }
        if e.view.copied.is_some_and(|t| t.elapsed().as_secs_f32() < COPIED_SECS) {
            let c = g.acc.bright;
            g.txt_c(tr("Copied"), RX - 36.0 + ox, Y_FOOT, 11.0, c, al, 70.0, true);
        }
    }

    fn draw_detail(&self, g: &mut Gfx, e: &crate::extapp::Ext, d: &DetailMsg, hits: &Hits, cur: Option<(f32, f32)>, ox: f32, al: f32) {
        let title = if d.title.is_empty() { e.manifest.as_ref().map_or("", |m| m.name.as_str()) } else { d.title.as_str() };
        header(g, hits, cur, title, true, None, &[], ox, al);
        match d.state {
            State::Loading => return centered(g, hits, cur, tr("Loading\u{2026}"), "", None, ox, al),
            State::Empty | State::Error | State::Setup => {
                let btn = (d.state == State::Error).then_some((tr("Retry"), ExtHit::Retry));
                return centered(g, hits, cur, &d.message, "", btn, ox, al);
            }
            State::Ready => {}
        }
        let lines = detail_lines(g, d);
        let room = detail_room(!d.buttons.is_empty());
        let first = e.view.dscroll.min(lines.len().saturating_sub(room));
        let mut y = Y_BODY;
        let mut shown = 0;
        for l in lines.iter().skip(first) {
            if shown >= room {
                break;
            }
            y += if shown == 0 { 0.0 } else { l.gap };
            if l.bold {
                g.txtb(&l.text, LX + 4.0 + ox, y, l.size, l.col, al, CW - 14.0);
            } else {
                g.txt(&l.text, LX + 4.0 + ox, y, l.size, l.col, al, CW - 14.0);
            }
            y += LINE_P;
            shown += 1;
        }
        if lines.len() > room {
            let th = room as f32 * LINE_P;
            let thumb = (th * room as f32 / lines.len() as f32).max(14.0);
            let ty0 = Y_BODY + (th - thumb) * first as f32 / (lines.len() - room) as f32;
            g.fill(&rrect(RX - 4.0 + ox, Y_BODY, 3.0, th, 1.5), &paint(255, 255, 255, 0.10 * al));
            g.fill(&rrect(RX - 4.0 + ox, ty0, 3.0, thumb, 1.5), &paint(255, 255, 255, 0.55 * al));
        }
        let mut rx = RX;
        for (i, b) in d.buttons.iter().enumerate().rev() {
            let w = (g.width_ex(&b.label, 12.0, true) + 24.0).max(56.0);
            button(g, hits, cur, (rx - w, Y_BUTTONS, w, 24.0), &b.label, Some(ExtHit::Button(i)), ox, al, i == 0);
            rx -= w + 6.0;
        }
        self.draw_foot(g, e, &d.foot, ox, al);
    }

    /// Send a message to the extension of slide `i`.
    fn ext_send(&mut self, i: usize, frame: Vec<u8>) {
        let Some(id) = self.ext.list.get(i).map(|e| e.id().to_string()) else { return };
        self.ext_send_to(&id, frame);
    }

    /// A click on the extension slide. True if it was used.
    pub(crate) fn ext_click(&mut self, x: f32, y: f32) -> bool {
        let Some(i) = self.cur_ext() else { return false };
        let Some(e) = self.ext.list.get(i) else { return false };
        let hit = e.view.hits.borrow().iter().rev().find(|h| in_rect(x, y, h.0, h.1, h.2, h.3)).map(|h| h.4.clone());
        let Some(hit) = hit else { return false };
        match hit {
            ExtHit::Tab(id) => {
                self.ext.list[i].view.tab_sel = Some(id.clone());
                self.ext.list[i].view.scroll = 0;
                self.ext_send(i, proto::tab(&id));
            }
            ExtHit::Row(id) => self.ext_send(i, proto::row(&id)),
            ExtHit::Back => {
                // leave a detail page on the spot; the extension is told either way
                self.ext.list[i].detail = None;
                self.ext.list[i].view.dscroll = 0;
                self.ext_send(i, proto::back());
            }
            ExtHit::Step(d) => self.ext_send(i, proto::step(d)),
            ExtHit::Retry => self.ext_send(i, proto::action("retry")),
            ExtHit::Setup => self.ext_send(i, proto::action("setup")),
            ExtHit::Action(n) => {
                let b = self.ext.list[i].slide.as_ref().and_then(|s| s.actions.get(n)).cloned();
                if let Some(b) = b {
                    self.ext_press(i, &b);
                }
            }
            ExtHit::Button(n) => {
                let b = self.ext.list[i].detail.as_ref().and_then(|d| d.buttons.get(n)).cloned();
                if let Some(b) = b {
                    self.ext_press(i, &b);
                }
            }
        }
        true
    }

    #[cfg(not(test))]
    fn ext_clip(&mut self, text: &str) {
        unsafe { note::clip_set(HWND(self.hwnd as *mut c_void), text) };
    }

    /// Tests do not touch the real clipboard.
    #[cfg(test)]
    fn ext_clip(&mut self, text: &str) {
        self.ext.copied_text = Some(text.to_string());
    }

    /// A button was pressed: open its link, copy its text, or tell the extension. Only ever as the result of this click.
    pub(crate) fn ext_press(&mut self, i: usize, b: &Button) {
        if let Some(url) = b.link.as_deref().and_then(proto::safe_link) {
            sys::open_url(&url);
        } else if let Some(text) = &b.copy {
            self.ext_clip(text);
            self.ext.list[i].view.copied = Some(Instant::now());
        } else {
            self.ext_send(i, proto::action(&b.id));
        }
    }

    /// The page has more than fits, so the wheel scrolls it instead of changing slide.
    pub(crate) fn ext_scrollable(&mut self) -> bool {
        self.ext_scroll_room().is_some_and(|(total, room)| total > room)
    }

    /// (items or lines in all, how many show) of the page on the extension slide.
    fn ext_scroll_room(&mut self) -> Option<(usize, usize)> {
        let i = self.cur_ext()?;
        let e = self.ext.list.get(i)?;
        if let Some(d) = &e.detail {
            let g = self.gfx.as_mut()?;
            Some((detail_lines(g, d).len(), detail_room(!d.buttons.is_empty())))
        } else {
            let s = e.slide.as_ref().filter(|s| s.state == State::Ready)?;
            Some((items(s).len(), visible_items(s)))
        }
    }

    /// The wheel over the extension slide. True if it scrolled (the slide does not change).
    pub(crate) fn ext_wheel(&mut self, down: bool) -> bool {
        let Some((total, room)) = self.ext_scroll_room() else { return false };
        let Some(i) = self.cur_ext() else { return false };
        let Some(e) = self.ext.list.get_mut(i) else { return false };
        let scroll = if e.detail.is_some() { &mut e.view.dscroll } else { &mut e.view.scroll };
        let max = total.saturating_sub(room);
        let old = *scroll;
        *scroll = if down { (old + 1).min(max) } else { old.saturating_sub(1) };
        *scroll != old
    }
}
