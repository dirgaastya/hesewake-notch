//! UI snapshots for visual review without running the exe. Each test builds one `App` state (no window),
//! draws it with `render::draw` into an in-memory canvas, and checks that the notch was actually drawn.
//! When the `SNAPSHOT_DIR` env var is set (CI does this), the result is saved as a PNG over a grey background
//! so the black notch edges stay visible; CI uploads them as the `ui-snapshots` artifact.
//!
//! Add a new state with one `#[test]` function that calls `shot`.

use super::*;
use tiny_skia::PixmapPaint;

/// An App with no window, user data or background threads: every slide enabled, splash already over.
/// Weather never shows (tests have no weather data), so the idle notch is always in its "no weather" state.
fn test_app(s: f32) -> App {
    let (tx, _rx) = channel();
    let mut cfg = Settings::default();
    for (_, on) in cfg.slides.iter_mut() {
        *on = true;
    }
    let past = Instant::now() - Duration::from_secs(10);
    App {
        hwnd: 0,
        wx: 0,
        wy: 0,
        mon: RECT::default(),
        mem_dc: 0,
        bmp: 0,
        bits: 0,
        scale: s,
        scale_forced: Some(s),
        gfx: Some(scale::new_gfx(s)),
        w: IDLE.0,
        h: IDLE.1,
        vw: 0.0,
        vh: 0.0,
        slide: 0,
        sp: 0.0,
        sv: 0.0,
        drag: None,
        drag_dx: 0.0,
        shelf_drag: None,
        last_wheel: past,
        t: 0.0,
        last: Instant::now(),
        interval: 0,
        tick_n: 0,
        last_sec: 0,
        last_min: 0,
        hover: false,
        busy: false,
        launcher: None,
        launcher_freq: launcher::Frecency::default(),
        launcher_icons: HashMap::new(),
        game_fs: false,
        minimal: false,
        toast: None,
        bt_shared: Arc::new(Mutex::new(Vec::new())),
        notifs: Vec::new(),
        notif_access: notif::Access::Unknown,
        notif_slot: Arc::new(Mutex::new(Vec::new())),
        notif_on: false,
        notif_started: false,
        notif_scroll: 0,
        nui: notifview::NotifUi::new(),
        bell_t: past,
        toast_q: Vec::new(),
        toast_end: past,
        ac_prev: None,
        low_armed: true,
        demo_toast: None,
        demo_slide: None,
        display_off: false,
        menu_open: false,
        peek_until: None,
        reminding: false,
        prayer: None,
        prayer_fired: None,
        prayer_sun: 0,
        adhan_until: None,
        wibu: wibu::Wibu::default(),
        ext: extapp::ExtState::default(),
        splash: None,
        // the idle clock has finished fading in (clock phase, see `idle_phase`)
        idle_base: 5.0,
        idle_mark: None,
        was_idle: false,
        eye: EyeAnim::new(),
        eye_paths: build_eye_paths(),
        cur_phase: IdlePhase::Clock,
        shared: Arc::new(Mutex::new(Media::default())),
        art_shared: Arc::new(Mutex::new(None)),
        lyr_shared: Arc::new(Mutex::new(None)),
        lyrics: lyrics::Lyrics::None,
        lyric_idx: None,
        lyric_w: 0.0,
        lyric_mode: false,
        fg: 0,
        dodging: false,
        dodge_zone: (0.0, 0.0),
        pinned: false,
        lyric_mode_t0: past,
        lyric_scroll: 0.0,
        lyric_sv: 0.0,
        lyric_t: Instant::now(),
        pos_at: Instant::now(),
        media: Media::default(),
        art: None,
        prev_art: None,
        art_t0: past,
        tint: music::Tint::default(),
        icon: None,
        art_key: String::new(),
        title_t0: 0.0,
        todos: vec![Todo::new(true, "Display DPI scaling"), Todo::new(false, "Pomodoro mode"), Todo::new(false, "Clipboard history")],
        todo_fired: Vec::new(),
        todo_scroll: 0,
        edit_mode: false,
        editing: false,
        edit_idx: None,
        input: String::new(),
        caret_on: true,
        edit_start: Instant::now(),
        caret_t: Instant::now(),
        prev_fg: 0,
        shelf: Vec::new(),
        shelf_flash: None,
        todo_pop: None,
        todo_all: None,
        water_goal_t: None,
        tm_done: std::cell::Cell::new(None),
        todo_ring: std::cell::Cell::new(-1.0),
        todo_cnt: std::cell::Cell::new((usize::MAX, 0, None)),
        clip_clear_t: None,
        art_k: std::cell::Cell::new(1.0),
        pr_hl: std::cell::Cell::new((0.0, 0.0, 0.0)),
        pr_past: std::cell::Cell::new([0.0; 8]),
        nt_cnt: std::cell::Cell::new((0, None)),
        ripple: None,
        mag: 0.0,
        todo_edit_end: None,
        lt_ver: 0,
        title_seen: String::new(),
        title_t: Instant::now() - Duration::from_secs(10),
        tm_ind: 0.0,
        tm_iv: 0.0,
        clips: clipboard::History::default(),
        clip_scroll: 0,
        clip_flash: None,
        clip_gone: Vec::new(),
        cal_link: None,
        cal_status: calendar::CalStatus::Off,
        cal: Vec::new(),
        cal_fired: Vec::new(),
        cal_paste_err: None,
        cal_confirm: None,
        agenda_scroll: 0,
        update: None,
        update_last: None,
        update_busy: false,
        drop_pulse: None,
        note: String::new(),
        note_mode: false,
        nv: NoteView::default(),
        water: Water::parse("", &clock::today()),
        wui: WaterUi::new(),
        tm: timer::TimerState::new(timer::TMode::Countdown, 300),
        tx,
        priv_mic: Vec::new(),
        priv_cam: Vec::new(),
        priv_t: past,
        mic_muted: Some(false),
        dls: Vec::new(),
        dl_seen: false,
        vol_t: past,
        bright_seen: false,
        vol_state: (0, false),
        btn_press: None,
        outs: output::Outputs::default(),
        out_open: false,
        out_scroll: 0,
        out_t: past,
        out_acc: 0,
        order: slides::visible_order(&slides::effective(&cfg.slides, cfg.prayer_on)),
        sw: settingswin::Win::new(),
        sys_ui: sysview::SysUi::new(),
        weather_idx: 0,
        cfg,
    }
}

/// Open slide `id` in the expanded notch.
fn open_slide(a: &mut App, id: SlideId) {
    a.hover = true;
    a.slide = a.order.iter().position(|&s| s == id).expect("slide is enabled") as i32;
}

/// A toast whose pop-in animation has finished.
fn show_toast(a: &mut App, kind: ToastKind) {
    a.toast = Some(Toast { kind, t0: Instant::now() - Duration::from_millis(1500), dur: 60.0 });
}

/// Draw one state at scale `s`, check it has content, and save it as `<name>@<percent>.png` when asked.
fn shot(name: &str, s: f32, setup: impl FnOnce(&mut App)) {
    let mut a = test_app(s);
    setup(&mut a);
    let (w, h) = anim::target(&a);
    (a.w, a.h) = (w, h);
    a.sp = a.slide as f32;
    render::draw(&mut a);
    let g = a.gfx.as_ref().expect("gfx");
    let opaque = g.pm.data().chunks_exact(4).filter(|p| p[3] == 255).count();
    assert!(opaque > (w * h * s * s) as usize / 2, "{name}: notch is almost empty ({opaque} pixels)");

    let Some(dir) = std::env::var_os("SNAPSHOT_DIR") else { return };
    let mut out = Pixmap::new(g.pm.width(), g.pm.height()).expect("canvas size");
    // SNAPSHOT_TRANSPARENT keeps the notch on a transparent background (for the project site's pictures)
    if std::env::var_os("SNAPSHOT_TRANSPARENT").is_none() {
        out.fill(Color::from_rgba8(118, 124, 134, 255));
    }
    out.draw_pixmap(0, 0, g.pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    std::fs::create_dir_all(&dir).expect("create snapshot folder");
    let file =std::path::Path::new(&dir).join(format!("{name}@{}.png", (s * 100.0).round() as u32));
    out.save_png(&file).expect("save png");
}

const SCALES: [f32; 2] = [1.0, 1.5];

#[test]
fn a_slide_that_left_is_gone_before_the_spring_stops() {
    let n = 12;
    // at rest: only the slide shown, fully
    assert_eq!(visible_slides(3.0, n, Some(3)), vec![(3, 0.0, 1.0)]);
    // early in a move from 2 to 3: both, the one leaving still the stronger
    let early = visible_slides(2.3, n, Some(3));
    assert_eq!(early.iter().map(|v| v.0).collect::<Vec<_>>(), [2, 3], "{early:?}");
    assert!(early[0].2 > early[1].2, "{early:?}");
    // halfway: the slide that left is gone, the one arriving is fading in on its side
    let half = visible_slides(2.5, n, Some(3));
    assert_eq!(half.len(), 1, "{half:?}");
    assert_eq!((half[0].0, half[0].1), (3, 24.0));
    assert!(half[0].2 > 0.3 && half[0].2 < 0.6, "{half:?}");
    // 30% from the end, around the wrap (Music -> the last slide): only the arriving slide
    let late = visible_slides(-0.7, n, Some(n - 1));
    assert_eq!(late.iter().map(|v| v.0).collect::<Vec<_>>(), [n - 1], "{late:?}");
    // while dragging (no target) both sides fade alike, so the next slide shows as the finger moves
    let drag = visible_slides(2.5, n, None);
    assert_eq!(drag.len(), 2);
    assert!(drag.iter().all(|&(_, ox, al)| ox.abs() == 24.0 && al > 0.3 && al < 0.6), "{drag:?}");
    // a single slide is always drawn
    assert_eq!(visible_slides(0.0, 1, Some(0)), vec![(0, 0.0, 1.0)]);
    assert_eq!(visible_slides(0.0, 1, None), vec![(0, 0.0, 1.0)]);
}

/// The end of a slide change: from Music (a bright cover) one step left, around to the last slide, with the carousel's
/// spring 30% and 6% from where it stops. The slide that left must be gone by then, not a faint cover over the new slide.
#[test]
fn snap_slide_change_end() {
    for (s, left, name) in SCALES.iter().flat_map(|&s| [(s, 0.3, "slide-change-late"), (s, 0.06, "slide-change-end")]) {
        let mut a = test_app(s);
        let mut art = Pixmap::new(88, 88).expect("cover");
        art.fill(Color::from_rgba8(235, 225, 210, 255));
        a.art = Some(art);
        a.media.title = "Song".into();
        let last = a.order[a.order.len() - 1];
        open_slide(&mut a, last);
        let (w, h) = anim::target(&a);
        (a.w, a.h) = (w, h);
        a.sp = a.slide as f32 + left;
        render::draw(&mut a);
        let Some(dir) = std::env::var_os("SNAPSHOT_DIR") else { continue };
        let g = a.gfx.as_ref().expect("gfx");
        let mut out = Pixmap::new(g.pm.width(), g.pm.height()).expect("canvas size");
        out.fill(Color::from_rgba8(118, 124, 134, 255));
        out.draw_pixmap(0, 0, g.pm.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        std::fs::create_dir_all(&dir).expect("create snapshot folder");
        out.save_png(std::path::Path::new(&dir).join(format!("{name}@{}.png", (s * 100.0).round() as u32))).expect("save png");
    }
}

#[test]
fn snap_idle_clock() {
    for s in SCALES {
        shot("idle-clock", s, |_| {});
    }
}

#[test]
fn snap_idle_eye() {
    shot("idle-eye", 1.0, |a| {
        a.cfg.idle_display = 2;
        // run 3 seconds of animation: the eyes have appeared and are open
        for _ in 0..180 {
            a.eye.update(1.0 / 60.0);
        }
        a.t = 3.0;
    });
}

#[test]
fn snap_idle_eye_moods() {
    use eye::EyeMood;
    for (name, mood) in [("normal", EyeMood::Normal), ("sleepy", EyeMood::Sleepy), ("happy", EyeMood::Happy), ("focus", EyeMood::Focus), ("surprised", EyeMood::Surprised)] {
        for s in [1.0, 2.0] {
            shot(&format!("idle-eye-{name}"), s, |a| {
                a.cfg.idle_display = 2;
                a.eye.mood = mood;
                for _ in 0..240 {
                    a.eye.update(1.0 / 60.0);
                }
                // the mood has settled; wait out a blink that happens to be running so the picture is the open eye
                for _ in 0..90 {
                    if !a.eye.blinking {
                        break;
                    }
                    a.eye.update(1.0 / 60.0);
                }
                a.t = 3.0;
            });
        }
    }
}

#[test]
fn eye_mood_follows_the_app_state() {
    use eye::EyeMood;
    let mut a = test_app(1.0);
    a.cfg.eye_moods = false;
    pomo(&mut a, 0, timer::Phase::Focus, 10);
    a.eye_mood_step();
    assert_eq!(a.eye.mood, EyeMood::Normal, "off in Settings: always the plain eye");

    a.cfg.eye_moods = true;
    a.eye_mood_step();
    assert_eq!(a.eye.mood, EyeMood::Focus, "a Pomodoro focus session is running");

    // a toast does nothing while it shows; when it ends the eye reacts
    show_toast(&mut a, ToastKind::NotifOpenFailed { app: "App".into() });
    a.eye_mood_step();
    assert_eq!(a.eye.mood, EyeMood::Focus);
    a.toast = None;
    a.eye_mood_step();
    assert_eq!(a.eye.mood, EyeMood::Surprised);

    a.eye.surprised_until = None;
    show_toast(&mut a, ToastKind::Timer { title: "Time's up".into(), label: "5 min timer".into() });
    a.eye_mood_step();
    a.toast = None;
    a.eye_mood_step();
    assert_eq!(a.eye.mood, EyeMood::Happy, "good news makes it happy");
}

/// Every key used to restart `edit_start`, which times the input bar's fade-in and the left panel's fade-out: the bar went
/// invisible and the panel came back on each key press (flicker while typing).
#[test]
fn typing_in_the_todo_input_does_not_restart_its_fade() {
    let mut a = test_app(1.0);
    open_slide(&mut a, SlideId::Todo);
    a.editing = true;
    a.edit_start = Instant::now() - Duration::from_secs(2);
    a.caret_t = Instant::now() - Duration::from_secs(2);
    a.caret_on = false;
    for c in "buy milk".chars() {
        unsafe { a.todo_char(c as u32) };
    }
    assert_eq!(a.input, "buy milk");
    assert!(a.edit_start.elapsed().as_secs_f32() >= 2.0, "the fade must not start over");
    assert!(a.caret_t.elapsed().as_secs_f32() < 0.5 && a.caret_on, "the caret is solid right after a key");
    unsafe { a.todo_char(8) };
    assert_eq!(a.input, "buy mil");
}

#[test]
fn the_eye_cheers_when_the_water_goal_is_reached() {
    use eye::EyeMood;
    let mut a = test_app(1.0);
    open_slide(&mut a, SlideId::Water);
    a.water_goal_t = Some(Instant::now());
    a.eye_mood_step();
    assert!(a.eye.happy_until.is_none(), "not while the Water slide is still open");
    a.hover = false;
    a.eye_mood_step();
    assert_eq!(a.eye.mood, EyeMood::Happy, "happy once the notch is small again");
    // a goal reached long ago (a new eye phase) does not cheer again
    let mut b = test_app(1.0);
    b.water_goal_t = Some(Instant::now() - Duration::from_secs(120));
    b.eye_mood_step();
    assert!(b.eye.happy_until.is_none());
}

#[test]
fn snap_playing() {
    shot("playing", 1.0, |a| {
        a.media = Media { title: "Almost Easy".into(), artist: "Avenged Sevenfold".into(), playing: true, pos: 60, dur: 240, pos_ms: 60_000, source: "Demo".into(), sources: 1 };
    });
}

#[test]
fn snap_timer_slide() {
    for s in SCALES {
        shot("timer-countdown", s, |a| open_slide(a, SlideId::Timer));
    }
    shot("timer-stopwatch", 1.0, |a| {
        a.tm.set_mode(timer::TMode::Stopwatch);
        a.tm.start(Instant::now() - Duration::from_millis(83_400));
        open_slide(a, SlideId::Timer);
    });
}

#[test]
fn snap_timer_chip_idle() {
    for s in SCALES {
        shot("timer-chip", s, |a| a.tm.start(Instant::now() - Duration::from_secs(61)));
    }
}

#[test]
fn snap_timer_toast() {
    shot("toast-timer", 1.0, |a| show_toast(a, ToastKind::Timer { title: "Time's up".into(), label: "5 min timer".into() }));
    shot("toast-notif-open-failed", 1.0, |a| show_toast(a, ToastKind::NotifOpenFailed { app: "OpenVPN Connect".into() }));
}

/// A Pomodoro that has finished `done` focus sessions and is in phase `phase`, running for `secs` seconds.
fn pomo(a: &mut App, done: u32, phase: timer::Phase, secs: u64) {
    a.tm.set_mode(timer::TMode::Pomodoro);
    a.tm.done = done;
    a.tm.phase = phase;
    a.tm.start(Instant::now() - Duration::from_secs(secs));
}

#[test]
fn snap_pomodoro() {
    for s in SCALES {
        shot("pomo-focus", s, |a| {
            pomo(a, 2, timer::Phase::Focus, 9 * 60 + 12);
            open_slide(a, SlideId::Timer);
        });
        shot("pomo-chip-focus", s, |a| pomo(a, 2, timer::Phase::Focus, 9 * 60 + 12));
    }
    shot("pomo-short-break", 1.0, |a| {
        pomo(a, 3, timer::Phase::Short, 70);
        open_slide(a, SlideId::Timer);
    });
    shot("pomo-long-break", 1.0, |a| {
        pomo(a, 4, timer::Phase::Long, 70);
        open_slide(a, SlideId::Timer);
    });
    shot("pomo-paused-fresh", 1.0, |a| {
        a.tm.set_mode(timer::TMode::Pomodoro);
        open_slide(a, SlideId::Timer);
    });
    shot("pomo-chip-break", 1.0, |a| pomo(a, 1, timer::Phase::Short, 70));
    shot("toast-pomo-focus-done", 1.0, |a| {
        show_toast(a, ToastKind::Timer { title: "Focus #4 done".into(), label: "Long break \u{b7} 15 min".into() })
    });
    shot("toast-pomo-break-over", 1.0, |a| show_toast(a, ToastKind::Timer { title: "Break over".into(), label: "Focus \u{b7} 25 min".into() }));
}

#[test]
fn snap_slide_todo() {
    shot("slide-todo", 1.0, |a| open_slide(a, SlideId::Todo));
}

#[test]
fn snap_slide_water() {
    shot("slide-water", 1.0, |a| open_slide(a, SlideId::Water));
}

/// Pictures of the real slides for the project site (`site/img`): made-up sample data, English, twice the size, on a
/// transparent background. Regenerate them with
/// `SNAPSHOT_DIR=site/img SNAPSHOT_TRANSPARENT=1 cargo test --release snap_site_slides`.
#[test]
fn snap_site_slides() {
    let _lang = i18n::restore_on_drop();
    i18n::set(i18n::EN);
    let _now = prayer::fake_now(860); // 14:20: Ashar (14:52) is next
    let s = 2.0;

    // Music: a song with a made-up cover (a pink-to-violet gradient with a pale sun)
    shot("site-music", s, |a| {
        let mut art = Pixmap::new(88, 88).expect("cover");
        for (i, px) in art.data_mut().chunks_exact_mut(4).enumerate() {
            let (x, y) = ((i % 88) as f32, (i / 88) as f32);
            let t = y / 87.0;
            let lerp = |a: f32, b: f32| (a + (b - a) * t) as u8;
            let sun = ((x - 62.0).powi(2) + (y - 26.0).powi(2)).sqrt() < 15.0;
            let c = if sun { [243, 201, 155] } else { [lerp(232.0, 126.0), lerp(92.0, 72.0), lerp(140.0, 214.0)] };
            px.copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
        a.art = Some(art);
        a.media = Media { title: "Midnight Drive".into(), artist: "Lunar Echoes".into(), playing: true, pos: 84, dur: 221, pos_ms: 84_000, source: "Demo".into(), sources: 1 };
        open_slide(a, SlideId::Music);
    });

    shot("site-prayer", s, |a| {
        a.cfg.lang = i18n::EN;
        prayer_day(a);
        open_slide(a, SlideId::Prayer);
    });
    shot("site-agenda", s, |a| {
        with_meetings(a);
        open_slide(a, SlideId::Agenda);
    });
    shot("site-timer", s, |a| {
        pomo(a, 2, timer::Phase::Focus, 9 * 60 + 12);
        open_slide(a, SlideId::Timer);
    });

    // Scrap: a note with two links that show their page titles (put in the cache, so no request goes out)
    let (docs, repo) = ("https://docs.rs/tiny-skia", "https://github.com/dirgaastya/hesewake-notch");
    linktitle::seed(docs, linktitle::LinkState::Title("tiny_skia - Rust".into()));
    linktitle::seed(repo, linktitle::LinkState::Title("dirgaastya/hesewake-notch".into()));
    shot("site-scrap", s, |a| {
        a.cfg.link_titles = true;
        a.note = format!("Friday demo\nRead {docs} and compare with {repo}\nAsk Rina about the slides");
        open_slide(a, SlideId::Scrap);
    });

    // Notifications: three made-up ones
    shot("site-notifs", s, |a| {
        a.notif_on = true;
        a.notif_access = notif::Access::Allowed;
        let mut items = notif::demo_items();
        for (it, (app, title, body)) in items.iter_mut().zip([
            ("Calendar", "Design review", "Starts in 10 minutes"),
            ("Team Chat", "Rina", "The release notes are ready for a look"),
            ("Mail", "Weekly summary", "Three tasks moved to Done"),
        ]) {
            it.app = app.into();
            it.title = title.into();
            it.body = body.into();
        }
        a.notifs = items;
        open_slide(a, SlideId::Notifications);
    });
}

#[test]
fn snap_slide_system() {
    shot("slide-system", 1.0, |a| open_slide(a, SlideId::System));
}

#[test]
fn snap_slide_music_empty() {
    shot("slide-music-empty", 1.0, |a| open_slide(a, SlideId::Music));
}

// ---------------------------------------------------------------- calendar

/// Jakarta time, UTC+7.
const WIB: i32 = 7 * 3600;

fn event(title: &str, start: i64, mins: i64, link: Option<&str>) -> ics::Event {
    ics::Event { summary: title.into(), start, end: start + mins * 60, all_day: false, link: link.map(str::to_string) }
}

fn now_s() -> i64 {
    notif::now_unix() as i64
}

#[test]
fn meeting_countdown_in_the_last_ten_minutes() {
    let mut a = test_app(1.0);
    let now = now_s();
    a.cal = vec![
        ics::Event { all_day: true, ..event("Holiday", now + 60, 24 * 60, None) },
        event("Standup", now + 8 * 60 + 30, 15, Some("https://meet.google.com/abc")),
        event("Review", now + 9 * 60, 60, None),
    ];
    let (e, m) = a.meeting_countdown(now).expect("countdown");
    assert_eq!((e.summary.as_str(), m), ("Standup", 9), "the soonest timed meeting, minutes rounded up; all-day ignored");
    a.cal = vec![event("Later", now + 11 * 60, 30, None)];
    assert!(a.meeting_countdown(now).is_none(), "more than 10 minutes away");
    a.cal = vec![event("Running", now - 60, 30, None)];
    assert!(a.meeting_countdown(now).is_none(), "already started");
}

#[test]
fn meeting_toast_once_when_it_starts() {
    let mut a = test_app(1.0);
    let start = now_s() - 20;
    a.cal = vec![event("Standup", start, 15, Some("https://meet.google.com/abc")), ics::Event { all_day: true, ..event("Holiday", start, 1440, None) }];
    assert!(a.meeting_minute(start + 20));
    let Some(Toast { kind: ToastKind::Meeting { title, at, link }, .. }) = &a.toast else { panic!("meeting toast") };
    assert_eq!((title.as_str(), *at, link.as_deref()), ("Standup", start, Some("https://meet.google.com/abc")));
    a.toast = None;
    assert!(!a.meeting_minute(start + 60), "only once per meeting");
    assert!(a.toast.is_none() && a.toast_q.is_empty(), "no toast for the all-day event");
    assert!(!a.meeting_minute(start + 10 * 60), "long after the start: no toast");
}

#[test]
fn meeting_toast_join_opens_the_link() {
    let mut a = test_app(1.0);
    let link = "https://meet.google.com/abc-defg-hij";
    show_toast(&mut a, ToastKind::Meeting { title: "Standup".into(), at: now_s(), link: Some(link.into()) });
    let (w, h) = a.toast_size();
    let (bx, by, bw, bh) = toast::meeting_join_rect(w, h);
    assert!(a.toast_click(bx + bw / 2.0, by + bh / 2.0));
    assert_eq!(sys::opened(), [link]);
    assert!(a.toast.is_none(), "the toast closes");
}

#[test]
fn calendar_button_pastes_and_removes_the_link() {
    let mut a = test_app(1.0);
    a.cal_button(Some("not a link".into()));
    assert_eq!(a.cal_link, None);
    assert!(a.cal_paste_err.is_some(), "tells that the clipboard has no ICS link");
    a.cal_button(Some(" webcal://calendar.google.com/x/basic.ics ".into()));
    assert_eq!(a.cal_link.as_deref(), Some("https://calendar.google.com/x/basic.ics"));
    assert_eq!(a.cal_status, calendar::CalStatus::Loading);
    a.cal_update(calendar::CalStatus::Ready, vec![event("Standup", now_s() + 600, 15, None)]);
    assert_eq!(a.cal.len(), 1);
    a.cal_button(None);
    assert!(a.cal_link.is_some(), "first press only asks to confirm");
    a.cal_button(None);
    assert_eq!(a.cal_link, None, "second press removes it");
    assert_eq!(a.cal_status, calendar::CalStatus::Off);
    assert!(a.cal.is_empty());
}

#[test]
fn agenda_lists_what_is_left_today_and_join_opens_the_link() {
    let mut a = test_app(1.0);
    // 28 Oct 2026 10:00 WIB
    let now = ics::unix_utc(2026, 10, 28, 3, 0, 0);
    let at = |h: u32, m: u32| ics::unix_utc(2026, 10, 28, h, m, 0) - WIB as i64;
    a.cal = vec![
        event("Done already", at(8, 0), 30, None),
        event("Design review", at(9, 45), 30, Some("https://zoom.us/j/1")),
        event("Lunch", at(12, 0), 60, None),
        event("Sprint planning", at(14, 0), 60, Some("https://meet.google.com/xyz")),
        event("Tomorrow", at(24 + 9, 0), 30, None),
        ics::Event { all_day: true, ..event("Company holiday", at(0, 0), 24 * 60, None) },
    ];
    let names: Vec<_> = a.agenda(now, WIB).iter().map(|e| e.summary.clone()).collect();
    assert_eq!(names, ["Company holiday", "Design review", "Lunch", "Sprint planning"], "all-day first, ended and tomorrow left out");
    open_slide(&mut a, SlideId::Agenda);
    let (x, y, w, h) = calendar::join_rect(1);
    assert_eq!(a.agenda_hit(x + w / 2.0, y + h / 2.0, now, WIB), Some(calendar::AgendaHit::Join(1)));
    let (x, y, w, h) = calendar::join_rect(2);
    assert_eq!(a.agenda_hit(x + w / 2.0, y + h / 2.0, now, WIB), None, "Lunch has no link, so no button");
}

#[test]
fn countdown_shows_whichever_comes_first() {
    let mut a = test_app(1.0);
    a.cfg.prayer_on = true;
    prayer_in(&mut a, 2, 12);
    a.cal = vec![event("Standup", now_s() + 5 * 60 - 10, 15, None)];
    assert_eq!(a.upcoming(), Some(calendar::Upcoming::Meeting("Standup".into(), 5)));
    a.cal = vec![event("Later", now_s() + 14 * 60, 15, None)];
    assert_eq!(a.upcoming(), Some(calendar::Upcoming::Prayer(2, 12)), "the meeting is not within 10 minutes yet");
    a.cfg.prayer_on = false;
    assert_eq!(a.upcoming(), None);
}

/// A day with meetings: one running with a Meet link, then two more today.
fn with_meetings(a: &mut App) {
    let now = now_s();
    a.cal_link = Some("https://calendar.google.com/x/basic.ics".into());
    a.cal_status = calendar::CalStatus::Ready;
    a.cal = vec![
        event("Design review", now - 10 * 60, 45, Some("https://meet.google.com/abc-defg-hij")),
        event("Lunch with the team", now + 90 * 60, 60, None),
        event("Sprint planning for the clipboard and calendar work", now + 3 * 3600, 60, Some("https://zoom.us/j/1")),
    ];
}

#[test]
fn snap_calendar() {
    for s in SCALES {
        shot("meeting-idle", s, |a| a.cal = vec![event("Standup", now_s() + 8 * 60, 15, None)]);
    }
    shot("meeting-playing", 1.0, |a| {
        a.cal = vec![event("Standup", now_s() + 8 * 60, 15, None)];
        a.media = Media { title: "Almost Easy".into(), artist: "Avenged Sevenfold".into(), playing: true, pos: 60, dur: 240, pos_ms: 60_000, source: "Demo".into(), sources: 1 };
    });
    shot("toast-meeting", 1.0, |a| {
        show_toast(a, ToastKind::Meeting { title: "Daily Standup".into(), at: now_s(), link: Some("https://meet.google.com/abc".into()) })
    });
    shot("toast-meeting-nolink", 1.0, |a| show_toast(a, ToastKind::Meeting { title: "1:1 with Rina".into(), at: now_s(), link: None }));
    shot("agenda", 1.0, |a| {
        with_meetings(a);
        open_slide(a, SlideId::Agenda);
    });
    shot("agenda-no-link", 1.0, |a| open_slide(a, SlideId::Agenda));
    shot("agenda-loading", 1.0, |a| {
        a.cal_link = Some("https://x.com/a.ics".into());
        a.cal_status = calendar::CalStatus::Loading;
        open_slide(a, SlideId::Agenda);
    });
    shot("agenda-failed", 1.0, |a| {
        a.cal_link = Some("https://x.com/a.ics".into());
        a.cal_status = calendar::CalStatus::Failed;
        open_slide(a, SlideId::Agenda);
    });
    shot("agenda-done-for-today", 1.0, |a| {
        a.cal_link = Some("https://x.com/a.ics".into());
        a.cal_status = calendar::CalStatus::Ready;
        a.cal = vec![event("Standup", now_s() + 30 * 3600, 15, None)];
        open_slide(a, SlideId::Agenda);
    });
    sw_shot("settingswin-calendar-off", page(CALENDAR));
    sw_shot("settingswin-calendar-synced", |a| {
        with_meetings(a);
        a.sw_show_page(CALENDAR);
    });
    let id = |a: &mut App| {
        a.cfg.lang = i18n::ID;
        i18n::set(i18n::ID);
    };
    let _lang = i18n::restore_on_drop();
    shot("id-agenda", 1.0, |a| {
        id(a);
        with_meetings(a);
        open_slide(a, SlideId::Agenda);
    });
    shot("id-toast-meeting", 1.0, |a| {
        id(a);
        show_toast(a, ToastKind::Meeting { title: "Daily Standup".into(), at: now_s(), link: Some("https://meet.google.com/abc".into()) })
    });
    sw_shot("id-settingswin-calendar", |a| {
        id(a);
        with_meetings(a);
        a.sw_show_page(CALENDAR);
    });
}

/// The main screens in Indonesian, for review.
#[test]
fn snap_indonesian() {
    let _lang = i18n::restore_on_drop();
    let id = |a: &mut App| {
        a.cfg.lang = i18n::ID;
        i18n::set(i18n::ID);
    };
    for (name, slide) in [("id-todo", SlideId::Todo), ("id-water", SlideId::Water), ("id-system", SlideId::System), ("id-notifs", SlideId::Notifications), ("id-music", SlideId::Music), ("id-clipboard", SlideId::Clipboard), ("id-ledge", SlideId::Ledge), ("id-scrap", SlideId::Scrap)] {
        shot(name, 1.0, |a| {
            id(a);
            open_slide(a, slide);
        });
    }
    shot("id-timer", 1.0, |a| {
        id(a);
        a.tm.start(Instant::now() - Duration::from_secs(100));
        open_slide(a, SlideId::Timer);
    });
    shot("id-pomodoro", 1.0, |a| {
        id(a);
        pomo(a, 2, timer::Phase::Focus, 9 * 60 + 12);
        open_slide(a, SlideId::Timer);
    });
    shot("id-clipboard-full", 1.0, |a| {
        id(a);
        with_clips(a, &CLIPS);
        open_slide(a, SlideId::Clipboard);
    });
    shot("id-toast-prayer", 1.0, |a| {
        id(a);
        show_toast(a, ToastKind::Prayer { idx: 2, at: 15 * 60 + 12 });
    });
    shot("id-toast-battery", 1.0, |a| {
        id(a);
        show_toast(a, ToastKind::LowBattery { pct: 15 });
    });
    shot("id-toast-water", 1.0, |a| {
        id(a);
        show_toast(a, ToastKind::Water);
    });
    shot("id-toast-mic", 1.0, |a| {
        id(a);
        show_toast(a, ToastKind::Privacy { cam: false, app: "Zoom".into() });
    });
}

/// Fake prayer times: prayer `idx` is `mins` minutes from now, the others are outside the countdown window.
fn prayer_in(a: &mut App, idx: usize, mins: u16) {
    let st = now_tm();
    let now = st.wHour * 60 + st.wMinute;
    let mut t = [0u16; 5];
    for (i, v) in t.iter_mut().enumerate() {
        *v = if i < idx { 0 } else if i == idx { now + mins } else { now + mins + 600 };
    }
    a.prayer = Some((0, t));
}

#[test]
fn snap_prayer() {
    for s in SCALES {
        shot("prayer-idle", s, |a| prayer_in(a, 2, 12));
    }
    shot("prayer-playing", 1.0, |a| {
        prayer_in(a, 3, 5);
        a.media = Media { title: "Almost Easy".into(), artist: "Avenged Sevenfold".into(), playing: true, pos: 60, dur: 240, pos_ms: 60_000, source: "Demo".into(), sources: 1 };
    });
    shot("prayer-with-timer", 1.0, |a| {
        prayer_in(a, 4, 9);
        a.tm.start(Instant::now() - Duration::from_secs(61));
    });
    shot("toast-prayer", 1.0, |a| show_toast(a, ToastKind::Prayer { idx: 2, at: 15 * 60 + 12 }));
    // the "Prayer times" row in Settings > Weather & prayer: see settingswin-7-weather
}

#[test]
fn snap_accents() {
    for (i, ac) in accent::ACCENTS.iter().enumerate() {
        let n = ac.name.to_lowercase();
        sw_shot(&format!("accent-{n}-settingswin"), |a| {
            a.cfg.accent = i;
            a.sw_show_page(LOOK);
        });
        shot(&format!("accent-{n}-todo"), 1.0, |a| {
            a.cfg.accent = i;
            open_slide(a, SlideId::Todo);
        });
        shot(&format!("accent-{n}-timer"), 1.0, |a| {
            a.cfg.accent = i;
            a.tm.start(Instant::now() - Duration::from_secs(100));
            open_slide(a, SlideId::Timer);
        });
    }
}

/// The accent setting really changes the render, and every accent produces a different image.
#[test]
fn accent_changes_the_rendered_slide() {
    let render = |i: usize| {
        let mut a = test_app(1.0);
        a.cfg.accent = i;
        open_slide(&mut a, SlideId::Todo);
        (a.w, a.h) = anim::target(&a);
        a.sp = a.slide as f32;
        render::draw(&mut a);
        a.gfx.as_ref().expect("gfx").pm.data().to_vec()
    };
    let shots: Vec<_> = (0..accent::ACCENTS.len()).map(render).collect();
    for i in 0..shots.len() {
        for j in i + 1..shots.len() {
            assert_ne!(shots[i], shots[j], "accents {i} and {j} render the same");
        }
    }
}

/// The Water slide (and its toast) follow the accent too: each accent renders differently.
#[test]
fn water_follows_the_accent() {
    let render = |i: usize, toast: bool| {
        let mut a = test_app(1.0);
        a.cfg.accent = i;
        if toast {
            show_toast(&mut a, ToastKind::Water);
        } else {
            open_slide(&mut a, SlideId::Water);
        }
        (a.w, a.h) = anim::target(&a);
        a.sp = a.slide as f32;
        render::draw(&mut a);
        a.gfx.as_ref().expect("gfx").pm.data().to_vec()
    };
    for toast in [false, true] {
        let shots: Vec<_> = (0..accent::ACCENTS.len()).map(|i| render(i, toast)).collect();
        for i in 0..shots.len() {
            for j in i + 1..shots.len() {
                assert_ne!(shots[i], shots[j], "accents {i} and {j} render the Water {} the same", if toast { "toast" } else { "slide" });
            }
        }
    }
}

#[test]
fn snap_water_accents() {
    for (i, ac) in accent::ACCENTS.iter().enumerate() {
        let n = ac.name.to_lowercase();
        shot(&format!("accent-{n}-water"), 1.0, |a| {
            a.cfg.accent = i;
            open_slide(a, SlideId::Water);
        });
        shot(&format!("accent-{n}-water-toast"), 1.0, |a| {
            a.cfg.accent = i;
            show_toast(a, ToastKind::Water);
        });
    }
}

#[test]
fn snap_slide_hotkeys() {
    // the Slides page with each slide's shortcut, and General with the "Slide hotkeys" toggle
    sw_shot("hotkeys-settingswin-slides", page(SLIDES));
    sw_shot("hotkeys-settingswin-general", page(GENERAL));
    sw_shot("hotkeys-settingswin-slides-off", |a| {
        a.cfg.slide_hotkeys = false;
        a.sw_show_page(SLIDES);
    });
    // Ctrl+Alt+3 from the idle notch
    shot("hotkeys-open-third", 1.0, |a| {
        assert!(a.slide_hotkey(2));
    });
}

/// Ctrl+Alt+N opens the Nth slide, the same key closes it again, and a missing slide is ignored.
#[test]
fn slide_hotkey_opens_and_closes() {
    let mut a = test_app(1.0);
    assert!(!a.expanded());
    assert!(a.slide_hotkey(2));
    assert!(a.expanded());
    assert_eq!(a.cur_id(), a.order[2]);
    assert!(a.slide_hotkey(0), "another hotkey switches slides");
    assert_eq!(a.cur(), 0);
    assert!(a.expanded());
    assert!(a.slide_hotkey(0), "same hotkey again closes");
    assert!(!a.expanded());
    assert!(!a.slide_hotkey(a.order.len()), "no slide at that position");
}

/// Fill the clipboard history, oldest first: (text, seconds ago).
fn with_clips(a: &mut App, clips: &[(&str, u64)]) {
    let now = Instant::now();
    for (s, ago) in clips {
        // `Instant` counts from boot: on a freshly started PC `now - 3 days` underflows and panics.
        let at = now.checked_sub(Duration::from_secs(*ago)).unwrap_or(now);
        a.clips.push(s, at);
    }
}

const CLIPS: [(&str, u64); 4] = [
    ("https://github.com/dirgaastya/hesewake-notch/issues/13", 3 * 86400),
    ("fn main() {\r\n    println!(\"hello\");\r\n}", 2 * 3600),
    ("Meeting notes: ship 0.6 after the clipboard slide lands, then look at the ICS calendar idea and the update check", 600),
    ("rhezaardiansyah", 20),
];

/// Middle of visible row `vi` on the Clipboard slide.
fn clip_row_y(vi: usize) -> f32 {
    clipboard::ROW_Y0 + vi as f32 * clipboard::ROW_P + clipboard::ROW_H / 2.0
}

fn set_slide(a: &mut App, id: SlideId, on: bool) {
    a.cfg.slides.iter_mut().find(|(s, _)| *s == id).expect("slide in config").1 = on;
}

#[test]
fn snap_clipboard() {
    shot("clipboard-empty", 1.0, |a| open_slide(a, SlideId::Clipboard));
    for s in SCALES {
        shot("clipboard", s, |a| {
            with_clips(a, &CLIPS);
            open_slide(a, SlideId::Clipboard);
        });
    }
    shot("clipboard-copied", 1.0, |a| {
        with_clips(a, &CLIPS);
        open_slide(a, SlideId::Clipboard);
        let hit = a.clip_hit(LX + 60.0, clip_row_y(2)).expect("third row");
        a.clip_apply(hit);
    });
    shot("clipboard-full-scrolled", 1.0, |a| {
        for i in 0..clipboard::MAX_ITEMS {
            a.clips.push(&format!("Copied text number {}", i + 1), Instant::now() - Duration::from_secs(60 * (10 - i as u64)));
        }
        open_slide(a, SlideId::Clipboard);
        a.clip_scroll = clipboard::MAX_ITEMS - 3;
    });
}

/// Clicking an entry gives its full text back for the clipboard and moves it to the top; the clipboard update that
/// follows does not add it twice.
#[test]
fn clipboard_click_copies_back_and_moves_to_top() {
    let mut a = test_app(1.0);
    with_clips(&mut a, &CLIPS);
    open_slide(&mut a, SlideId::Clipboard);
    let hit = a.clip_hit(LX + 60.0, clip_row_y(2));
    assert_eq!(hit, Some(clipboard::ClipHit::Copy(2)));
    assert_eq!(a.clip_apply(hit.unwrap()).as_deref(), Some(CLIPS[1].0), "full text, newlines kept");
    assert_eq!(a.clips.items()[0].text, CLIPS[1].0, "moved to the top");
    assert!(a.clip_flash.is_some(), "the row shows \"Copied\"");
    assert!(!a.on_clipboard(Some(CLIPS[1].0.into()), Instant::now()), "our own copy is not added again");
    assert_eq!(a.clips.len(), CLIPS.len());
    assert_eq!(a.clip_hit(LX + 60.0, EXP_H - 10.0), None, "below the rows");
}

#[test]
fn clipboard_remove_and_clear_buttons() {
    let mut a = test_app(1.0);
    with_clips(&mut a, &CLIPS);
    open_slide(&mut a, SlideId::Clipboard);
    let x_btn = LX + clipboard::row_w(a.clips.len()) - 15.0;
    assert_eq!(a.clip_hit(x_btn, clip_row_y(0)), Some(clipboard::ClipHit::Remove(0)));
    assert_eq!(a.clip_apply(clipboard::ClipHit::Remove(0)), None, "nothing to copy");
    assert_eq!(a.clips.items()[0].text, CLIPS[2].0);
    let (cx, cy, cw, ch) = clipboard::CLEAR_BTN;
    assert_eq!(a.clip_hit(cx + cw / 2.0, cy + ch / 2.0), Some(clipboard::ClipHit::Clear));
    a.clip_apply(clipboard::ClipHit::Clear);
    assert!(!a.clips.is_empty(), "first click only arms");
    a.clip_apply(clipboard::ClipHit::Clear);
    assert!(a.clips.is_empty());
    assert_eq!(a.clip_hit(cx + cw / 2.0, cy + ch / 2.0), None, "no Clear button on an empty list");
}

#[test]
fn clipboard_scrolls_with_the_wheel() {
    let mut a = test_app(1.0);
    for i in 0..5 {
        a.clips.push(&format!("clip {i}"), Instant::now());
    }
    open_slide(&mut a, SlideId::Clipboard);
    assert!(a.clip_wheel(true));
    assert_eq!(a.clip_scroll, 1);
    assert_eq!(a.clip_hit(LX + 60.0, clip_row_y(0)), Some(clipboard::ClipHit::Copy(1)), "rows follow the scroll");
    for _ in 0..5 {
        a.clip_wheel(true);
    }
    assert_eq!(a.clip_scroll, 2, "stops at the last full page");
    assert!(!a.clip_wheel(true));
    assert!(a.clip_wheel(false));
    assert_eq!(a.clip_scroll, 1);
    a.clip_apply(clipboard::ClipHit::Clear);
    a.clip_apply(clipboard::ClipHit::Clear);
    assert_eq!(a.clip_scroll, 0);
}

/// Nothing is recorded while the Clipboard slide is off, and turning it off forgets what was kept.
#[test]
fn clipboard_is_only_recorded_while_the_slide_is_on() {
    let mut a = test_app(1.0);
    set_slide(&mut a, SlideId::Clipboard, false);
    assert!(!a.on_clipboard(Some("secret".into()), Instant::now()));
    assert!(a.clips.is_empty());
    set_slide(&mut a, SlideId::Clipboard, true);
    assert!(a.on_clipboard(Some("hello".into()), Instant::now()));
    assert!(!a.on_clipboard(None, Instant::now()), "no text (or not allowed): nothing changes");
    assert_eq!(a.clips.len(), 1);
    set_slide(&mut a, SlideId::Clipboard, false);
    a.on_clipboard(Some("another".into()), Instant::now());
    assert!(a.clips.is_empty(), "turned off: history forgotten");
}

/// Busy mode (fullscreen video) with music playing: right after a toast such as the volume HUD closes, the notch
/// shrinks back to the thin line. The cover and the equalizer must not be drawn into that line, because the timer
/// can stop before the toast's grace period ends and leave them on screen.
#[test]
fn thin_line_stays_empty_right_after_a_toast() {
    let mut a = test_app(1.0);
    a.media = Media { title: "Netflix".into(), artist: String::new(), playing: true, pos: 60, dur: 240, pos_ms: 60_000, source: "Demo".into(), sources: 1 };
    a.busy = true;
    a.toast_end = Instant::now();
    assert!(a.toast_hold(), "still inside the grace period after the toast");
    (a.w, a.h) = anim::target(&a);
    assert_eq!((a.w, a.h), THIN);
    render::draw(&mut a);
    let g = a.gfx.as_ref().expect("gfx");
    let lit = g.pm.data().chunks_exact(4).filter(|p| p[0] > 8 || p[1] > 8 || p[2] > 8).count();
    assert_eq!(lit, 0, "the thin line shows {lit} coloured pixels");
}

/// Ctrl+Alt+M mutes every default microphone, the next press unmutes them, and each press shows the HUD.
#[test]
fn mic_hotkey_mutes_and_unmutes() {
    let mut a = test_app(1.0);
    let hud = |a: &App| match a.toast.as_ref().map(|t| &t.kind) {
        Some(ToastKind::Hud { kind: HudKind::Mic(s), .. }) => Some(*s),
        _ => None,
    };
    mic::set_fake(&[false, true]);
    a.mic_hotkey();
    assert_eq!(mic::fake(), vec![true, true], "one device was still on: mute both");
    assert_eq!(a.mic_muted, Some(true));
    assert_eq!(hud(&a), Some(Some(true)), "HUD says muted");
    a.mic_hotkey();
    assert_eq!(mic::fake(), vec![false, false], "all muted: unmute");
    assert_eq!(a.mic_muted, Some(false));
    assert_eq!(hud(&a), Some(Some(false)), "the HUD is updated in place");
}

/// Without a microphone the hotkey only says so: no mute state and nothing new in the notch.
#[test]
fn no_microphone_changes_nothing() {
    let mut a = test_app(1.0);
    mic::set_fake(&[]);
    let before = anim::target(&a);
    a.mic_hotkey();
    assert_eq!(mic::fake(), Vec::<bool>::new());
    assert_eq!(a.mic_muted, None);
    assert!(matches!(a.toast.as_ref().map(|t| &t.kind), Some(ToastKind::Hud { kind: HudKind::Mic(None), .. })), "HUD says there is no microphone");
    a.toast = None;
    assert_eq!(anim::target(&a), before, "the idle notch keeps its size");
    a.mic_apply(None);
    assert_eq!(a.priv_extra(), 0.0);
}

/// A mute made elsewhere (Windows, a keyboard mic key, another app) shows a crossed-out mic, without a toast.
#[test]
fn mute_from_elsewhere_shows_in_the_notch() {
    let mut a = test_app(1.0);
    assert_eq!(a.priv_extra(), 0.0, "mic on and unused: nothing");
    a.mic_apply(Some(true));
    assert!(a.toast.is_none(), "no toast for a change made elsewhere");
    let muted = a.priv_extra();
    assert!(muted > 0.0, "muted while no app uses the mic: the crossed-out mic still shows");
    a.priv_mic = vec!["Zoom".into()];
    assert_eq!(a.priv_extra(), muted, "in use and muted: one crossed-out mic, not a dot next to it");
    a.cfg.privacy_dot = false;
    assert_eq!(a.priv_extra(), muted, "with the dots off the mute still shows while the hotkey is on");
    a.cfg.mic_hotkey = false;
    assert_eq!(a.priv_extra(), 0.0, "both settings off: nothing");
    a.cfg.privacy_dot = true;
    a.cfg.mic_hotkey = true;
    a.mic_apply(Some(false));
    let dot = a.priv_extra();
    assert!(dot > 0.0 && dot < muted, "unmuted and in use: the orange dot again ({dot} < {muted})");
}

/// The mic HUD's name and state fit side by side in every language.
#[test]
fn mic_hud_text_fits() {
    let _lang = i18n::restore_on_drop();
    let mut g = Gfx::new(1.0);
    for lang in 0..i18n::LANGS.len() {
        i18n::set(lang);
        for s in [None, Some(false), Some(true)] {
            let (label, state) = toast::mic_hud_text(s);
            let used = g.width_ex(label, 14.0, true) + 8.0 + g.width_ex(state, 14.0, true);
            let room = toast::TOAST_HUD.0 - 54.0 - 20.0;
            assert!(used <= room, "lang {lang} {s:?}: {label:?} + {state:?} = {used:.1} px > {room} px");
        }
    }
}

#[test]
fn snap_mic_mute() {
    let _lang = i18n::restore_on_drop();
    for s in SCALES {
        shot("idle-mic-muted", s, |a| a.mic_muted = Some(true));
    }
    shot("idle-mic-in-use", 1.0, |a| a.priv_mic = vec!["Zoom".into()]);
    shot("idle-mic-muted-in-use", 1.0, |a| {
        a.mic_muted = Some(true);
        a.priv_mic = vec!["Zoom".into()];
    });
    shot("idle-cam-and-mic-muted", 1.0, |a| {
        a.mic_muted = Some(true);
        a.priv_mic = vec!["Zoom".into()];
        a.priv_cam = vec!["Zoom".into()];
    });
    shot("playing-mic-muted", 1.0, |a| {
        a.mic_muted = Some(true);
        a.media = Media { title: "Almost Easy".into(), artist: "Avenged Sevenfold".into(), playing: true, pos: 60, dur: 240, pos_ms: 60_000, source: "Demo".into(), sources: 1 };
    });
    shot("toast-mic-in-use-muted", 1.0, |a| {
        a.mic_muted = Some(true);
        show_toast(a, ToastKind::Privacy { cam: false, app: "Zoom".into() });
    });
    for lang in [i18n::EN, i18n::ID] {
        let pre = if lang == i18n::ID { "id-" } else { "" };
        for (name, s) in [("hud-mic-muted", Some(true)), ("hud-mic-on", Some(false)), ("hud-mic-none", None)] {
            shot(&format!("{pre}{name}"), 1.0, |a| {
                a.cfg.lang = lang;
                i18n::set(lang);
                show_toast(a, ToastKind::Hud { kind: HudKind::Mic(s), on: s == Some(false) });
            });
        }
    }
}

// ---------------------------------------------------------------- update check

fn release(v: &str) -> update::Release {
    update::Release { version: v.into(), url: format!("https://github.com/dirgaastya/hesewake-notch/releases/tag/v{v}"), installer: None }
}

/// A release that has an installer and its checksum file (so the toast offers one-click Install).
fn release_with_installer(v: &str) -> update::Release {
    let base = format!("https://github.com/dirgaastya/hesewake-notch/releases/download/v{v}");
    let installer = update::Installer { file: format!("HesewakeNotch-Setup-{v}.exe"), url: format!("{base}/HesewakeNotch-Setup-{v}.exe"), size: 3_300_000, sums_url: format!("{base}/SHA256SUMS") };
    update::Release { installer: Some(installer), ..release(v) }
}

fn update_note(a: &App) -> Option<update::Note> {
    match &a.toast {
        Some(Toast { kind: ToastKind::Update(n), .. }) => Some(n.clone()),
        _ => None,
    }
}

#[test]
fn update_toast_once_per_version() {
    let mut a = test_app(1.0);
    a.on_update(false, Some(release("99.0.0")));
    assert_eq!(update_note(&a), Some(update::Note::Available(release("99.0.0"))));
    assert_eq!(a.cfg.update_seen, "99.0.0");
    assert_eq!(a.update, Some(release("99.0.0")), "kept for the menu");
    a.toast = None;
    a.on_update(false, Some(release("99.0.0")));
    assert_eq!(update_note(&a), None, "the same version is told once");
    a.on_update(false, Some(release("99.0.1")));
    assert_eq!(update_note(&a), Some(update::Note::Available(release("99.0.1"))), "a newer one again");
}

#[test]
fn update_quiet_when_current_or_offline() {
    let mut a = test_app(1.0);
    a.on_update(false, Some(release(env!("CARGO_PKG_VERSION"))));
    assert_eq!((update_note(&a), a.update.clone()), (None, None), "same version: nothing");
    a.on_update(false, Some(release("0.0.1")));
    assert_eq!(update_note(&a), None, "older: nothing");
    a.on_update(false, None);
    assert_eq!(update_note(&a), None, "offline: silent");
}

#[test]
fn update_check_from_the_menu_always_answers() {
    let mut a = test_app(1.0);
    a.on_update(true, Some(release(env!("CARGO_PKG_VERSION"))));
    assert_eq!(update_note(&a), Some(update::Note::UpToDate));
    a.toast = None;
    a.on_update(true, None);
    assert_eq!(update_note(&a), Some(update::Note::Failed));
    a.toast = None;
    a.cfg.update_seen = "99.0.0".into();
    a.on_update(true, Some(release("99.0.0")));
    assert_eq!(update_note(&a), Some(update::Note::Available(release("99.0.0"))), "asked: shown even if seen before");
}

#[test]
fn update_checks_daily_and_never_when_off() {
    let mut a = test_app(1.0);
    let t0 = Instant::now();
    a.cfg.update_check = false;
    assert!(!a.update_tick(t0), "off: no network call");
    a.cfg.update_check = true;
    assert!(a.update_tick(t0), "first check");
    assert!(!a.update_tick(t0 + Duration::from_secs(60)), "still running");
    a.on_update(false, None);
    assert!(!a.update_tick(t0 + Duration::from_secs(3600)), "not before 24 hours");
    assert!(a.update_tick(t0 + update::INTERVAL + Duration::from_secs(1)), "again after 24 hours");
    assert_eq!(update::fetches(), vec![false, false], "two automatic checks, no manual one");
}

#[test]
fn update_toast_download_opens_the_release() {
    let mut a = test_app(1.0);
    a.on_update(false, Some(release("99.0.0")));
    if let Some(t) = a.toast.as_mut() {
        t.t0 = Instant::now() - Duration::from_millis(1500);
    }
    let (bx, by, bw, bh) = update::button_rect(toast::TOAST_UPDATE.0, toast::TOAST_UPDATE.1);
    let _ = sys::opened();
    assert!(a.toast_click(bx + bw / 2.0, by + bh / 2.0));
    assert_eq!(sys::opened(), vec![release("99.0.0").url]);
    assert!(a.toast.is_none());
}

#[test]
fn snap_update_toasts() {
    let _lang = i18n::restore_on_drop();
    for (lang, prefix) in [(i18n::EN, "update"), (i18n::ID, "id-update")] {
        i18n::set(lang);
        shot(&format!("{prefix}-toast-available"), 1.0, |a| show_toast(a, ToastKind::Update(update::Note::Available(release("0.9.0")))));
        shot(&format!("{prefix}-toast-up-to-date"), 1.0, |a| show_toast(a, ToastKind::Update(update::Note::UpToDate)));
        shot(&format!("{prefix}-toast-failed"), 1.0, |a| show_toast(a, ToastKind::Update(update::Note::Failed)));
        sw_shot(&format!("{prefix}-settingswin-general"), |a| {
            a.cfg.lang = lang;
            a.sw_show_page(GENERAL);
        });
    }
    shot("update-toast-available", 1.5, |a| show_toast(a, ToastKind::Update(update::Note::Available(release("0.9.0")))));
}

// ---------------------------------------------------------------- Wibu mode
/// An opaque picture in one color, at canvas size (what the loader hands over).
fn wibu_bg(s: f32, rgb: [u8; 3]) -> Pixmap {
    let (w, h) = scale::canvas(s);
    let mut pm = Pixmap::new(w as u32, h as u32).unwrap();
    pm.fill(Color::from_rgba8(rgb[0], rgb[1], rgb[2], 255));
    pm
}

fn wibu_on(a: &mut App, rgb: [u8; 3]) {
    a.cfg.wibu = true;
    a.cfg.wibu_file = "C:\\x.png".into();
    a.wibu.bg = Some(wibu_bg(a.scale, rgb));
}

/// The canvas after drawing `a` at its target size.
fn drawn(a: &mut App) -> Vec<u8> {
    let (w, h) = anim::target(a);
    (a.w, a.h) = (w, h);
    a.sp = a.slide as f32;
    render::draw(a);
    a.gfx.as_ref().unwrap().pm.data().to_vec()
}

#[test]
fn wibu_shows_darkened_behind_the_open_notch() {
    for s in SCALES {
        let mut a = test_app(s);
        open_slide(&mut a, SlideId::Todo);
        wibu_on(&mut a, [255, 255, 255]);
        let px = drawn(&mut a);
        let pw = a.gfx.as_ref().unwrap().pm.width() as usize;
        // an empty spot inside the notch, right of the slide's content
        let (x, y) = (((CX + EXP_W / 2.0 - 6.0) * s) as usize, ((EXP_H - 30.0) * s) as usize);
        let at = &px[(y * pw + x) * 4..(y * pw + x) * 4 + 4];
        assert!((70..=90).contains(&at[0]), "70% dim of white, got {at:?}");
        assert_eq!(at[3], 255);
        assert_eq!(&px[..4], &[0, 0, 0, 0], "outside the notch stays transparent");
        let right = (CX + EXP_W / 2.0 + 15.0) * s;
        let y = (EXP_H / 2.0 * s) as usize;
        assert_eq!(px[(y * pw + right as usize) * 4 + 3], 0, "right of the notch stays transparent");
    }
}

/// The small notch and toasts look exactly as without the mode.
#[test]
fn wibu_leaves_the_small_notch_and_toasts_alone() {
    let states: [fn(&mut App); 3] = [
        |_| {},
        |a| a.media = Media { title: "Song".into(), playing: true, ..Media::default() },
        |a| show_toast(a, ToastKind::Hud { kind: HudKind::Caps, on: true }),
    ];
    // magenta appears nowhere else in these states (their animations run on the clock, so no two frames are equal)
    let magenta = |px: &[u8]| px.chunks_exact(4).filter(|p| p[0] as u16 > p[1] as u16 + 30 && p[2] as u16 > p[1] as u16 + 30).count();
    for setup in states {
        let mut a = test_app(1.0);
        setup(&mut a);
        wibu_on(&mut a, [255, 0, 255]);
        assert_eq!(magenta(&drawn(&mut a)), 0, "the image must not show");
    }
    let mut a = test_app(1.0);
    open_slide(&mut a, SlideId::Todo);
    wibu_on(&mut a, [255, 0, 255]);
    assert!(magenta(&drawn(&mut a)) > 10_000, "the open notch does show it");
}

/// While the notch opens, the image fades in with it, and more dim means darker.
#[test]
fn wibu_follows_expand_progress_and_dim() {
    let bright_at = |h: f32, dim: u8| {
        let mut a = test_app(1.0);
        open_slide(&mut a, SlideId::Todo);
        wibu_on(&mut a, [255, 255, 255]);
        a.cfg.wibu_dim = dim;
        a.sp = a.slide as f32;
        (a.w, a.h) = (EXP_W, h);
        render::draw(&mut a);
        let g = a.gfx.as_ref().unwrap();
        let (x, y) = ((CX + EXP_W / 2.0 - 6.0) as usize, (h - 30.0) as usize);
        g.pm.data()[(y * g.pm.width() as usize + x) * 4]
    };
    assert!(bright_at(EXP_H, 70) > bright_at(100.0, 70));
    assert!(bright_at(EXP_H, 50) > bright_at(EXP_H, 80));
}

/// After a scale change the old image no longer fits: nothing is drawn until the new one arrives.
#[test]
fn wibu_skips_an_image_of_the_old_scale() {
    let mut a = test_app(1.5);
    open_slide(&mut a, SlideId::Todo);
    wibu_on(&mut a, [255, 255, 255]);
    a.wibu.bg = Some(wibu_bg(1.0, [255, 255, 255]));
    let mut plain = test_app(1.5);
    open_slide(&mut plain, SlideId::Todo);
    assert!(drawn(&mut a) == drawn(&mut plain));
}

/// A missing file: black notch, the mode stays on, and the row says what is wrong.
#[test]
fn wibu_missing_file_keeps_the_notch_black() {
    let mut a = test_app(1.0);
    open_slide(&mut a, SlideId::Todo);
    a.wibu_picked(Some("C:\\does\\not\\exist.png".into()));
    assert!(a.cfg.wibu && a.wibu.failed && a.wibu.bg.is_none());
    a.cfg.wibu = true;
    assert_eq!(settingswin::row_sub(&a, LOOK, opts::Rid::WibuFile).as_deref(), Some(i18n::tr("Can't read the image")));
    let mut plain = test_app(1.0);
    open_slide(&mut plain, SlideId::Todo);
    assert!(drawn(&mut a) == drawn(&mut plain));
}

#[test]
fn wibu_file_dialog_answers() {
    let mut a = test_app(1.0);
    a.cfg.wibu = true;
    a.wibu_picked(None);
    assert!(!a.cfg.wibu, "cancelled with no file: off again");
    a.cfg.wibu = true;
    a.cfg.wibu_file = "C:\\Pictures\\a.png".into();
    a.wibu_picked(None);
    assert!(a.cfg.wibu, "cancelling a change keeps the mode");
    assert_eq!(a.cfg.wibu_file, "C:\\Pictures\\a.png", "and the file");
}

/// Turning it off frees the image; the two extra rows come and go with it.
#[test]
fn wibu_rows_and_toggle() {
    use opts::Rid;
    let has = |a: &App, r: Rid| settingswin::rows_on(a, LOOK).iter().any(|row| row.0 == r);
    let mut a = test_app(1.0);
    assert!(has(&a, Rid::Wibu) && !has(&a, Rid::WibuFile) && !has(&a, Rid::WibuDim), "off: only the toggle");
    wibu_on(&mut a, [1, 2, 3]);
    assert!(has(&a, Rid::WibuFile) && has(&a, Rid::WibuDim), "on: the image and dim rows");
    assert_eq!(settingswin::row_sub(&a, LOOK, Rid::WibuFile).as_deref(), Some(i18n::tr("JPG, PNG or WebP")));
    a.sw_show_page(LOOK);
    settingswin::render(&mut a);
    settingswin::scroll_to_end(&mut a);
    settingswin::render(&mut a);
    sw_press(&mut a, settingswin::Hit::Step(Rid::WibuDim, false));
    assert_eq!(a.cfg.wibu_dim, 60, "the dim steps down from 70");
    sw_press(&mut a, settingswin::Hit::Press(Rid::Wibu));
    assert!(!a.cfg.wibu);
    assert!(a.wibu.bg.is_none(), "the image is released");
    assert!(!has(&a, Rid::WibuFile) && !has(&a, Rid::WibuDim));
}

/// A bright picture behind every slide, for checking readability by eye (SNAPSHOT_DIR), in the worst case.
#[test]
fn snap_wibu_on_a_white_image() {
    let ids: Vec<SlideId> = test_app(1.0).order.clone();
    for id in ids {
        shot(&format!("wibu-white-{id:?}"), 1.0, |a| {
            open_slide(a, id);
            wibu_on(a, [255, 255, 255]);
        });
    }
    sw_shot("wibu-settings-look", |a| {
        wibu_on(a, [255, 255, 255]);
        a.sw_show_page(LOOK);
    });
}

// ---------------------------------------------------------------- audio output switcher

fn three_outputs() {
    output::set_fake(
        &[
            ("spk", "Speakers (Realtek(R) Audio)", false),
            ("hp", "Headphones (WH-1000XM4 Stereo)", true),
            ("mon", "LG ULTRAGEAR (NVIDIA High Definition Audio)", false),
        ],
        Some("spk"),
    );
}

/// The Music slide with three playback devices, Speakers being the default.
fn music_with_outputs(a: &mut App) {
    three_outputs();
    a.out_refresh();
    open_slide(a, SlideId::Music);
}

fn default_output() -> Option<String> {
    output::with_fake(|f| f.cur.clone())
}

/// A click on the output button opens the list; a click on a row makes that device the default for every role.
#[test]
fn output_button_opens_the_list_and_picks_a_device() {
    let mut a = test_app(1.0);
    music_with_outputs(&mut a);
    assert!(!a.out_list_shown());
    assert!(a.out_click(output::BTN.0, output::BTN.1));
    assert!(a.out_list_shown());
    let (rx, ry) = output::row_pos(1);
    assert!(a.out_click(rx + 60.0, ry + 12.0));
    assert_eq!(default_output().as_deref(), Some("hp"));
    assert_eq!(output::with_fake(|f| f.calls.len()), 3, "Console, Multimedia and Communications");
    assert!(!a.out_list_shown(), "the list closes after a pick");
    assert_eq!(a.outs.cur.as_deref(), Some("hp"));
    assert!(a.out_t.elapsed() < Duration::from_secs(1), "the overlay shows the new device");
}

/// The list closes again on the button, on a click outside it (which does nothing else) and on a slide change.
#[test]
fn output_list_closes_on_button_outside_click_and_slide_change() {
    let mut a = test_app(1.0);
    music_with_outputs(&mut a);
    a.out_click(output::BTN.0, output::BTN.1);
    assert!(a.out_click(output::BTN.0, output::BTN.1));
    assert!(!a.out_list_shown(), "the button closes it again");
    a.out_click(output::BTN.0, output::BTN.1);
    assert!(a.out_click(RX - 10.0, 60.0), "a click outside only closes the list");
    assert!(!a.out_list_shown());
    assert_eq!(output::with_fake(|f| f.calls.len()), 0, "nothing was switched");
    a.out_click(output::BTN.0, output::BTN.1);
    a.step(1);
    assert!(!a.out_open, "another slide closes it");
    a.step(-1);
    assert!(!a.out_list_shown());
    a.out_click(output::BTN.0, output::BTN.1);
    a.hover = false;
    assert!(!a.out_list_shown(), "never drawn while the notch is closed");
    a.hover = true;
    a.lyric_mode = true;
    assert!(!a.out_list_shown(), "nor in the lyrics view");
    assert!(!a.out_click(output::BTN.0, output::BTN.1), "the lyrics view has no output button");
}

/// The wheel on the button moves to the next (down) or previous (up) device, wrapping around.
#[test]
fn output_wheel_on_the_button_cycles_devices() {
    let mut a = test_app(1.0);
    music_with_outputs(&mut a);
    let (bx, by) = output::BTN;
    for want in ["hp", "mon", "spk"] {
        assert!(a.out_wheel(bx, by, -120));
        assert_eq!(default_output().as_deref(), Some(want));
        assert_eq!(a.outs.cur.as_deref(), Some(want));
    }
    assert!(a.out_wheel(bx, by, 120));
    assert_eq!(default_output().as_deref(), Some("mon"), "wheel up goes back");
    assert!(!a.out_wheel(MCX, MCY, -120), "elsewhere on the controls the wheel still sets the volume");
}

/// Plugging and unplugging devices updates the list; when the last one goes the list closes.
#[test]
fn output_list_follows_devices_added_and_removed() {
    let mut a = test_app(1.0);
    music_with_outputs(&mut a);
    a.out_click(output::BTN.0, output::BTN.1);
    // speakers unplugged: Windows moves the default to the headphones
    output::with_fake(|f| {
        f.list.retain(|d| d.id != "spk");
        f.cur = Some("hp".into());
    });
    a.out_refresh();
    assert_eq!(a.outs.list.len(), 2);
    assert_eq!(a.outs.current().map(|d| d.id.as_str()), Some("hp"));
    assert!(a.out_list_shown());
    output::with_fake(|f| f.list.push(output::Device { id: "usb".into(), name: "Speakers (USB Audio)".into(), phones: false }));
    a.out_refresh();
    assert_eq!(a.outs.list.len(), 3, "a new device shows up");
    output::with_fake(|f| {
        f.list.clear();
        f.cur = None;
    });
    a.out_refresh();
    assert!(!a.out_list_shown(), "no devices left: the list closes");
    assert!(a.outs.current().is_none());
}

/// If Windows refuses the switch, the sound settings open; nothing else happens.
#[test]
fn output_switch_failure_opens_sound_settings() {
    let mut a = test_app(1.0);
    music_with_outputs(&mut a);
    output::with_fake(|f| f.refuse = true);
    let _ = sys::opened();
    a.out_pick("hp");
    assert_eq!(sys::opened(), vec!["ms-settings:sound".to_string()]);
    assert_eq!(a.outs.cur.as_deref(), Some("spk"), "still the old device");
    assert!(a.out_t.elapsed() > Duration::from_secs(2), "no overlay");
}

/// Picking the current device, or the wheel with only one device, switches nothing; the wheel still shows the name.
#[test]
fn output_single_device_changes_nothing() {
    let mut a = test_app(1.0);
    output::set_fake(&[("spk", "Speakers (Realtek(R) Audio)", false)], Some("spk"));
    a.out_refresh();
    open_slide(&mut a, SlideId::Music);
    assert!(a.out_wheel(output::BTN.0, output::BTN.1, -120), "taken, so the volume does not move");
    assert_eq!(output::with_fake(|f| f.calls.len()), 0);
    assert!(a.out_t.elapsed() < Duration::from_secs(1), "shows which device plays");
    a.out_pick("spk");
    assert_eq!(output::with_fake(|f| f.calls.len()), 0, "already the default");
}

/// Without any playback device the button opens the Windows sound settings.
#[test]
fn output_without_devices_opens_sound_settings() {
    let mut a = test_app(1.0);
    output::set_fake(&[], None);
    a.out_refresh();
    open_slide(&mut a, SlideId::Music);
    let _ = sys::opened();
    assert!(a.out_click(output::BTN.0, output::BTN.1));
    assert!(!a.out_list_shown());
    assert_eq!(sys::opened(), vec!["ms-settings:sound".to_string()]);
}

/// More devices than rows: the wheel over the list scrolls it, and rows map to the scrolled devices.
#[test]
fn output_list_scrolls_with_many_devices() {
    let mut a = test_app(1.0);
    let names: Vec<(String, String)> = (0..6).map(|i| (format!("d{i}"), format!("Speakers {i} (USB Audio)"))).collect();
    let list: Vec<(&str, &str, bool)> = names.iter().map(|(id, n)| (id.as_str(), n.as_str(), false)).collect();
    output::set_fake(&list, Some("d0"));
    a.out_refresh();
    open_slide(&mut a, SlideId::Music);
    a.out_click(output::BTN.0, output::BTN.1);
    let (px, py) = (output::PANEL.0 + 40.0, output::PANEL.1 + 40.0);
    assert!(a.out_wheel(px, py, -120));
    assert_eq!(a.out_scroll, 1);
    for _ in 0..5 {
        a.out_wheel(px, py, -120);
    }
    assert_eq!(a.out_scroll, 6 - output::MAX_ROWS, "stops at the last row");
    assert_eq!(output::with_fake(|f| f.calls.len()), 0, "scrolling the list switches nothing");
    let (rx, ry) = output::row_pos(0);
    a.out_click(rx + 60.0, ry + 12.0);
    assert_eq!(default_output().as_deref(), Some("d2"));
}

#[test]
fn snap_output() {
    shot("music-output-speaker", 1.0, music_with_outputs);
    shot("music-output-headphones", 1.0, |a| {
        music_with_outputs(a);
        output::with_fake(|f| f.cur = Some("hp".into()));
        a.out_refresh();
    });
    for s in SCALES {
        shot("music-output-list", s, |a| {
            music_with_outputs(a);
            a.out_click(output::BTN.0, output::BTN.1);
        });
    }
    shot("music-output-switched", 1.0, |a| {
        music_with_outputs(a);
        a.out_pick("hp");
        a.out_t = Instant::now() - Duration::from_millis(300);
    });
    // the volume overlay is as wide as the output overlay, so it covers the output button too
    shot("music-volume-overlay", 1.0, |a| {
        music_with_outputs(a);
        a.vol_state = (64, false);
        a.vol_t = Instant::now() - Duration::from_millis(300);
    });
    shot("music-output-many", 1.0, |a| {
        output::set_fake(
            &[
                ("a", "Speakers (Realtek(R) Audio)", false),
                ("b", "Headset Earphone (Jabra Evolve2 65 with a long product name)", true),
                ("c", "LG ULTRAGEAR (NVIDIA High Definition Audio)", false),
                ("d", "Headphones (AirPods Pro)", true),
                ("e", "Digital Output (S/PDIF)", false),
            ],
            Some("d"),
        );
        a.out_refresh();
        open_slide(a, SlideId::Music);
        a.out_click(output::BTN.0, output::BTN.1);
        a.out_wheel(output::PANEL.0 + 40.0, output::PANEL.1 + 40.0, -120);
    });
}

/// The lyrics mode shows where the lyrics came from ("via lrc.red"), in both languages.
#[test]
fn lyric_mode_credits_the_source() {
    let _lang = i18n::restore_on_drop();
    for (lang, prefix) in [(i18n::EN, "lyrics"), (i18n::ID, "id-lyrics")] {
        i18n::set(lang);
        for (src, name) in [(lyrics::Source::Lrclib, "lrclib"), (lyrics::Source::LrcRed, "lrcred")] {
            shot(&format!("{prefix}-credit-{name}"), 1.0, |a| {
                a.media.title = "Song".into();
                a.media.artist = "Artist".into();
                a.media.dur = 200;
                a.media.playing = true;
                a.lyrics = lyrics::Lyrics::Synced(lyrics::parse_lrc("[00:01.00]First line
[00:05.00]Second line
[00:09.00]Third line"), src);
                a.lyric_mode = true;
                open_slide(a, SlideId::Music);
            });
        }
    }
}

/// App with one notification (id 7) listed on the Notifications slide.
fn notif_app() -> App {
    let mut a = test_app(1.0);
    a.notif_on = true;
    a.notif_access = notif::Access::Allowed;
    let mut items = notif::demo_items();
    items.truncate(1);
    items[0].id = 7;
    items[0].aumid = Some("Chrome".into());
    a.notifs = items;
    a
}

/// The row opens the app; only the x at its right end dismisses it. Row y: first row of the list.
#[test]
fn notif_row_click_opens_and_the_x_dismisses() {
    let mut a = notif_app();
    let y = 40.0 + 17.0;
    a.notif_click(LX + 60.0, y);
    assert_eq!(notifopen::opened(), vec![7], "the row opens");
    assert!(a.notifs[0].dismiss.is_none(), "not dismissed until it opened");

    a.notif_click(LX + 60.0, y);
    assert!(notifopen::opened().is_empty(), "a second click while opening does not open it twice");

    a.notif_apply(vec![notif::NotifEvent::Opened { id: 7, ok: true }]);
    assert!(a.notifs[0].dismiss.is_some(), "opened: done, like a click in Windows");

    let mut a = notif_app();
    a.notif_click(LX + CW - 16.0, y);
    assert!(notifopen::opened().is_empty(), "the x does not open");
    assert!(a.notifs[0].dismiss.is_some(), "the x dismisses");
}

/// A failed open keeps the notification, says so, and can be tried again.
#[test]
fn notif_open_failure_keeps_the_item() {
    let mut a = notif_app();
    a.notif_click(LX + 60.0, 40.0 + 17.0);
    assert_eq!(notifopen::opened(), vec![7]);
    let app = a.notifs[0].app.clone();
    a.notif_apply(vec![notif::NotifEvent::Opened { id: 7, ok: false }]);
    assert!(a.notifs[0].dismiss.is_none() && !a.notifs[0].opening);
    assert_eq!(a.toast.as_ref().map(|t| t.kind.clone()), Some(ToastKind::NotifOpenFailed { app }));
    assert!(!a.toast_has_button(), "nothing to press on the failure toast");
    a.toast = None;
    a.notif_click(LX + 60.0, 40.0 + 17.0);
    assert_eq!(notifopen::opened(), vec![7], "can be tried again");
    // the answer for a notification that is already gone is ignored
    a.notif_apply(vec![notif::NotifEvent::Opened { id: 99, ok: false }]);
    assert!(a.toast.is_none());
}

/// A click on the toast opens the app; hovering it must not cancel it first.
#[test]
fn notif_toast_click_opens() {
    let mut a = notif_app();
    show_toast(&mut a, ToastKind::Notification { id: 7 });
    assert!(a.toast_has_button(), "hovering the toast does not cancel it");
    assert!(!a.toast_click(5.0, 150.0), "outside the toast");
    assert!(notifopen::opened().is_empty());
    assert!(a.toast_click(CX, 20.0));
    assert_eq!(notifopen::opened(), vec![7]);
    assert!(a.toast.is_none(), "the toast ends");
}

/// Toasts with a button must not let the hover open the notch (that cancels the toast before the button is pressed).
#[test]
fn toasts_with_buttons_are_not_cancelled_by_hover() {
    let mut a = test_app(1.0);
    assert!(!a.toast_has_button(), "no toast");
    show_toast(&mut a, ToastKind::Water);
    assert!(a.toast_has_button(), "Snooze / Drank");
    show_toast(&mut a, ToastKind::Update(update::Note::Available(release("9.9.9"))));
    assert!(a.toast_has_button(), "Download");
    show_toast(&mut a, ToastKind::Meeting { title: "Standup".into(), at: now_s(), link: Some("https://meet.google.com/abc-defg-hij".into()) });
    assert!(a.toast_has_button(), "Join");
    show_toast(&mut a, ToastKind::Update(update::Note::UpToDate));
    assert!(!a.toast_has_button(), "nothing to press");
    show_toast(&mut a, ToastKind::Charging { pct: 50 });
    assert!(!a.toast_has_button());
}

/// One click on Install starts the download and turns the toast into a progress toast; a failure falls back to the
/// release page; without an installer the button still just opens the release page.
#[test]
fn update_install_flow() {
    let mut a = test_app(1.0);
    let r = release_with_installer("99.0.0");
    show_toast(&mut a, ToastKind::Update(update::Note::Available(r.clone())));
    let (w, h) = toast::TOAST_UPDATE;
    let (bx, by, bw, bh) = update::button_rect(w, h);
    assert!(a.toast_click(bx + bw / 2.0, by + bh / 2.0));
    assert_eq!(update::installs(), vec!["HesewakeNotch-Setup-99.0.0.exe".to_string()], "the download started");
    assert!(sys::opened().is_empty(), "the browser is not opened");
    assert_eq!(update_note(&a), Some(update::Note::Downloading(0)));
    assert!(a.toast_has_button(), "hover must not cancel the progress toast");
    assert!(a.toast_click(bx + bw / 2.0, by + bh / 2.0), "clicks are swallowed while downloading");
    assert!(update::installs().is_empty(), "no second download");
    assert!(a.toast.is_some());

    // a failed download offers the release page
    a.update = Some(r.clone());
    a.set_update_note(update::Note::DownloadFailed(r.clone()));
    assert!(a.toast_click(bx + bw / 2.0, by + bh / 2.0));
    assert_eq!(sys::opened(), vec![r.url.clone()]);
    assert!(a.toast.is_none());

    // no installer asset: the old behaviour
    let plain = release("99.0.0");
    show_toast(&mut a, ToastKind::Update(update::Note::Available(plain.clone())));
    assert!(a.toast_click(bx + bw / 2.0, by + bh / 2.0));
    assert_eq!(sys::opened(), vec![plain.url]);
    assert!(update::installs().is_empty());
}

#[test]
fn snap_update_install_toasts() {
    let _lang = i18n::restore_on_drop();
    for (lang, prefix) in [(i18n::EN, "update"), (i18n::ID, "id-update")] {
        i18n::set(lang);
        shot(&format!("{prefix}-toast-install"), 1.0, |a| show_toast(a, ToastKind::Update(update::Note::Available(release_with_installer("9.9.9")))));
        shot(&format!("{prefix}-toast-downloading"), 1.0, |a| show_toast(a, ToastKind::Update(update::Note::Downloading(63))));
        shot(&format!("{prefix}-toast-download-failed"), 1.0, |a| show_toast(a, ToastKind::Update(update::Note::DownloadFailed(release("9.9.9")))));
    }
}

// ---------------------------------------------------------------- download progress

const MIB: u64 = 1024 * 1024;

fn dl(name: &str, size: u64, speed: u64) -> downloads::DlView {
    downloads::DlView { name: name.into(), path: format!("C:\\Users\\me\\Downloads\\{name}.crdownload"), size, speed }
}

/// A running download takes the countdown slot ("↓ 4.1 MB/s"); a prayer or meeting that is near goes first.
#[test]
fn download_speed_shows_in_the_countdown_slot() {
    let mut a = test_app(1.0);
    a.cfg.prayer_on = false;
    a.dl_apply(vec![dl("report.pdf", 23 * MIB, 3 * MIB), dl("setup.exe", 5 * MIB, MIB + 100 * 1024)], Vec::new());
    assert_eq!(a.dl_speed(), Some(4 * MIB + 100 * 1024), "total of both");
    assert_eq!(a.upcoming(), Some(calendar::Upcoming::Download(4 * MIB + 100 * 1024)));
    let mut g = Gfx::new(1.0);
    let (label, _) = a.countdown_text(&mut g).expect("label");
    assert!(label.ends_with("4.1 MB/s"), "{label}");
    a.cfg.prayer_on = true;
    prayer_in(&mut a, 2, 12);
    assert_eq!(a.upcoming(), Some(calendar::Upcoming::Prayer(2, 12)), "the prayer countdown goes first");
    a.cfg.prayer_on = false;
    a.dl_apply(Vec::new(), Vec::new());
    assert_eq!(a.upcoming(), None, "done: the slot is free again");
}

/// A finished download pops a toast; Open opens the file, Show in folder selects it in Explorer.
#[test]
fn finished_download_toast_opens_or_shows_the_file() {
    let path = "C:\\Users\\me\\Downloads\\report.pdf";
    let mut a = test_app(1.0);
    a.dl_apply(Vec::new(), vec![path.to_string()]);
    assert!(matches!(a.toast.as_ref().map(|t| &t.kind), Some(ToastKind::Downloaded { path: p }) if p == path));
    assert!(a.toast_has_button(), "hovering the toast must not cancel it");
    assert_eq!(a.toast_size(), downloads::TOAST_DOWNLOAD);
    a.toast.as_mut().unwrap().t0 = Instant::now() - Duration::from_secs(1);
    let _ = sys::opened();
    let (open, folder) = downloads::toast_buttons();
    assert!(a.toast_click(open.0 + open.2 / 2.0, open.1 + open.3 / 2.0));
    assert_eq!(sys::opened(), vec![path.to_string()]);
    assert!(a.toast.is_none());

    a.dl_apply(Vec::new(), vec![path.to_string()]);
    a.toast.as_mut().unwrap().t0 = Instant::now() - Duration::from_secs(1);
    assert!(a.toast_click(folder.0 + folder.2 / 2.0, folder.1 + folder.3 / 2.0));
    assert_eq!(sys::opened(), vec![format!("select:{path}")]);
}

/// With the setting off nothing shows, even if the watcher still sent something.
#[test]
fn downloads_off_shows_nothing() {
    let mut a = test_app(1.0);
    a.cfg.downloads = false;
    a.dl_apply(vec![dl("report.pdf", MIB, MIB)], vec!["C:\\x\\a.zip".into()]);
    assert!(a.dls.is_empty());
    assert!(a.toast.is_none());
    assert_eq!(a.dl_speed(), None);
}

/// The pointer entering the notch opens Ledge once per new download, not on every hover.
#[test]
fn first_hover_after_a_new_download_opens_ledge() {
    let mut a = test_app(1.0);
    let ledge = a.order.iter().position(|&s| s == SlideId::Ledge).expect("Ledge is on");
    assert!(!a.dl_on_hover(), "no download: nothing");
    a.dl_apply(vec![dl("report.pdf", MIB, MIB)], Vec::new());
    assert!(a.dl_on_hover());
    assert_eq!(a.cur(), ledge);
    a.show(0);
    assert!(!a.dl_on_hover(), "already seen");
    a.dl_apply(vec![dl("report.pdf", 2 * MIB, MIB)], Vec::new());
    assert!(!a.dl_on_hover(), "the same download growing is not new");
    a.dl_apply(vec![dl("report.pdf", 2 * MIB, MIB), dl("setup.exe", MIB, MIB)], Vec::new());
    assert!(a.dl_on_hover(), "a second download is new");
}

/// Ledge lists the running downloads; a click on one selects its file in Explorer.
#[test]
fn ledge_rows_show_the_download_in_its_folder() {
    let mut a = test_app(1.0);
    a.dl_apply(vec![dl("report.pdf", MIB, MIB), dl("setup.exe", MIB, MIB)], Vec::new());
    open_slide(&mut a, SlideId::Ledge);
    let _ = sys::opened();
    let (x, y) = downloads::ledge_row(1);
    assert!(a.dl_ledge_click(x + 40.0, y + downloads::LEDGE_ROW_H / 2.0));
    assert_eq!(sys::opened(), vec![format!("select:{}", a.dls[1].path)]);
    assert!(!a.dl_ledge_click(x + 40.0, downloads::ledge_row(2).1 + 10.0), "below the last row");
}

/// Settings > HUD & alerts has "Download progress", on by default; turning it off clears the running downloads.
#[test]
fn download_row_in_alerts() {
    let mut a = sw_shot("settingswin-test-downloads", page(ALERTS));
    assert!(settingswin::rows_on(&a, ALERTS).iter().any(|r| r.0 == opts::Rid::Downloads && r.1 == "Download progress"));
    assert!(a.opt_on(opts::Rid::Downloads), "on by default");
    a.dl_apply(vec![dl("movie.mkv", 800_000_000, 4_100_000)], Vec::new());
    sw_press(&mut a, settingswin::Hit::Press(opts::Rid::Downloads));
    assert!(!a.cfg.downloads);
    assert!(a.dls.is_empty(), "nothing left in the notch or on Ledge");
}

#[test]
fn snap_downloads() {
    let _lang = i18n::restore_on_drop();
    for (lang, pre) in [(i18n::EN, ""), (i18n::ID, "id-")] {
        i18n::set(lang);
        let set = move |a: &mut App| {
            a.cfg.lang = lang;
            a.cfg.prayer_on = false;
        };
        shot(&format!("{pre}download-toast"), 1.0, |a| {
            set(a);
            show_toast(a, ToastKind::Downloaded { path: "C:\\Users\\me\\Downloads\\Quarterly report 2026 final version.pdf".into() });
        });
        shot(&format!("{pre}download-ledge"), 1.0, |a| {
            set(a);
            a.dl_apply(vec![dl("report.pdf", 23 * MIB + 400 * 1024, 4 * MIB + 100 * 1024), dl("ubuntu-26.04-desktop-amd64.iso", 1900 * MIB, 11 * MIB)], Vec::new());
            open_slide(a, SlideId::Ledge);
        });
        shot(&format!("{pre}download-ledge-many"), 1.0, |a| {
            set(a);
            a.dl_apply((0..5).map(|i| dl(&format!("photo-{i}.jpg"), (i + 1) * MIB, 300 * 1024)).collect(), Vec::new());
            open_slide(a, SlideId::Ledge);
        });
    }
    shot("download-idle", 1.0, |a| {
        a.cfg.prayer_on = false;
        a.cfg.weather_on = false;
        a.dl_apply(vec![dl("report.pdf", 23 * MIB, 4 * MIB + 100 * 1024)], Vec::new());
    });
    shot("download-idle", 1.5, |a| {
        a.cfg.prayer_on = false;
        a.cfg.weather_on = false;
        a.dl_apply(vec![dl("report.pdf", 23 * MIB, 4 * MIB + 100 * 1024)], Vec::new());
    });
    shot("download-playing", 1.0, |a| {
        a.cfg.prayer_on = false;
        a.media.playing = true;
        a.media.title = "Almost Easy".into();
        a.dl_apply(vec![dl("report.pdf", 23 * MIB, 12 * MIB)], Vec::new());
    });
}

// ---------------------------------------------------------------- prayer list, Ramadan, adhan

/// Subuh 04:11 (Imsak 04:01), Terbit 05:25, Dzuhur 11:40, Ashar 14:52, Maghrib 17:49, Isya 18:59.
fn prayer_day(a: &mut App) {
    a.cfg.prayer_on = true;
    a.prayer = Some((0, [251, 700, 892, 1069, 1139]));
    a.prayer_sun = 325;
}

/// The Prayer slide is in the carousel only while prayer times are on, and the slide hotkey numbers follow.
#[test]
fn prayer_slide_follows_the_prayer_times_setting() {
    // weather off: with it on, the page would fetch the weather over the network
    let mut a = sw_shot("settingswin-test-prayer", |a| {
        a.cfg.weather_on = false;
        a.sw_show_page(WEATHER);
    });
    assert!(a.order.contains(&SlideId::Prayer), "on by default");
    sw_press(&mut a, settingswin::Hit::Press(opts::Rid::Prayer));
    assert!(!a.cfg.prayer_on);
    assert!(!a.order.contains(&SlideId::Prayer), "gone with prayer times off");
    let p = a.cfg.slides.iter().position(|&(s, _)| s == SlideId::Prayer).unwrap();
    assert_eq!(hotkeys::number(&a.slide_cfg(), p), None, "and no hotkey number");
    sw_press(&mut a, settingswin::Hit::Press(opts::Rid::Prayer));
    assert!(a.order.contains(&SlideId::Prayer), "back");
}

/// In Ramadan, Imsak gets a toast (no adhan) and Maghrib is "Iftar"; the adhan plays for prayers only, once.
#[test]
fn ramadan_toasts_and_the_adhan() {
    let mut a = test_app(1.0);
    prayer_day(&mut a);
    a.cfg.ramadan = true;
    a.cfg.adhan = adhan::SYSTEM;
    let _ = adhan::played();
    assert!(a.prayer_fire(241));
    assert!(matches!(a.toast.as_ref().map(|t| &t.kind), Some(ToastKind::Prayer { idx: 5, at: 241 })), "Imsak toast");
    assert!(adhan::played().is_empty(), "Imsak is not a prayer: no adhan");
    a.toast = None;
    assert!(a.prayer_fire(1069));
    assert_eq!(prayer::toast_text(3, a.cfg.ramadan).0, "Iftar");
    assert_eq!(adhan::played(), vec!["system".to_string()]);
    a.toast = None;
    assert!(!a.prayer_fire(1069), "once per time");
}

/// Outside Ramadan nothing changes: no Imsak toast or countdown, and Maghrib keeps its name.
#[test]
fn outside_ramadan_nothing_changes() {
    let mut a = test_app(1.0);
    prayer_day(&mut a);
    assert!(!a.prayer_fire(241), "no Imsak toast");
    let mut g = Gfx::new(1.0);
    {
        let _now = prayer::fake_now(241 - 12);
        assert_eq!(a.upcoming(), None, "no Imsak countdown");
        a.cfg.ramadan = true;
        assert_eq!(a.countdown_text(&mut g).map(|(l, _)| l).as_deref(), Some("Imsak 12m"));
        a.cfg.ramadan = false;
    }
    let _now = prayer::fake_now(1069 - 5);
    assert_eq!(a.countdown_text(&mut g).map(|(l, _)| l).as_deref(), Some("Maghrib 5m"));
    a.cfg.ramadan = true;
    assert_eq!(a.countdown_text(&mut g).map(|(l, _)| l).as_deref(), Some("Iftar 5m"));
}

/// No sound at all unless the user turned the adhan on.
#[test]
fn no_adhan_unless_turned_on() {
    let mut a = test_app(1.0);
    prayer_day(&mut a);
    assert_eq!(a.cfg.adhan, adhan::OFF, "off by default");
    let _ = adhan::played();
    assert!(a.prayer_fire(892), "the toast still comes");
    assert!(adhan::played().is_empty());
    assert!(!a.adhan_playing());
}

/// A picked file plays when a prayer starts; the toast stays longer and its Stop button stops it.
#[test]
fn adhan_file_plays_and_stops_from_the_toast() {
    let f = std::env::temp_dir().join(format!("hesewake-adhan-app-{}.mp3", std::process::id()));
    std::fs::write(&f, b"x").unwrap();
    let mut a = test_app(1.0);
    prayer_day(&mut a);
    a.adhan_picked(Some(f.to_string_lossy().into_owned()));
    assert_eq!(a.cfg.adhan, adhan::FILE);
    let _ = adhan::played();
    assert!(a.prayer_fire(892));
    assert_eq!(adhan::played(), vec![format!("file:{}", f.to_string_lossy())]);
    assert!(a.adhan_playing());
    assert!(a.toast.as_ref().unwrap().dur >= 15.0, "the toast stays up while it plays");
    assert!(a.toast_has_button(), "hovering the toast does not cancel it");
    a.toast.as_mut().unwrap().t0 = Instant::now() - Duration::from_secs(1);
    let (bx, by, bw, bh) = prayer::toast_stop_rect(toast::TOAST_CHARGE.0, toast::TOAST_CHARGE.1);
    assert!(a.toast_click(bx + bw / 2.0, by + bh / 2.0));
    assert_eq!(adhan::played(), vec!["stop".to_string()]);
    assert!(!a.adhan_playing());
    assert!(a.toast.is_none());
    let _ = std::fs::remove_file(&f);
}

/// The Prayer slide's Stop button while the adhan plays.
#[test]
fn adhan_stops_from_the_prayer_slide() {
    let mut a = test_app(1.0);
    prayer_day(&mut a);
    a.adhan_until = Some(Instant::now() + Duration::from_secs(60));
    let (bx, by, bw, bh) = prayer::slide_stop_rect();
    let _ = adhan::played();
    assert!(a.prayer_click(bx + bw / 2.0, by + bh / 2.0));
    assert!(!a.adhan_playing());
    assert_eq!(adhan::played(), vec!["stop".to_string()]);
    assert!(!a.prayer_click(bx + bw / 2.0, by + bh / 2.0), "nothing to stop");
}

/// Cancelling the file dialog without a file falls back to the system sound; a file keeps "File".
#[test]
fn adhan_file_dialog_answers() {
    let mut a = test_app(1.0);
    a.cfg.adhan = adhan::FILE;
    a.adhan_picked(None);
    assert_eq!(a.cfg.adhan, adhan::SYSTEM, "cancelled with no file");
    a.adhan_picked(Some("C:\\Music\\adzan.mp3".into()));
    assert_eq!((a.cfg.adhan, a.cfg.adhan_file.as_str()), (adhan::FILE, "C:\\Music\\adzan.mp3"));
    a.adhan_picked(None);
    assert_eq!((a.cfg.adhan, a.cfg.adhan_file.as_str()), (adhan::FILE, "C:\\Music\\adzan.mp3"), "cancelling a change keeps the file");
}

#[test]
fn snap_prayer_slide() {
    let _lang = i18n::restore_on_drop();
    let _now = prayer::fake_now(860); // 14:20: Ashar (14:52) is next
    for (lang, pre) in [(i18n::EN, ""), (i18n::ID, "id-")] {
        i18n::set(lang);
        let set = move |a: &mut App| {
            a.cfg.lang = lang;
            prayer_day(a);
        };
        shot(&format!("{pre}prayer-slide"), 1.0, |a| {
            set(a);
            open_slide(a, SlideId::Prayer);
        });
        shot(&format!("{pre}prayer-slide-ramadan"), 1.0, |a| {
            set(a);
            a.cfg.ramadan = true;
            open_slide(a, SlideId::Prayer);
        });
        shot(&format!("{pre}prayer-toast-imsak"), 1.0, |a| {
            set(a);
            a.cfg.ramadan = true;
            show_toast(a, ToastKind::Prayer { idx: prayer::IMSAK as u8, at: 241 });
        });
        shot(&format!("{pre}prayer-toast-iftar"), 1.0, |a| {
            set(a);
            a.cfg.ramadan = true;
            show_toast(a, ToastKind::Prayer { idx: 3, at: 1069 });
        });
        shot(&format!("{pre}prayer-toast-adhan"), 1.0, |a| {
            set(a);
            a.adhan_until = Some(Instant::now() + Duration::from_secs(60));
            show_toast(a, ToastKind::Prayer { idx: 2, at: 892 });
        });
        // the Weather & prayer page scrolled down to the prayer rows, with an adhan file picked
        let mut a = sw_shot(&format!("{pre}prayer-settingswin-top"), |a| {
            set(a);
            a.cfg.adhan = adhan::FILE;
            a.cfg.adhan_file = "C:\\Users\\me\\Music\\Adzan Makkah.mp3".into();
            a.sw_show_page(WEATHER);
        });
        settingswin::scroll_to_end(&mut a);
        settingswin::render(&mut a);
        assert!(settingswin::cut(&a).is_empty(), "{pre}: cut {:?}", settingswin::cut(&a));
        if let (Some(dir), Some(pm)) = (std::env::var_os("SNAPSHOT_DIR"), settingswin::canvas(&a)) {
            pm.save_png(std::path::Path::new(&dir).join(format!("{pre}prayer-settingswin@100.png"))).expect("save png");
        }
    }
    shot("prayer-slide", 1.5, |a| {
        prayer_day(a);
        a.cfg.ramadan = true;
        open_slide(a, SlideId::Prayer);
    });
    shot("prayer-slide-five", 1.0, |a| {
        prayer_day(a);
        a.cfg.imsak_terbit = false;
        open_slide(a, SlideId::Prayer);
    });
    shot("prayer-slide-adhan", 1.0, |a| {
        prayer_day(a);
        a.adhan_until = Some(Instant::now() + Duration::from_secs(60));
        open_slide(a, SlideId::Prayer);
    });
    {
        let _imsak = prayer::fake_now(241 - 12);
        shot("prayer-idle-imsak", 1.0, |a| {
            prayer_day(a);
            a.cfg.ramadan = true;
            a.cfg.weather_on = false;
        });
    }
    let _iftar = prayer::fake_now(1069 - 12);
    shot("prayer-idle-iftar", 1.0, |a| {
        prayer_day(a);
        a.cfg.ramadan = true;
        a.cfg.weather_on = false;
    });
}

/// The Music slide no longer has the big clock, weekday and date block, so the controls use the full width.
#[test]
fn music_slide_has_no_clock_block() {
    assert_eq!(music::MW, RX - music::MX, "text and controls reach the right edge");
    // the small clock on the top row (not drawn over a lyric line)
    shot("music-small-clock", 1.0, |a| {
        a.media.title = "Song".into();
        open_slide(a, SlideId::Music);
    });
    shot("music-no-clock", 1.0, |a| {
        a.media.title = "Song".into();
        a.media.artist = "Artist".into();
        open_slide(a, SlideId::Music);
    });
}

/// The pin keeps the lyrics view open when the pointer leaves, but only while the lyrics view is on and not over a
/// fullscreen app; the pin button toggles it, and leaving the lyrics view lets go of it.
#[test]
fn pinned_lyrics_view_stays_open() {
    let mut a = test_app(1.0);
    a.media.title = "Song".into();
    a.lyrics = lyrics::Lyrics::Synced(lyrics::parse_lrc("[00:01.00]First line
[00:05.00]Second line"), lyrics::Source::Lrclib);
    open_slide(&mut a, SlideId::Music);
    a.hover = false;
    a.lyric_mode = true;
    assert!(!a.expanded(), "the pointer is away and nothing is pinned");
    assert!(a.lyric_click(lyricview::X_PIN, lyricview::Y_PIN), "the pin button is handled");
    assert!(a.pinned && a.expanded(), "pinned: stays open without the pointer");
    a.busy = true;
    assert!(!a.expanded(), "over a fullscreen app the notch shrinks anyway");
    a.busy = false;
    shot("lyrics-pinned", 1.0, |b| {
        b.media.title = "Song".into();
        b.media.artist = "Artist".into();
        b.lyrics = lyrics::Lyrics::Synced(lyrics::parse_lrc("[00:01.00]First line
[00:05.00]Second line
[00:09.00]Third line"), lyrics::Source::Lrclib);
        b.lyric_mode = true;
        b.pinned = true;
        open_slide(b, SlideId::Music);
    });
    a.lyric_toggle_mode();
    assert!(!a.lyric_mode && !a.pinned && !a.expanded(), "leaving the lyrics view unpins");
    a.lyric_toggle_mode();
    assert!(!a.pinned, "it does not come back by itself");
    assert!(a.lyric_click(lyricview::X_PIN, lyricview::Y_PIN) && a.pinned);
    assert!(a.lyric_click(lyricview::X_PIN, lyricview::Y_PIN) && !a.pinned, "a second click unpins");
}

/// Over a fullscreen or maximized window the notch steps aside when the pointer comes to it (no setting), so that window's
/// tabs and buttons under it can be reached.
#[test]
fn notch_dodges_the_pointer_over_fullscreen_and_maximized_windows() {
    let mut a = test_app(1.0);
    // an ordinary window: the pointer opens the notch as always
    a.fg = 0;
    assert!(a.pointer_step(CX, 5.0));
    assert!(a.hover && !a.dodging);
    assert!(a.pointer_step(CX, 600.0));
    assert!(!a.hover);

    // fullscreen: thin already; the pointer at it does not expand it
    a.fg = 2;
    a.busy = true;
    a.pointer_step(CX, 8.0);
    assert!(a.dodging && !a.hover && !a.expanded() && a.thin(), "near the thin line it stays minimal");
    a.pointer_step(CX, 300.0);
    assert!(!a.dodging, "the pointer left");
    // aiming right at the thin line opens the slide; it stays while the pointer is in the open notch and closes after
    a.pointer_step(CX, 2.0);
    assert!(a.hover && a.expanded() && !a.dodging, "the thin line opens the notch");
    a.pointer_step(CX + 100.0, 120.0);
    assert!(a.hover, "inside the open notch");
    a.pointer_step(CX, 500.0);
    assert!(!a.hover && !a.dodging, "left the open notch");
    // not at the thin line's width: beside it nothing opens
    a.pointer_step(CX + THIN.0 / 2.0 + 40.0, 2.0);
    assert!(!a.hover);
    a.pointer_step(CX, 600.0);

    // maximized (the usual way of working): the normal notch turns thin while the pointer is near it, so tabs are reachable
    a.fg = 1;
    a.busy = false;
    a.pointer_step(CX, 10.0);
    assert!(a.dodging && !a.hover && a.thin() && !a.expanded());
    // ... and aiming at the thin line it became opens the slide
    a.pointer_step(CX, 1.0);
    assert!(a.hover && !a.dodging);
    a.pointer_step(CX, 600.0);
    assert!(!a.hover);
    a.pointer_step(CX, 10.0);
    assert!(a.dodging);
    // it does not flicker at the edge of the area while it shrinks
    let edge = a.dodge_zone.0 / 2.0 - 1.0;
    a.w = 10.0;
    a.pointer_step(CX + edge, 10.0);
    assert!(a.dodging);
    a.pointer_step(CX + edge + 40.0, 10.0);
    assert!(!a.dodging);
    a.pointer_step(CX, 600.0);

    // thin because of a busy window (an Adobe app) over a window that is not maximized: the thin line stays minimal too
    a.fg = 0;
    a.busy = true;
    a.pointer_step(CX, 8.0);
    assert!(a.dodging && !a.hover && !a.expanded());
    a.pointer_step(CX, 300.0);
    assert!(!a.dodging);
    a.busy = false;

    // a peek (hotkey, notification) is not undone by dodging
    a.fg = 1;
    a.peek_until = Some(Instant::now() + Duration::from_secs(5));
    a.pointer_step(CX, 5.0);
    assert!(a.expanded() && !a.dodging);
}

// ---------------------------------------------------------------- Settings window

/// Settings window pages, in sidebar order.
const GENERAL: usize = 0;
const LOOK: usize = 1;
const SLIDES: usize = 2;
const SCREENS: usize = 3;
const MUSIC: usize = 4;
const NOTIFS: usize = 5;
const ALERTS: usize = 6;
const WEATHER: usize = 7;
const CALENDAR: usize = 8;

/// Draw the Settings window (setup picks the page) and save it as `<name>@100.png` when asked.
fn sw_shot(name: &str, setup: impl FnOnce(&mut App)) -> App {
    let mut a = test_app(1.0);
    setup(&mut a);
    settingswin::render(&mut a);
    let pm = settingswin::canvas(&a).expect("canvas");
    assert_eq!((pm.width(), pm.height()), (820, 560), "{name}");
    if let Some(dir) = std::env::var_os("SNAPSHOT_DIR") {
        std::fs::create_dir_all(&dir).expect("create snapshot folder");
        pm.save_png(std::path::Path::new(&dir).join(format!("{name}@100.png"))).expect("save png");
    }
    a
}

fn page(i: usize) -> impl FnOnce(&mut App) {
    move |a: &mut App| a.sw_show_page(i)
}

fn indonesian(a: &mut App) {
    a.cfg.lang = i18n::ID;
    i18n::set(i18n::ID);
}

/// Click on `hit` in the last drawn frame (it must be there), the way the window does.
fn sw_press(a: &mut App, hit: settingswin::Hit) {
    let (x, y) = settingswin::hit_center(a, hit).unwrap_or_else(|| panic!("{hit:?} is not on the page"));
    assert_eq!(a.sw_hit(x, y), Some(hit), "the click at the centre of {hit:?} lands on it");
    a.sw_click(hit);
    settingswin::render(a);
}

#[test]
fn snap_settings_window() {
    for (i, sec) in settingswin::SECS.iter().enumerate() {
        let a = sw_shot(&format!("settingswin-{i}-{sec:?}").to_lowercase(), page(i));
        assert!(settingswin::hit_center(&a, settingswin::Hit::Nav(i)).is_some(), "{sec:?}: sidebar item");
        assert!(settingswin::hit_center(&a, settingswin::Hit::Close).is_some());
    }
    let _lang = i18n::restore_on_drop();
    for (i, sec) in settingswin::SECS.iter().enumerate() {
        sw_shot(&format!("id-settingswin-{i}-{sec:?}").to_lowercase(), |a| {
            indonesian(a);
            a.sw_show_page(i);
        });
    }
}

/// Every setting has a row (toggle, choice, stepper or button) on one of the window's pages.
#[test]
fn every_setting_has_a_row() {
    let a = test_app(1.0);
    let rows: Vec<opts::Rid> = (0..settingswin::SECS.len()).flat_map(|i| settingswin::rows_on(&a, i)).map(|r| r.0).collect();
    for r in opts::Rid::ALL {
        // the dictionary row only shows while there is something to do with it (get it, or delete a downloaded one)
        if r == opts::Rid::Dictionary && dict::removable().is_none() && romaji::available() {
            continue;
        }
        // the adhan file row only shows with the adhan set to "File" (see adhan_file_row_follows_the_choice)
        if r == opts::Rid::AdhanFile {
            continue;
        }
        // the Wibu image and dim rows only show with Wibu mode on (see wibu_rows_follow_the_toggle)
        if matches!(r, opts::Rid::WibuFile | opts::Rid::WibuDim) {
            continue;
        }
        assert!(rows.contains(&r), "{r:?} has no row in the Settings window");
    }
    let mut seen = std::collections::HashSet::new();
    assert!(rows.iter().all(|r| seen.insert(*r)), "a setting shows on two rows");
}

/// No label, description, slide name or choice is cut, on any page, in either language: also with the longest city,
/// every calendar state and the slide hotkeys off.
#[test]
fn settings_window_text_fits() {
    let _lang = i18n::restore_on_drop();
    let longest = (0..weather::CITIES.len()).max_by_key(|&i| weather::CITIES[i].0.len()).unwrap();
    let states: [(&str, fn(&mut App)); 15] = [
        ("defaults", |_| {}),
        ("longest city", |a| a.cfg.weather_city = (0..weather::CITIES.len()).max_by_key(|&i| weather::CITIES[i].0.len()).unwrap()),
        ("hotkeys off", |a| a.cfg.slide_hotkeys = false),
        ("calendar: nothing on the clipboard", |a| a.cal_paste_err = Some(Instant::now())),
        ("calendar: loading", |a| {
            a.cal_link = Some("https://x.com/a.ics".into());
            a.cal_status = calendar::CalStatus::Loading;
        }),
        ("calendar: ready", with_meetings),
        ("calendar: failed", |a| {
            a.cal_link = Some("https://x.com/a.ics".into());
            a.cal_status = calendar::CalStatus::Failed;
        }),
        ("calendar: press again to remove", |a| {
            with_meetings(a);
            a.cal_confirm = Some(Instant::now());
        }),
        ("wibu: on, no file", |a| a.cfg.wibu = true),
        ("wibu: on, unreadable", |a| {
            a.cfg.wibu = true;
            a.cfg.wibu_file = r"C:/x.png".into();
            a.wibu.failed = true;
        }),
        ("adhan: file, none picked", |a| a.cfg.adhan = adhan::FILE),
        ("adhan: file picked", |a| {
            a.cfg.adhan = adhan::FILE;
            a.cfg.adhan_file = r"C:\Users\me\Music\Adzan Makkah.mp3".into();
        }),
        ("update: checking", |a| a.update_busy = true),
        ("update: available", |a| a.update = Some(release_with_installer("10.20.30"))),
        ("update: downloading", |a| show_toast(a, ToastKind::Update(update::Note::Downloading(63)))),
    ];
    assert!(longest > 0);
    for lang in 0..i18n::LANGS.len() {
        i18n::set(lang);
        for (name, set) in states {
            for i in 0..settingswin::SECS.len() {
                let mut a = test_app(1.0);
                a.cfg.lang = lang;
                set(&mut a);
                a.sw_show_page(i);
                settingswin::render(&mut a);
                assert!(settingswin::cut(&a).is_empty(), "lang {lang}, {name}, page {i}: cut {:?}", settingswin::cut(&a));
            }
        }
    }
}

/// Toggles and choices change the setting right away (and the notch with it), and a second press puts it back.
#[test]
fn settings_window_changes_apply_right_away() {
    use opts::Rid;
    use settingswin::Hit;
    let mut a = sw_shot("settingswin-test-look", page(LOOK));
    sw_press(&mut a, Hit::Press(Rid::Minimal));
    assert!(a.minimal && a.cfg.minimal, "minimal notch on");
    assert_eq!(anim::target(&a), THIN, "the idle notch is a thin line now");
    sw_press(&mut a, Hit::Press(Rid::Minimal));
    assert!(!a.minimal);
    sw_press(&mut a, Hit::Pick(Rid::Accent, 3));
    assert_eq!(a.cfg.accent, 3);
    assert_eq!(a.gfx.as_ref().unwrap().acc.main, accent::get(3).main, "the notch was redrawn in the new accent");
    sw_press(&mut a, Hit::Pick(Rid::IdleDisplay, 2));
    assert_eq!(a.cfg.idle_display, 2);
    assert!(a.idle_phase() == IdlePhase::Eye, "eyes right away");
    assert!(settingswin::hit_center(&a, Hit::Pick(Rid::NotchSize, 5)).is_some(), "200%");
    sw_press(&mut a, Hit::Press(Rid::Glow));
    assert!(!a.cfg.glow, "the glow was on by default");

    let mut a = sw_shot("settingswin-test-screens", page(SCREENS));
    sw_press(&mut a, Hit::Press(Rid::ThinMaximized));
    assert!(a.cfg.busy_on_maximized);
    assert!(settingswin::hit_center(&a, Hit::Step(Rid::Monitor, true)).is_some());

    let mut a = sw_shot("settingswin-test-general", page(GENERAL));
    sw_press(&mut a, Hit::Press(Rid::SlideHotkeys));
    assert!(!a.cfg.slide_hotkeys);
    sw_press(&mut a, Hit::Press(Rid::UpdateCheck));
    assert!(!a.cfg.update_check, "update notice was on by default");
    assert!(settingswin::hit_center(&a, Hit::Press(Rid::Autostart)).is_some());

    let mut a = sw_shot("settingswin-test-music", page(MUSIC));
    sw_press(&mut a, Hit::Press(Rid::NotchSong));
    assert!(!a.cfg.notch_song, "the song in the notch was on by default");
    sw_press(&mut a, Hit::Step(Rid::LyricTiming, true));
    assert_eq!(a.cfg.lyric_lead_ms, settings::Settings::default().lyric_lead_ms + settings::LEAD_STEP);
    sw_press(&mut a, Hit::Press(Rid::Romaji));
    assert!(a.cfg.romaji_lyrics);

    let mut a = sw_shot("settingswin-test-alerts", page(ALERTS));
    for (r, get) in [
        (Rid::HudVolume, (|a: &App| a.cfg.hud_volume) as fn(&App) -> bool),
        (Rid::HudBrightness, |a| a.cfg.hud_brightness),
        (Rid::LockKeys, |a| a.cfg.lock_toast),
        (Rid::PrivacyDot, |a| a.cfg.privacy_dot),
        (Rid::MicMute, |a| a.cfg.mic_hotkey),
    ] {
        let was = get(&a);
        sw_press(&mut a, Hit::Press(r));
        assert_eq!(get(&a), !was, "{r:?}");
    }

    // weather off first: with it on, a new city would fetch the weather over the network
    let mut a = sw_shot("settingswin-test-weather", |a| {
        a.cfg.weather_on = false;
        a.sw_show_page(WEATHER);
    });
    sw_press(&mut a, Hit::Step(Rid::City, true));
    assert_eq!(a.cfg.weather_city, 1);
    sw_press(&mut a, Hit::Step(Rid::City, false));
    assert_eq!(a.cfg.weather_city, 0);
    sw_press(&mut a, Hit::Press(Rid::Prayer));
    assert!(!a.cfg.prayer_on);
    assert!(settingswin::hit_center(&a, Hit::Press(Rid::Weather)).is_some());
}

/// A long city name widens the stepper to the left; its "-" button still takes the click.
#[test]
fn long_city_stepper_still_clickable() {
    use settingswin::Hit;
    let i = weather::CITIES.iter().position(|c| c.0 == "Bandar Lampung").unwrap();
    let mut a = sw_shot("settingswin-city-longest", |a| {
        a.cfg.weather_on = false;
        a.cfg.weather_city = i;
        a.sw_show_page(WEATHER);
    });
    sw_press(&mut a, Hit::Step(opts::Rid::City, false));
    assert_eq!(a.cfg.weather_city, i - 1);
}

/// The Language choice switches the whole UI right away, and back.
#[test]
fn language_choice_switches_the_ui() {
    use settingswin::Hit;
    let _lang = i18n::restore_on_drop();
    let mut a = sw_shot("settingswin-test-language", page(GENERAL));
    sw_press(&mut a, Hit::Pick(opts::Rid::Language, i18n::ID));
    assert_eq!(a.cfg.lang, i18n::ID);
    assert_eq!(i18n::current(), i18n::ID, "applied right away");
    assert!(settingswin::rows_on(&a, GENERAL).iter().any(|r| r.1 == "Bahasa"));
    assert!(settingswin::rows_on(&a, WEATHER).iter().any(|r| r.1 == "Kota"));
    assert_eq!(SlideId::Todo.label(), "Tugas");
    assert_eq!(clock::day_short(1), "Sen");
    assert_eq!(timer::fmt_preset(90 * 60), "1 j 30 mnt");
    sw_press(&mut a, Hit::Pick(opts::Rid::Language, i18n::EN));
    assert_eq!(a.cfg.lang, i18n::EN);
    assert!(settingswin::rows_on(&a, WEATHER).iter().any(|r| r.1 == "City"));
    assert_eq!(clock::day_short(1), "Mon");
}

/// The Calendar button pastes the link from the clipboard; pressed twice it removes it.
#[test]
fn calendar_button_pastes_and_removes() {
    use settingswin::Hit;
    let mut a = sw_shot("settingswin-test-calendar", page(CALENDAR));
    calendar::TEST_CLIPBOARD.with(|c| *c.borrow_mut() = Some("https://calendar.google.com/x/basic.ics".into()));
    sw_press(&mut a, Hit::Press(opts::Rid::Calendar));
    assert_eq!(a.cal_link.as_deref(), Some("https://calendar.google.com/x/basic.ics"), "Paste took the link from the clipboard");
    sw_press(&mut a, Hit::Press(opts::Rid::Calendar));
    assert!(a.cal_link.is_some(), "the first press only asks to press again");
    sw_press(&mut a, Hit::Press(opts::Rid::Calendar));
    assert!(a.cal_link.is_none(), "removed");
}

/// The Slides page lists all ten slides; it scrolls to the last one, whose toggle and arrows work.
#[test]
fn slides_page_scrolls_to_the_last_slide() {
    use settingswin::Hit;
    let mut a = sw_shot("settingswin-test-slides", page(SLIDES));
    let n = a.cfg.slides.len();
    assert_eq!(n, SlideId::USER.len(), "every slide is listed");
    assert!(settingswin::content_h(&a) > 560.0, "the slide list is taller than the window");
    assert!(settingswin::hit_center(&a, Hit::SlideToggle(n - 1)).is_none(), "the last slide starts below the window");
    assert!(settingswin::hit_center(&a, Hit::SlideMove(0, true)).is_none(), "the first slide can't move up");
    settingswin::scroll_to_end(&mut a);
    settingswin::render(&mut a);
    assert!(settingswin::hit_center(&a, Hit::SlideMove(n - 1, false)).is_none(), "the last slide can't move down");
    // the slide before last (the last one is Prayer, which also follows the prayer times setting)
    let i = n - 2;
    let it = a.cfg.slides[i];
    sw_press(&mut a, Hit::SlideToggle(i));
    assert_eq!(a.cfg.slides[i].1, !it.1);
    assert_eq!(a.order.contains(&it.0), !it.1, "the carousel follows");
    sw_press(&mut a, Hit::SlideMove(i, true));
    assert_eq!(a.cfg.slides[i - 1].0, it.0, "moved up");
}

/// The last enabled slide can't be turned off (the carousel never ends up empty).
#[test]
fn one_slide_always_stays_on() {
    let mut a = test_app(1.0);
    for i in 0..a.cfg.slides.len() {
        a.slide_toggle(i);
    }
    assert_eq!(a.cfg.slides.iter().filter(|s| s.1).count(), 1);
    assert_eq!(a.order.len(), 1);
}

/// The Adhan sound choice: "File" adds the file row (Choose, before a file is picked; the dialog itself only runs in
/// the app), the picked file shows by name (Change), and Off takes the row away again.
#[test]
fn adhan_file_row_follows_the_choice() {
    use opts::Rid;
    use settingswin::Hit;
    let file_row = |a: &App| settingswin::rows_on(a, WEATHER).into_iter().find(|r| r.0 == Rid::AdhanFile);
    let mut a = sw_shot("settingswin-test-adhan", |a| {
        a.cfg.weather_on = false;
        a.sw_show_page(WEATHER);
    });
    settingswin::scroll_to_end(&mut a);
    settingswin::render(&mut a);
    assert!(file_row(&a).is_none(), "off by default: no file row");
    sw_press(&mut a, Hit::Pick(Rid::Adhan, adhan::FILE as usize));
    assert_eq!(a.cfg.adhan, adhan::FILE);
    assert!(file_row(&a).is_some(), "the file row is there");
    a.adhan_picked(Some(r"C:\Users\me\Music\Adzan Makkah.mp3".into()));
    assert_eq!(settingswin::row_sub(&a, WEATHER, Rid::AdhanFile).as_deref(), Some("Adzan Makkah.mp3"), "the file's name, not its folder");
    settingswin::scroll_to_end(&mut a);
    settingswin::render(&mut a);
    assert!(settingswin::hit_center(&a, Hit::Press(Rid::AdhanFile)).is_some(), "Change");
    sw_press(&mut a, Hit::Pick(Rid::Adhan, adhan::OFF as usize));
    assert_eq!(a.cfg.adhan, adhan::OFF);
    assert!(file_row(&a).is_none());
}

/// About > Updates: checks on request (like the menu item), installs or downloads the release found, and has no
/// button while a check or a download runs.
#[test]
fn about_page_updates() {
    use settingswin::Hit;
    let about = settingswin::SECS.len() - 1;
    let mut a = sw_shot("settingswin-about-updates", page(about));
    let _ = update::fetches();
    sw_press(&mut a, Hit::Update);
    assert_eq!(update::fetches(), vec![true], "a manual check: it always answers with a toast");
    assert!(a.update_busy);
    assert!(settingswin::hit_center(&a, Hit::Update).is_none(), "no second check while one runs");
    a.on_update(true, Some(release("0.0.1")));
    assert!(update_note(&a) == Some(update::Note::UpToDate), "the answer is the usual toast");

    // a newer release with an installer: the button installs it (the download itself is `update_install`, covered by
    // update_install_flow; starting one here would leave its busy flag set for that test), and has no button while
    // the download runs
    let r = release_with_installer("99.0.0");
    let mut a = sw_shot("settingswin-about-update-available", |a| {
        a.update = Some(r.clone());
        a.sw_show_page(about);
    });
    assert!(settingswin::hit_center(&a, Hit::Update).is_some());
    assert_eq!(a.sw_update_action(), Some(settingswin::UpdateAction::Install(r.clone())));
    show_toast(&mut a, ToastKind::Update(update::Note::Downloading(40)));
    settingswin::render(&mut a);
    assert_eq!(a.sw_update_action(), None);
    assert!(settingswin::hit_center(&a, Hit::Update).is_none(), "no button while downloading");

    // without an installer: Download opens the release page
    let plain = release("99.0.0");
    let mut a = sw_shot("settingswin-about-update-download", |a| {
        a.update = Some(plain.clone());
        a.sw_show_page(about);
    });
    let _ = sys::opened();
    sw_press(&mut a, Hit::Update);
    assert_eq!(sys::opened(), vec![plain.url]);
    assert!(update::installs().is_empty());

    let _lang = i18n::restore_on_drop();
    sw_shot("id-settingswin-about-update-available", |a| {
        indonesian(a);
        a.update = Some(release_with_installer("99.0.0"));
        a.sw_show_page(about);
    });
}

// ---------------------------------------------------------------- extension slides
fn ext_msg(j: serde_json::Value) -> extproto::FromExt {
    match extproto::parse(j.to_string().as_bytes()) {
        extproto::Parsed::Msg(m) => m,
        other => panic!("{other:?}"),
    }
}

/// An extension is on, connected, and has sent `j` (a `slide` or a `detail`); its slide is the one shown.
fn ext_setup(a: &mut App, j: serde_json::Value) {
    a.ext.test_add("example-issues", "Issues", true);
    a.cfg.ext_on.push("example-issues".into());
    a.apply_slide_cfg();
    open_slide(a, SlideId::Ext(0));
    ext_feed(a, j);
}

fn ext_feed(a: &mut App, j: serde_json::Value) {
    a.ext.list[0].connected = true;
    match ext_msg(j) {
        extproto::FromExt::Slide(s) => {
            a.ext.list[0].slide = Some(s);
            a.ext.list[0].detail = None;
        }
        extproto::FromExt::Detail(d) => a.ext.list[0].detail = Some(d),
        other => panic!("{other:?}"),
    }
}

fn ext_showing(j: serde_json::Value) -> App {
    let mut a = test_app(1.0);
    ext_setup(&mut a, j);
    ext_draw(&mut a);
    a
}

fn ext_draw(a: &mut App) {
    let (w, h) = anim::target(a);
    (a.w, a.h) = (w, h);
    a.sp = a.slide as f32;
    render::draw(a);
}

fn ext_click_on(a: &mut App, want: &extslide::ExtHit) -> bool {
    let r = a.ext.list[0].view.hits.borrow().iter().find(|h| &h.4 == want).map(|h| (h.0 + h.2 / 2.0, h.1 + h.3 / 2.0));
    let (x, y) = r.unwrap_or_else(|| panic!("{want:?} was not drawn"));
    a.ext_click(x, y)
}

fn ext_sent(a: &App) -> Vec<serde_json::Value> {
    a.ext.sent.iter().map(|(_, f)| serde_json::from_slice(&f[4..]).unwrap()).collect()
}

fn ext_issues() -> serde_json::Value {
    serde_json::json!({
        "t": "slide", "rev": 1, "title": "Is|sues",
        "tabs": [{"id": "all", "label": "All", "count": 3}, {"id": "todo", "label": "To do"}],
        "tab": "all",
        "actions": [{"id": "refresh", "label": "Refresh"}, {"id": "report", "label": "Report"}],
        "rows": [
            {"id": "128", "text": "#128 Fix crash on startup", "sub": "To do", "mark": true},
            {"id": "127", "text": "#127 Update the installer", "sub": "In progress"},
            {"id": "126", "text": "#126 A very long title that has to be cut with an ellipsis before it runs into the stage name", "sub": "Review"}
        ],
        "foot": "Updated just now"
    })
}

fn ext_ticket() -> serde_json::Value {
    serde_json::json!({
        "t": "detail", "rev": 2, "for": "128", "title": "#128 Fix crash on startup",
        "meta": [{"k": "Project", "v": "Installer"}, {"k": "Stage", "v": "To do"}, {"k": "Due", "v": "2026-11-05"}],
        "body": "The app closes when the settings file is empty. Steps: open the settings file, empty it and start the app.",
        "notes": [{"who": "Dewi", "when": "2026-10-31 14:02", "text": "Reproduced on 0.12.0."}],
        "buttons": [{"id": "open", "label": "Open", "link": "https://tracker.example/issues/128"}, {"id": "copy", "label": "Copy", "copy": "#128 Fix crash on startup"}, {"id": "more", "label": "More"}],
        "foot": "2 attachments"
    })
}

#[test]
fn extension_slides_follow_what_is_on() {
    let mut a = test_app(1.0);
    let before = a.order.clone();
    a.ext.test_add("a-ext", "A", true);
    a.ext.test_add("b-bg", "B", false);
    a.ext.test_add("c-ext", "C", true);
    a.apply_slide_cfg();
    assert_eq!(a.order, before, "nothing on: no extension slides");
    a.cfg.ext_on = vec!["b-bg".into(), "c-ext".into()];
    a.apply_slide_cfg();
    assert_eq!(a.order.len(), before.len() + 1, "a background extension has no slide");
    assert_eq!(a.order.last(), Some(&SlideId::Ext(2)), "the slide is the third in the list, after the built-in ones");
    a.cfg.ext_on.push("a-ext".into());
    a.apply_slide_cfg();
    assert_eq!(&a.order[before.len()..], &[SlideId::Ext(0), SlideId::Ext(2)], "in the order of the list");
    for i in 3..8 {
        a.ext.test_add(&format!("more-{i}"), "M", true);
        a.cfg.ext_on.push(format!("more-{i}"));
    }
    a.apply_slide_cfg();
    assert_eq!(a.order.len() - before.len(), 4, "at most four extension slides");
}

#[test]
fn the_list_page_draws_and_its_hits_work() {
    let mut a = ext_showing(ext_issues());
    assert!(ext_click_on(&mut a, &extslide::ExtHit::Tab("todo".into())));
    assert_eq!(a.ext.list[0].view.tab_sel.as_deref(), Some("todo"), "the chip moves at once");
    assert!(ext_click_on(&mut a, &extslide::ExtHit::Row("127".into())));
    assert!(ext_click_on(&mut a, &extslide::ExtHit::Action(0)));
    assert_eq!(ext_sent(&a), vec![serde_json::json!({"t": "tab", "id": "todo"}), serde_json::json!({"t": "row", "id": "127"}), serde_json::json!({"t": "action", "id": "refresh"})]);
    assert!(a.ext.sent.iter().all(|(id, _)| id == "example-issues"));
    // the extension answers with its own tab: that one counts from then on
    a.ext.apply(vec![ext::Evt::Msg { id: "example-issues".into(), msg: ext_msg(ext_issues()) }], &[], Instant::now());
    assert_eq!(a.ext.list[0].view.tab_sel, None);
}

#[test]
fn the_detail_page_opens_copies_and_goes_back() {
    let mut a = ext_showing(ext_ticket());
    let _ = sys::opened();
    assert!(ext_click_on(&mut a, &extslide::ExtHit::Button(0)));
    assert_eq!(sys::opened(), vec!["https://tracker.example/issues/128".to_string()], "a link opens in the browser");
    assert!(ext_click_on(&mut a, &extslide::ExtHit::Button(1)));
    assert_eq!(a.ext.copied_text.as_deref(), Some("#128 Fix crash on startup"));
    assert!(a.ext.list[0].view.copied.is_some(), "the Copied mark is up");
    assert!(a.ext.sent.is_empty(), "opening and copying are the notch's own, nothing is sent for them");
    assert!(ext_click_on(&mut a, &extslide::ExtHit::Button(2)));
    assert_eq!(ext_sent(&a), vec![serde_json::json!({"t": "action", "id": "more"})], "a button with neither is passed on");
    assert!(ext_click_on(&mut a, &extslide::ExtHit::Back));
    assert!(a.ext.list[0].detail.is_none(), "Back leaves the page at once");
    assert_eq!(ext_sent(&a).last(), Some(&serde_json::json!({"t": "back"})));
}

#[test]
fn a_page_that_says_it_is_not_ready_is_drawn_that_way() {
    let msg = |state: &str| serde_json::json!({"t": "slide", "rev": 1, "state": state, "message": "Something to say", "setup_label": "Set it up"});
    for (state, hit) in [("loading", None), ("empty", None), ("error", Some(extslide::ExtHit::Retry)), ("setup", Some(extslide::ExtHit::Setup))] {
        let mut a = ext_showing(msg(state));
        match hit {
            Some(h) => assert!(ext_click_on(&mut a, &h), "{state}"),
            None => assert!(a.ext.list[0].view.hits.borrow().is_empty(), "{state}: nothing to click"),
        }
    }
    let mut a = ext_showing(msg("error"));
    ext_click_on(&mut a, &extslide::ExtHit::Retry);
    assert_eq!(ext_sent(&a), vec![serde_json::json!({"t": "action", "id": "retry"})]);
    let mut a = ext_showing(msg("setup"));
    ext_click_on(&mut a, &extslide::ExtHit::Setup);
    assert_eq!(ext_sent(&a), vec![serde_json::json!({"t": "action", "id": "setup"})]);
}

#[test]
fn a_page_with_sections_and_a_stepper() {
    let rows = |n: usize, p: &str| (0..n).map(|i| serde_json::json!({"id": format!("{p}{i}"), "text": format!("#{i} Something done"), "sub": "Review"})).collect::<Vec<_>>();
    let mut a = ext_showing(serde_json::json!({"t": "slide", "rev": 3, "title": "Re|port", "back": true,
        "stepper": {"label": "2026-10-31", "prev": true, "next": false},
        "actions": [{"id": "copy", "label": "Copy", "copy": "Worked on 2026-10-31"}],
        "sections": [{"title": "Worked on", "rows": rows(3, "w")}, {"title": "Queue today", "rows": rows(2, "q")}]}));
    assert!(ext_click_on(&mut a, &extslide::ExtHit::Back));
    assert!(ext_click_on(&mut a, &extslide::ExtHit::Step(-1)));
    assert!(!a.ext.list[0].view.hits.borrow().iter().any(|h| h.4 == extslide::ExtHit::Step(1)), "a disabled arrow is not clickable");
    assert_eq!(ext_sent(&a), vec![serde_json::json!({"t": "back"}), serde_json::json!({"t": "step", "dir": -1})]);
    assert!(ext_click_on(&mut a, &extslide::ExtHit::Action(0)));
    assert_eq!(a.ext.copied_text.as_deref(), Some("Worked on 2026-10-31"), "a header action can copy too");
    assert!(a.ext_scrollable() && a.ext_wheel(true) && a.ext.list[0].view.scroll == 1, "7 lines, 3 show: the wheel scrolls the list");
    assert!(a.ext_wheel(false) && !a.ext_wheel(false), "and stops at the top");
}

#[test]
fn a_long_detail_page_scrolls() {
    let mut j = ext_ticket();
    j["body"] = serde_json::json!(("A line of the description that goes on.\n").repeat(12));
    let mut a = ext_showing(j);
    assert!(a.ext_scrollable());
    let first = a.ext.list[0].view.dscroll;
    assert!(a.ext_wheel(true) && a.ext.list[0].view.dscroll == first + 1);
    ext_draw(&mut a);
}

#[test]
fn an_extension_that_is_not_there_is_explained_not_empty() {
    let mut a = ext_showing(ext_issues());
    a.ext.list[0].connected = false;
    a.ext.list[0].problem = Some("file not found".into());
    ext_draw(&mut a);
    assert!(a.ext.list[0].view.hits.borrow().is_empty(), "nothing to click");
    assert!(!a.ext_scrollable());
    assert!(!a.ext_click(300.0, 60.0));
}

#[test]
fn the_dot_of_an_extension_slide_shows_a_marker() {
    let mut a = ext_showing(ext_issues());
    let i = a.order.iter().position(|s| *s == SlideId::Ext(0)).unwrap();
    assert!(!a.ext_dot_badge(i));
    a.ext.apply(vec![ext::Evt::Msg { id: "example-issues".into(), msg: extproto::FromExt::Badge(true) }], &[], Instant::now());
    assert!(a.ext_dot_badge(i) && !a.ext_dot_badge(0));
    ext_draw(&mut a);
}

#[test]
fn an_extension_is_told_when_its_slide_is_looked_at() {
    use serde_json::json;
    let mut a = test_app(1.0);
    ext_setup(&mut a, ext_issues());
    a.ext.list[0].badge = true;
    assert!(a.ext_visible_sync(), "the marker goes");
    assert_eq!(ext_sent(&a), vec![json!({"t": "visible", "on": true})], "the notch opened on its slide");
    assert!(!a.ext.list[0].badge, "opening the slide clears its marker");
    a.ext_visible_sync();
    assert_eq!(ext_sent(&a).len(), 1, "told once");
    // the notch closes
    a.hover = false;
    a.ext_visible_sync();
    assert_eq!(ext_sent(&a).last(), Some(&json!({"t": "visible", "on": false})));
    // a marker that comes while nobody looks stays
    a.ext.list[0].badge = true;
    a.ext_visible_sync();
    assert!(a.ext.list[0].badge);
    assert_eq!(ext_sent(&a).len(), 2);
    // open again, then move to another slide
    a.hover = true;
    a.ext_visible_sync();
    assert_eq!(ext_sent(&a).last(), Some(&json!({"t": "visible", "on": true})));
    a.step(1);
    assert_ne!(a.cur_id(), SlideId::Ext(0));
    a.ext_visible_sync();
    assert_eq!(ext_sent(&a).last(), Some(&json!({"t": "visible", "on": false})));
    assert_eq!(ext_sent(&a).len(), 4);
}

#[test]
fn a_reconnected_extension_hears_that_its_slide_is_open() {
    use serde_json::json;
    let mut a = test_app(1.0);
    ext_setup(&mut a, ext_issues());
    a.ext_visible_sync();
    a.ext.apply(vec![ext::Evt::Gone { id: "example-issues".into(), why: "closed" }], &[], Instant::now());
    a.ext_visible_sync();
    assert_eq!(ext_sent(&a).len(), 1, "nothing goes to an extension that is gone");
    a.ext.apply(vec![ext::Evt::Connected { id: "example-issues".into() }], &[], Instant::now());
    a.ext_visible_sync();
    assert_eq!(ext_sent(&a), vec![json!({"t": "visible", "on": true}), json!({"t": "visible", "on": true})]);
}

#[test]
fn the_panel_and_the_slide_are_one_look() {
    use serde_json::json;
    let mut a = test_app(1.0);
    ext_setup(&mut a, ext_issues());
    a.ext.list[0].manifest.as_mut().unwrap().panel = true;
    a.ext_visible_sync();
    a.ext_open_config(0);
    assert_eq!(a.sw.panel, Some(0));
    a.ext_panel_close();
    assert_eq!(ext_sent(&a), vec![json!({"t": "visible", "on": true})], "the slide was open the whole time");
    a.hover = false;
    a.ext_visible_sync();
    assert_eq!(ext_sent(&a).last(), Some(&json!({"t": "visible", "on": false})));
}

fn ext_tiles(rows: usize) -> serde_json::Value {
    serde_json::json!({
        "t": "slide", "rev": 1, "title": "Mar|ket",
        "tabs": [{"id": "all", "label": "Offers", "count": rows}, {"id": "mine", "label": "Mine"}], "tab": "all",
        "actions": [{"id": "refresh", "label": "Refresh"}],
        "tiles": [{"label": "Best discount", "value": "20%", "sub": "8 offers, 15:40"}, {"label": "Yours", "value": "#3", "tone": "warn"}],
        "rows": (0..rows).map(|i| serde_json::json!({"id": i.to_string(), "text": format!("{}%", 20 - i), "sub": "$99,500 left", "tone": if i == 2 { "warn" } else { "good" }, "bar": 1.0 - i as f64 * 0.1})).collect::<Vec<_>>(),
        "message": "Nobody is selling here right now"
    })
}

#[test]
fn a_page_with_tiles_keeps_its_rows_beside_them() {
    let mut a = ext_showing(ext_tiles(6));
    let rows = |a: &App| a.ext.list[0].view.hits.borrow().iter().filter_map(|h| if let extslide::ExtHit::Row(id) = &h.4 { Some((h.0, h.1 + h.3, id.clone())) } else { None }).collect::<Vec<_>>();
    let r = rows(&a);
    assert_eq!(r.len(), 4);
    assert!(r.iter().all(|r| r.0 > LX + 100.0 && r.1 < EXP_H - 20.0), "right of the tiles, above the dots: {r:?}");
    assert!(ext_click_on(&mut a, &extslide::ExtHit::Row("3".into())));
    assert_eq!(ext_sent(&a).last(), Some(&serde_json::json!({"t": "row", "id": "3"})));
    assert!(a.ext_wheel(true) && a.ext_wheel(true) && !a.ext_wheel(true), "six rows, four fit");
    ext_draw(&mut a);
    assert_eq!(rows(&a).last().unwrap().2, "5");
    assert!(rows(&ext_showing(ext_tiles(0))).is_empty());
}

/// The extension slide in the snapshot folder, for a look by eye.
#[test]
fn snap_extension_slide() {
    for s in SCALES {
        for (name, j) in [("list", ext_issues()), ("detail", ext_ticket())] {
            shot(&format!("ext-{name}"), s, |a| ext_setup(a, j));
        }
    }
    for (name, n) in [("tiles", 6), ("tiles-empty", 0)] {
        shot(&format!("ext-{name}"), 2.0, |a| ext_setup(a, ext_tiles(n)));
    }
    shot("ext-setup", 1.0, |a| ext_setup(a, serde_json::json!({"t": "slide", "rev": 1, "state": "setup", "message": "The tracker is not set up yet", "setup_label": "Open settings"})));
    shot("ext-not-running", 1.0, |a| {
        ext_setup(a, ext_issues());
        a.ext.list[0].connected = false;
        a.ext.list[0].problem = Some("blocked by a policy".into());
    });
}

// ---------------------------------------------------------------- Settings > Extensions
const EXTENSIONS: usize = 10;

/// Three extensions: one running and talking, one off, one whose manifest is no good.
fn ext_page_setup(a: &mut App) {
    a.ext.test_add("example-issues", "Issues", true);
    a.ext.test_add("media-bridge", "Media Bridge", false);
    a.ext.test_add_bad("broken-one", "exe must be an absolute path to an .exe");
    a.cfg.ext_on.push("example-issues".into());
    a.ext.list[0].connected = true;
    a.ext.list[0].status = "Synced 12 issues".into();
    a.apply_slide_cfg();
    a.sw_show_page(EXTENSIONS);
}

#[test]
fn extensions_page_is_between_calendar_and_about() {
    assert_eq!(settingswin::SECS[EXTENSIONS], settingswin::SECS[settingswin::SECS.len() - 2]);
    let a = sw_shot("settingswin-extensions-empty", page(EXTENSIONS));
    assert!(settingswin::hit_center(&a, settingswin::Hit::ExtRoot).is_some() && settingswin::hit_center(&a, settingswin::Hit::ExtScan).is_some(), "the folder and rescan buttons are always there");
    assert!(settingswin::hit_center(&a, settingswin::Hit::ExtOn(0)).is_none(), "nothing installed: nothing to switch");
}

#[test]
fn extensions_page_switches_mutes_and_asks_for_settings() {
    use settingswin::Hit;
    let mut a = sw_shot("settingswin-extensions", ext_page_setup);
    assert!(settingswin::hit_center(&a, Hit::ExtOn(0)).is_some() && settingswin::hit_center(&a, Hit::ExtOn(1)).is_some());
    assert!(settingswin::hit_center(&a, Hit::ExtOn(2)).is_none(), "a manifest that is no good has no switch");
    // the second one runs in the background: switching it on adds no slide
    let slides = a.order.len();
    sw_press(&mut a, Hit::ExtOn(1));
    assert_eq!(a.cfg.ext_on, vec!["example-issues".to_string(), "media-bridge".to_string()]);
    assert_eq!(a.order.len(), slides, "a background extension has no slide");
    sw_press(&mut a, Hit::ExtOn(1));
    assert_eq!(a.cfg.ext_on, vec!["example-issues".to_string()]);
    // the first one has a slide, and it comes and goes with the switch
    sw_press(&mut a, Hit::ExtOn(0));
    assert!(a.cfg.ext_on.is_empty());
    assert_eq!(a.order.len(), slides - 1);
    sw_press(&mut a, Hit::ExtOn(0));
    assert_eq!(a.cfg.ext_on, vec!["example-issues".to_string()]);
    assert_eq!(a.order.len(), slides);
    // toasts
    assert!(a.cfg.ext_mute.is_empty());
    sw_press(&mut a, Hit::ExtMute(0));
    assert_eq!(a.cfg.ext_mute, vec!["example-issues".to_string()]);
    sw_press(&mut a, Hit::ExtMute(0));
    assert!(a.cfg.ext_mute.is_empty());
    // Settings reaches the extension only while it is connected
    sw_press(&mut a, Hit::ExtConfig(0));
    assert_eq!(a.ext.sent.last().map(|(id, f)| (id.as_str(), serde_json::from_slice::<serde_json::Value>(&f[4..]).unwrap())), Some(("example-issues", serde_json::json!({"t": "config"}))));
    assert!(settingswin::hit_center(&a, Hit::ExtConfig(1)).is_none(), "not connected: the button is greyed out");
    assert!(settingswin::hit_center(&a, Hit::ExtRestart(1)).is_none(), "off: nothing to restart");
    assert!(settingswin::hit_center(&a, Hit::ExtRestart(0)).is_some());
}

#[test]
fn extensions_page_opens_folders_and_rescans() {
    use settingswin::Hit;
    let mut a = sw_shot("settingswin-extensions-folders", ext_page_setup);
    let _ = sys::opened();
    sw_press(&mut a, Hit::ExtFolder(0));
    sw_press(&mut a, Hit::ExtRoot);
    let opened = sys::opened();
    assert!(opened[0].ends_with(r"extensions\example-issues") && opened[1].ends_with("extensions"), "{opened:?}");
    // a new extension was installed: rescan finds it, and the old ones keep what the notch knows
    let dir = std::env::temp_dir().join(format!("hesewake-ext-page-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("new-one")).unwrap();
    let exe = format!(r"{}\System32\whoami.exe", std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()));
    std::fs::write(dir.join("new-one").join("extension.json"), serde_json::json!({"id": "new-one", "name": "New", "exe": exe, "proto": 1}).to_string()).unwrap();
    a.ext_rescan_in(&dir);
    assert_eq!(a.ext.list.iter().map(|e| e.folder.as_str()).collect::<Vec<_>>(), vec!["new-one"]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn what_an_extension_is_doing_is_said_in_words() {
    let now = Instant::now();
    let mut a = test_app(1.0);
    a.ext.test_add("a-ext", "A", true);
    a.ext.test_add_bad("b-ext", "no extension.json");
    let say = |a: &App, i: usize, on: bool| extapp::status_text(&a.ext.list[i], on, now);
    assert_eq!(say(&a, 0, false), "Off");
    assert_eq!(say(&a, 0, true), "Starting\u{2026}");
    a.ext.list[0].problem = Some("file not found".into());
    assert_eq!(say(&a, 0, true), "Not running: file not found");
    a.ext.list[0].connected = true;
    assert_eq!(say(&a, 0, true), "Connected");
    a.ext.list[0].status = "3 devices".into();
    assert_eq!(say(&a, 0, true), "3 devices", "its own words win");
    assert_eq!(say(&a, 1, true), "Invalid: no extension.json");
    let _lang = i18n::restore_on_drop();
    a.ext.list[0].status.clear();
    indonesian(&mut a);
    assert_eq!(say(&a, 0, true), "Tersambung");
    assert_eq!(say(&a, 1, true), "Tidak valid: no extension.json");
}

#[test]
fn snap_extensions_page_in_indonesian() {
    let _lang = i18n::restore_on_drop();
    sw_shot("id-settingswin-extensions", |a| {
        indonesian(a);
        ext_page_setup(a);
        a.ext.list[1].problem = Some("file not found".into());
    });
}

// ---------------------------------------------------------------- extension toasts
fn ext_toast_msg(count: u32) -> ext::Evt {
    ext::Evt::Msg { id: "example-issues".into(), msg: extproto::FromExt::Toast { title: "#128 Fix crash on startup".into(), sub: "New \u{b7} To do".into(), count } }
}

#[test]
fn an_extension_toast_shows_and_hovering_it_opens_the_slide() {
    let mut a = test_app(1.0);
    ext_setup(&mut a, ext_issues());
    a.hover = false;
    a.slide = 0;
    let out = a.ext.apply(vec![ext_toast_msg(1)], &[], Instant::now());
    assert!(a.ext_out(out));
    assert!(matches!(a.toast.as_ref().map(|t| &t.kind), Some(ToastKind::Ext { id, count: 1, .. }) if id == "example-issues"));
    assert!(!a.toast_has_button(), "no buttons: hovering is how it is answered");
    a.hover = true;
    assert!(a.toast_update());
    assert!(a.toast.is_none() && a.cur_ext() == Some(0), "the extension's slide is open");
}

#[test]
fn a_muted_extension_makes_no_toast() {
    let mut a = test_app(1.0);
    ext_setup(&mut a, ext_issues());
    a.hover = false;
    let out = a.ext.apply(vec![ext_toast_msg(1)], &["example-issues".to_string()], Instant::now());
    assert!(!a.ext_out(out));
    assert!(a.toast.is_none());
}

#[test]
fn snap_extension_toast() {
    for (name, count) in [("one", 1), ("many", 4)] {
        shot(&format!("ext-toast-{name}"), 1.0, |a| {
            ext_setup(a, ext_issues());
            a.hover = false;
            show_toast(a, ToastKind::Ext { id: "example-issues".into(), title: "#128 Fix crash on startup".into(), sub: "New \u{b7} To do".into(), count });
        });
    }
}

// ---------------------------------------------------------------- the panel of an extension in Settings
/// An extension without a slide, connected, with its Settings in the panel; the Extensions page is showing.
fn panel_ext(a: &mut App, first: serde_json::Value) {
    a.ext.test_add("media-bridge", "Media Bridge", false);
    a.ext.list[0].manifest.as_mut().unwrap().panel = true;
    a.cfg.ext_on.push("media-bridge".into());
    a.apply_slide_cfg();
    a.sw_show_page(EXTENSIONS);
    ext_feed(a, first);
}

fn panel_home() -> serde_json::Value {
    serde_json::json!({
        "t": "slide", "rev": 1, "title": "Pho|ne",
        "actions": [{"id": "pair", "label": "Pair a phone"}],
        "rows": [{"id": "a1b2", "text": "Phone 1", "sub": "Connected"}, {"id": "c3d4", "text": "Phone 2", "sub": "Offline", "mark": true}],
        "foot": "Fake Song One \u{b7} The Test Band"
    })
}

/// A QR-like square: ones and zeros in a pattern.
fn panel_qr() -> serde_json::Value {
    let rows: Vec<String> = (0..33).map(|r| (0..33).map(|c| if (r * 7 + c * 3 + r * c) % 5 < 2 || (r < 7 && c < 7) { '1' } else { '0' }).collect()).collect();
    serde_json::json!({
        "t": "detail", "rev": 2, "for": "pairing", "title": "Pair a phone",
        "meta": [{"k": "PC", "v": "THINKPAD"}, {"k": "Time left", "v": "1:42"}],
        "body": "On your phone, open Hesewake Media Bridge and pick this PC, or scan the code.",
        "matrix": {"size": 33, "rows": rows},
        "buttons": [{"id": "pair_cancel", "label": "Cancel"}],
        "foot": "Phones can only pair while this page is open"
    })
}

#[test]
fn the_settings_button_opens_a_panel_for_a_panel_extension() {
    use settingswin::Hit;
    let mut a = sw_shot("settingswin-extensions-panel-before", |a| panel_ext(a, panel_home()));
    assert!(settingswin::hit_center(&a, Hit::ExtConfig(0)).is_some(), "Settings is there while it is connected");
    sw_press(&mut a, Hit::ExtConfig(0));
    assert_eq!(a.sw.panel, Some(0));
    assert_eq!(ext_sent(&a).last(), Some(&serde_json::json!({"t": "visible", "on": true})), "it is told that its page is being looked at");
    assert!(a.ext.sent.iter().all(|(_, f)| serde_json::from_slice::<serde_json::Value>(&f[4..]).unwrap()["t"] != "config"), "no window is asked for");
    settingswin::render(&mut a);
    assert!(settingswin::hit_center(&a, Hit::ExtOn(0)).is_none(), "the list is replaced by the pages");
    // a row, an action, the foot
    sw_press(&mut a, Hit::PanelRow(1));
    assert_eq!(ext_sent(&a).last(), Some(&serde_json::json!({"t": "row", "id": "c3d4"})));
    sw_press(&mut a, Hit::PanelAct(0));
    assert_eq!(ext_sent(&a).last(), Some(&serde_json::json!({"t": "action", "id": "pair"})));
    // back to the list: the extension is told that nobody looks any more
    sw_press(&mut a, Hit::PanelBack);
    assert_eq!(a.sw.panel, None);
    assert_eq!(ext_sent(&a).last(), Some(&serde_json::json!({"t": "visible", "on": false})));
    settingswin::render(&mut a);
    assert!(settingswin::hit_center(&a, Hit::ExtOn(0)).is_some(), "the list is back");
}

#[test]
fn leaving_the_page_closes_the_panel_too() {
    use settingswin::Hit;
    let mut a = sw_shot("settingswin-extensions-panel-leave", |a| panel_ext(a, panel_home()));
    sw_press(&mut a, Hit::ExtConfig(0));
    assert_eq!(a.sw.panel, Some(0));
    sw_press(&mut a, Hit::Nav(0));
    assert_eq!(a.sw.panel, None, "another page of the window");
    assert_eq!(ext_sent(&a).last(), Some(&serde_json::json!({"t": "visible", "on": false})));
}

#[test]
fn a_page_with_a_qr_code_draws_it_and_its_buttons_work() {
    use settingswin::Hit;
    let mut a = sw_shot("settingswin-panel-qr", |a| {
        panel_ext(a, panel_qr());
        a.sw.panel = Some(0);
    });
    let px: Vec<u8> = settingswin::canvas(&a).unwrap().data().to_vec();
    let white = px.chunks_exact(4).filter(|p| p[0] > 250 && p[1] > 250 && p[2] > 250).count();
    let dark_in_white = px.chunks_exact(4).filter(|p| p[0] < 5 && p[1] < 5 && p[2] < 5).count();
    assert!(white > 1000 && dark_in_white > 200, "a white square with black modules is on the page ({white} white, {dark_in_white} black)");
    sw_press(&mut a, Hit::PanelButton(0));
    assert_eq!(ext_sent(&a).last(), Some(&serde_json::json!({"t": "action", "id": "pair_cancel"})));
    sw_press(&mut a, Hit::PanelDetailBack);
    assert!(a.ext.list[0].detail.is_none(), "Back leaves a detail page at once");
    assert_eq!(ext_sent(&a).last(), Some(&serde_json::json!({"t": "back"})));
}

#[test]
fn the_other_pages_of_the_panel() {
    use settingswin::Hit;
    // tabs and a stepper
    let mut a = sw_shot("settingswin-panel-tabs", |a| {
        panel_ext(a, serde_json::json!({"t": "slide", "rev": 1, "title": "Re|port", "tabs": [{"id": "all", "label": "All"}, {"id": "odd", "label": "Odd", "count": 3}], "tab": "all",
            "stepper": {"label": "2026-11-01", "prev": true, "next": false}, "rows": [{"id": "1", "text": "One"}]}));
        a.sw.panel = Some(0);
    });
    sw_press(&mut a, Hit::PanelTab(1));
    assert_eq!(ext_sent(&a).last(), Some(&serde_json::json!({"t": "tab", "id": "odd"})));
    assert_eq!(a.ext.list[0].view.tab_sel.as_deref(), Some("odd"), "the chip moves at once");
    sw_press(&mut a, Hit::PanelStep(-1));
    assert_eq!(ext_sent(&a).last(), Some(&serde_json::json!({"t": "step", "dir": -1})));
    assert!(settingswin::hit_center(&a, Hit::PanelStep(1)).is_none(), "a disabled arrow does not answer");
    // error and setup
    for (state, hit, id) in [("error", Hit::PanelRetry, "retry"), ("setup", Hit::PanelSetup, "setup")] {
        let mut a = sw_shot(&format!("settingswin-panel-{state}"), |a| {
            panel_ext(a, serde_json::json!({"t": "slide", "rev": 1, "state": state, "message": "Something to say", "setup_label": "Set it up"}));
            a.sw.panel = Some(0);
        });
        sw_press(&mut a, hit);
        assert_eq!(ext_sent(&a).last(), Some(&serde_json::json!({"t": "action", "id": id})), "{state}");
    }
    // not connected: the notch says why
    let a = sw_shot("settingswin-panel-away", |a| {
        panel_ext(a, panel_home());
        a.ext.list[0].connected = false;
        a.ext.list[0].problem = Some("file not found".into());
        a.sw.panel = Some(0);
    });
    assert!(settingswin::hit_center(&a, Hit::PanelRow(0)).is_none() && settingswin::hit_center(&a, Hit::PanelBack).is_some(), "only the way back");
}

#[test]
fn panel_text_fits_in_both_languages() {
    let _lang = i18n::restore_on_drop();
    for id in [false, true] {
        for (name, j) in [("home", panel_home()), ("qr", panel_qr())] {
            let a = sw_shot(&format!("{}settingswin-panel-fit-{name}", if id { "id-" } else { "" }), |a| {
                if id {
                    indonesian(a);
                }
                panel_ext(a, j);
                a.sw.panel = Some(0);
            });
            assert!(settingswin::cut(&a).is_empty(), "{name} (indonesian: {id}): cut texts {:?}", settingswin::cut(&a));
        }
    }
}

#[test]
fn a_window_extension_still_gets_the_config_message() {
    use settingswin::Hit;
    let mut a = sw_shot("settingswin-extensions-window-mode", |a| {
        panel_ext(a, panel_home());
        a.ext.list[0].manifest.as_mut().unwrap().panel = false;
    });
    sw_press(&mut a, Hit::ExtConfig(0));
    assert_eq!(a.sw.panel, None);
    assert_eq!(ext_sent(&a).last(), Some(&serde_json::json!({"t": "config"})));
}

// ---------------------------------------------------------------- a text box on an extension's page
fn rename_page(value: &str) -> serde_json::Value {
    serde_json::json!({
        "t": "detail", "rev": 3, "for": "a1b2", "title": "Phone 1",
        "meta": [{"k": "Status", "v": "Connected"}, {"k": "Paired", "v": "2026-11-01"}],
        "body": "Forget this phone to take away its access.",
        "input": {"id": "rename", "label": "Name", "value": value, "max": 12, "button": "Save"},
        "buttons": [{"id": "forget:a1b2", "label": "Forget"}]
    })
}

/// The panel with the rename page showing and the first frame drawn.
fn rename_panel(name: &str, value: &str) -> App {
    sw_shot(name, |a| {
        panel_ext(a, rename_page(value));
        a.sw.panel = Some(0);
    })
}

fn type_text(a: &mut App, s: &str) {
    for u in s.encode_utf16() {
        assert!(a.sw_field_char(u), "the box has the keyboard");
    }
}

fn key(a: &mut App, vk: u16) -> bool {
    a.sw_field_key(vk, false)
}

fn field_text(a: &App) -> String {
    a.sw.field.as_ref().expect("a text box").tf_text()
}

#[test]
fn a_text_box_takes_typing_and_sends_it_on_enter() {
    use settingswin::Hit;
    let mut a = rename_panel("settingswin-panel-input", "Phone 1");
    assert!(settingswin::hit_center(&a, Hit::PanelInput).is_some() && settingswin::hit_center(&a, Hit::PanelInputSave).is_some());
    assert!(!a.sw_field_char(b'x' as u16), "it does not take keys before it is clicked");
    assert!(!key(&mut a, 0x08));
    sw_press(&mut a, Hit::PanelInput);
    assert_eq!(field_text(&a), "Phone 1");
    for _ in 0..7 {
        key(&mut a, 0x08);
    }
    type_text(&mut a, "Pixel 8");
    assert_eq!(field_text(&a), "Pixel 8");
    settingswin::render(&mut a);
    key(&mut a, 0x0D);
    assert_eq!(ext_sent(&a).last(), Some(&serde_json::json!({"t": "input", "id": "rename", "value": "Pixel 8"})));
    assert!(!a.sw_field_char(b'x' as u16), "after Enter the box lets go of the keyboard");
}

#[test]
fn the_save_button_sends_it_too_and_clicking_elsewhere_keeps_what_was_typed() {
    use settingswin::Hit;
    let mut a = rename_panel("settingswin-panel-input-save", "Phone 1");
    sw_press(&mut a, Hit::PanelInput);
    key(&mut a, 0x24);
    type_text(&mut a, "My ");
    // a click on something else lets go of the box, the text stays
    sw_press(&mut a, Hit::PanelButton(0));
    assert!(!a.sw.field.as_ref().unwrap().is_focused());
    assert_eq!(field_text(&a), "My Phone 1");
    a.ext.sent.clear();
    sw_press(&mut a, Hit::PanelInputSave);
    assert_eq!(ext_sent(&a), vec![serde_json::json!({"t": "input", "id": "rename", "value": "My Phone 1"})]);
}

#[test]
fn escape_gives_up_and_the_box_is_never_longer_than_the_page_says() {
    use settingswin::Hit;
    let mut a = rename_panel("settingswin-panel-input-esc", "Phone 1");
    sw_press(&mut a, Hit::PanelInput);
    type_text(&mut a, "xxxxxxxxxxxxxxxx");
    assert_eq!(field_text(&a).chars().count(), 12, "the page said 12");
    assert!(key(&mut a, 0x1B));
    assert_eq!(field_text(&a), "Phone 1", "back to what the extension said");
    assert!(!a.sw.field.as_ref().unwrap().is_focused());
    assert!(a.ext.sent.iter().all(|(_, f)| serde_json::from_slice::<serde_json::Value>(&f[4..]).unwrap()["t"] != "input"), "nothing was sent");
}

#[test]
fn the_caret_keys_and_characters_that_come_in_two_halves_work() {
    use settingswin::Hit;
    let mut a = rename_panel("settingswin-panel-input-keys", "Phone 1");
    sw_press(&mut a, Hit::PanelInput);
    key(&mut a, 0x24);
    key(&mut a, 0x2E);
    assert_eq!(field_text(&a), "hone 1", "Home, then Delete");
    key(&mut a, 0x23);
    key(&mut a, 0x25);
    key(&mut a, 0x25);
    type_text(&mut a, "!");
    assert_eq!(field_text(&a), "hone! 1", "End, two Left, a character in the middle");
    key(&mut a, 0x27);
    key(&mut a, 0x08);
    assert_eq!(field_text(&a), "hone!1");
    // a character outside the first plane arrives as two UTF-16 units
    type_text(&mut a, "\u{1F600}");
    assert!(field_text(&a).contains('\u{1F600}'));
    assert!(a.sw_field_char(0x16), "a control character (Ctrl+V) is taken and ignored");
    calendar::TEST_CLIPBOARD.with(|c| *c.borrow_mut() = Some("ab\ncd".into()));
    assert!(a.sw_field_key(0x56, true));
    assert!(field_text(&a).chars().count() <= 12);
}

#[test]
fn a_new_value_from_the_extension_is_followed_unless_the_user_is_typing() {
    use settingswin::Hit;
    let mut a = rename_panel("settingswin-panel-input-follow", "Phone 1");
    ext_feed(&mut a, rename_page("Pixel 8"));
    settingswin::render(&mut a);
    assert_eq!(field_text(&a), "Pixel 8", "it took the new name");
    sw_press(&mut a, Hit::PanelInput);
    type_text(&mut a, "!");
    ext_feed(&mut a, rename_page("Other"));
    settingswin::render(&mut a);
    assert!(field_text(&a).ends_with('!'), "what is being typed is not taken away");
}

#[test]
fn the_box_goes_when_the_page_goes() {
    use settingswin::Hit;
    let mut a = rename_panel("settingswin-panel-input-gone", "Phone 1");
    assert!(a.sw.field.is_some());
    sw_press(&mut a, Hit::PanelDetailBack);
    settingswin::render(&mut a);
    assert!(a.sw.field.is_none());
}

#[test]
fn a_text_box_fits_in_both_languages() {
    let _lang = i18n::restore_on_drop();
    for id in [false, true] {
        let a = sw_shot(&format!("{}settingswin-panel-input-fit", if id { "id-" } else { "" }), |a| {
            if id {
                indonesian(a);
            }
            panel_ext(a, rename_page("Phone 1"));
            a.sw.panel = Some(0);
        });
        assert!(settingswin::cut(&a).is_empty(), "indonesian: {id}: cut texts {:?}", settingswin::cut(&a));
    }
}

// ---------------------------------------------------------------- a hero card with a picture
fn std_b64(data: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in data.chunks(3) {
        let n = c.iter().enumerate().fold(0u32, |acc, (i, &b)| acc | (b as u32) << (16 - 8 * i));
        for i in 0..c.len() + 1 {
            out.push(A[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
        out.extend(std::iter::repeat('=').take(3 - c.len()));
    }
    out
}

/// A JPEG of 160 x 160: red to the right, green downwards, a little blue.
fn hero_jpeg() -> Vec<u8> {
    let img = image::RgbImage::from_fn(160, 160, |x, y| image::Rgb([(x * 255 / 159) as u8, (y * 255 / 159) as u8, 140]));
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85).encode_image(&img).expect("a JPEG");
    out
}

fn hero_home(with_picture: bool) -> serde_json::Value {
    let mut hero = serde_json::json!({"title": "Cupid (Twin Version)", "sub": "FIFTY FIFTY \u{b7} The Beginning: Cupid", "text": "Phone 1 \u{b7} Playing"});
    if with_picture {
        hero["image"] = serde_json::json!({"mime": "image/jpeg", "data": std_b64(&hero_jpeg())});
    }
    serde_json::json!({
        "t": "slide", "rev": 1, "title": "Pho|ne", "hero": hero,
        "actions": [{"id": "pair", "label": "Pair a phone"}],
        "rows": [{"id": "a1b2", "text": "Pixel 8", "sub": "Connected", "tone": "good"}, {"id": "c3d4", "text": "Phone 2", "sub": "Offline", "tone": "muted"}, {"id": "e5f6", "text": "Old phone", "sub": "Needs attention", "tone": "warn"}]
    })
}

#[test]
fn a_hero_draws_its_picture_once_and_keeps_it() {
    let a = sw_shot("settingswin-panel-hero", |a| {
        panel_ext(a, hero_home(true));
        a.sw.panel = Some(0);
    });
    let key = a.ext.list[0].view.hero_pm.borrow().as_ref().map(|(k, pm)| (*k, pm.width()));
    assert_eq!(key.map(|k| k.1), Some(192), "the picture was decoded to a square");
    // the picture is on the card: the colours of the gradient, not the grey tile
    let px = settingswin::canvas(&a).unwrap().data().to_vec();
    let at = |x: usize, y: usize| {
        let i = (y * 820 + x) * 4;
        [px[i], px[i + 1], px[i + 2]]
    };
    let (tl, br) = (at(268, 200), at(342, 270));
    assert!(br[0] > tl[0] + 60 && br[1] > tl[1] + 60, "red grows to the right and green downwards: {tl:?} {br:?}");
    // drawing again does not decode again: the same cached picture
    let mut a = a;
    settingswin::render(&mut a);
    assert_eq!(a.ext.list[0].view.hero_pm.borrow().as_ref().map(|(k, _)| *k), key.map(|k| k.0));
    // a different picture replaces it
    let mut other = hero_home(true);
    other["hero"]["image"]["data"] = serde_json::json!(std_b64(&{
        let img = image::RgbImage::from_pixel(64, 64, image::Rgb([200, 30, 30]));
        let mut out = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85).encode_image(&img).unwrap();
        out
    }));
    ext_feed(&mut a, other);
    settingswin::render(&mut a);
    assert_ne!(a.ext.list[0].view.hero_pm.borrow().as_ref().map(|(k, _)| *k), key.map(|k| k.0));
    // and one that is no picture falls back to the tile
    let mut broken = hero_home(true);
    broken["hero"]["image"]["data"] = serde_json::json!(std_b64(b"this is not a picture"));
    ext_feed(&mut a, broken);
    settingswin::render(&mut a);
    assert!(a.ext.list[0].view.hero_pm.borrow().is_none(), "unreadable: the tile");
}

#[test]
fn a_hero_without_a_picture_and_rows_with_tones() {
    let mut a = sw_shot("settingswin-panel-hero-tile", |a| {
        panel_ext(a, hero_home(false));
        a.sw.panel = Some(0);
    });
    assert!(a.ext.list[0].view.hero_pm.borrow().is_none());
    assert!(settingswin::hit_center(&a, settingswin::Hit::PanelRow(2)).is_some(), "the rows are below the hero and still clickable");
    settingswin::render(&mut a);
}

#[test]
fn a_hero_fits_in_both_languages() {
    let _lang = i18n::restore_on_drop();
    for id in [false, true] {
        let a = sw_shot(&format!("{}settingswin-panel-hero-fit", if id { "id-" } else { "" }), |a| {
            if id {
                indonesian(a);
            }
            panel_ext(a, hero_home(true));
            a.sw.panel = Some(0);
        });
        assert!(settingswin::cut(&a).is_empty(), "indonesian: {id}: cut texts {:?}", settingswin::cut(&a));
    }
}

// ---------------------------------------------------------------- taking an extension out
fn remove_root(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("hesewake-ext-remove-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn put_manifest(root: &std::path::Path, id: &str) {
    let exe = format!(r"{}\System32\whoami.exe", std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()));
    std::fs::create_dir_all(root.join(id)).unwrap();
    std::fs::write(root.join(id).join("extension.json"), serde_json::json!({"id": id, "name": id, "exe": exe, "proto": 1}).to_string()).unwrap();
    std::fs::write(root.join(id).join("data.txt"), "something the installer put here").unwrap();
}

#[test]
fn remove_asks_twice_and_then_takes_the_extension_out() {
    use settingswin::Hit;
    let root = remove_root("two");
    put_manifest(&root, "gone-ext");
    put_manifest(&root, "stays-ext");
    let mut a = sw_shot("settingswin-extensions-remove", |a| {
        a.ext.test_root = Some(root.clone());
        a.ext_rescan_in(&root);
        a.cfg.ext_on = vec!["gone-ext".into(), "stays-ext".into()];
        a.cfg.ext_mute = vec!["gone-ext".into()];
        a.apply_slide_cfg();
        a.sw_show_page(EXTENSIONS);
    });
    let i = a.ext.list.iter().position(|e| e.id() == "gone-ext").unwrap();
    sw_press(&mut a, Hit::ExtRemove(i));
    assert!(root.join("gone-ext").exists() && a.ext.list.len() == 2, "the first press only asks");
    assert!(a.sw.remove_confirm.is_some_and(|(n, _)| n == i));
    sw_press(&mut a, Hit::ExtRemove(i));
    assert!(!root.join("gone-ext").exists(), "its folder is gone, with what was in it");
    assert!(root.join("stays-ext").join("data.txt").exists(), "the other one is not touched");
    assert_eq!(a.ext.list.iter().map(|e| e.id()).collect::<Vec<_>>(), vec!["stays-ext"]);
    assert_eq!(a.cfg.ext_on, vec!["stays-ext".to_string()], "no longer switched on");
    assert!(a.cfg.ext_mute.is_empty());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_press_that_is_not_followed_up_is_forgotten() {
    use settingswin::Hit;
    let root = remove_root("late");
    put_manifest(&root, "late-ext");
    let mut a = sw_shot("settingswin-extensions-remove-late", |a| {
        a.ext.test_root = Some(root.clone());
        a.ext_rescan_in(&root);
        a.sw_show_page(EXTENSIONS);
    });
    sw_press(&mut a, Hit::ExtRemove(0));
    a.sw.remove_confirm = a.sw.remove_confirm.map(|(n, t)| (n, t - Duration::from_secs(0)));
    // a different extension's press does not count for this one
    a.ext.test_add("other-ext", "O", true);
    a.sw.remove_confirm = Some((1, Instant::now()));
    a.ext_remove_in(0, &root);
    assert!(root.join("late-ext").exists(), "a press for another extension is not a confirmation");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn a_manifest_that_is_no_good_can_still_be_removed() {
    use settingswin::Hit;
    let root = remove_root("broken");
    std::fs::create_dir_all(root.join("broken-one")).unwrap();
    std::fs::write(root.join("broken-one").join("extension.json"), "{ nope").unwrap();
    let mut a = sw_shot("settingswin-extensions-remove-broken", |a| {
        a.ext.test_root = Some(root.clone());
        a.ext_rescan_in(&root);
        a.sw_show_page(EXTENSIONS);
    });
    assert!(a.ext.list[0].manifest.is_err());
    sw_press(&mut a, Hit::ExtRemove(0));
    sw_press(&mut a, Hit::ExtRemove(0));
    assert!(!root.join("broken-one").exists() && a.ext.list.is_empty());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn removing_never_goes_outside_the_extensions_folder() {
    let base = remove_root("outside");
    let root = base.join("extensions");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(base.join("precious.txt"), "do not delete").unwrap();
    let host = ext::Host::new("t");
    for name in ["..", ".", "", "a\\b", "a/b", "C:", "..\\..", "x:y"] {
        let mut s = extapp::ExtState::default();
        s.test_add_bad(name, "bad");
        assert!(s.remove(0, &root, &host).is_err(), "{name:?} is refused");
        assert_eq!(s.list.len(), 1, "and stays listed");
    }
    assert!(base.join("precious.txt").exists() && root.exists());
    // a folder that is only a link to somewhere else
    let target = base.join("target");
    std::fs::create_dir_all(&target).unwrap();
    std::fs::write(target.join("keep.txt"), "mine").unwrap();
    let made = std::process::Command::new("cmd").args(["/C", "mklink", "/J", &root.join("link-ext").to_string_lossy(), &target.to_string_lossy()]).output().unwrap();
    assert!(made.status.success(), "could not make a junction for the test");
    let mut s = extapp::ExtState::default();
    s.test_add_bad("link-ext", "bad");
    assert_eq!(s.remove(0, &root, &host), Err("the folder is a link, not a folder"));
    assert!(target.join("keep.txt").exists(), "what it points to is untouched");
    // a folder that is not there
    let mut s = extapp::ExtState::default();
    s.test_add_bad("not-here", "bad");
    assert_eq!(s.remove(0, &root, &host), Err("the folder is gone"));
    let _ = std::process::Command::new("cmd").args(["/C", "rmdir", &root.join("link-ext").to_string_lossy()]).output();
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn removing_the_extension_whose_panel_is_open_closes_the_panel() {
    use settingswin::Hit;
    let root = remove_root("panel");
    put_manifest(&root, "panel-ext");
    let mut a = sw_shot("settingswin-extensions-remove-panel", |a| {
        a.ext.test_root = Some(root.clone());
        a.ext_rescan_in(&root);
        a.ext.list[0].manifest.as_mut().unwrap().panel = true;
        a.ext.list[0].connected = true;
        a.sw_show_page(EXTENSIONS);
    });
    a.sw.panel = Some(0);
    a.ext_remove_in(0, &root);
    a.ext_remove_in(0, &root);
    assert_eq!(a.sw.panel, None);
    assert!(a.ext.list.is_empty());
    settingswin::render(&mut a);
    assert!(settingswin::hit_center(&a, Hit::ExtScan).is_some(), "the list is showing");
    let _ = std::fs::remove_dir_all(&root);
}

/// A click on a playback button dips only that button and draws a halo, then everything is back to rest.
#[test]
fn media_buttons_answer_a_click() {
    use music::MediaBtn::{Next, Play, Prev};
    assert_eq!(App::media_btn_at(MCX - 56.0, MCY), Some(Prev));
    assert_eq!(App::media_btn_at(MCX, MCY), Some(Play));
    assert_eq!(App::media_btn_at(MCX + 56.0, MCY), Some(Next));
    assert_eq!(App::media_btn_at(MCX + 28.0, MCY), None, "between two buttons");

    let mut a = test_app(1.0);
    assert_eq!(a.press_scale(Play), 1.0);
    assert!(!a.press_animating());
    a.media_press(Play);
    assert!(a.press_animating());
    assert!(a.press_scale(Play) < 0.9, "dips right after the press");
    assert_eq!(a.press_scale(Next), 1.0, "only the pressed button");
    a.btn_press = Some((Play, Instant::now() - Duration::from_secs(1)));
    assert!(!a.press_animating());
    assert_eq!(a.press_scale(Play), 1.0, "back to rest");

    // 30 ms after the click: the dip and the halo
    let pressed = |a: &mut App, b| {
        a.media.playing = true;
        a.media.title = "Eiyu".into();
        a.media.artist = "Endoh Masaaki - Topic".into();
        a.media.dur = 236;
        a.media.pos = 35;
        open_slide(a, SlideId::Music);
        a.btn_press = Some((b, Instant::now() - Duration::from_millis(30)));
    };
    shot("music-play-pressed", 1.5, |a| pressed(a, Play));
    shot("music-next-pressed", 1.5, |a| pressed(a, Next));
}

/// "Background glow" off: the open notch stays plain black at the bottom.
#[test]
fn glow_off_keeps_the_notch_black() {
    let bottom = |on: bool| {
        let mut a = test_app(1.0);
        a.cfg.glow = on;
        open_slide(&mut a, SlideId::Todo);
        (a.w, a.h) = (EXP_W, EXP_H);
        a.sp = a.slide as f32;
        render::draw(&mut a);
        let px = a.gfx.as_ref().unwrap().pm.pixel((CL + 8.0) as u32, (EXP_H - 40.0) as u32).unwrap();
        px.red() as u32 + px.green() as u32 + px.blue() as u32
    };
    assert_eq!(bottom(false), 0);
    assert!(bottom(true) > 0);
}

#[test]
fn notch_song_off_keeps_the_small_notch_idle() {
    let mut a = test_app(1.0);
    a.media.playing = true;
    a.media.title = "Eiyu".into();
    assert!(a.now_playing_bar(), "on (default): the song in the small notch");
    assert!(anim::target(&a).0 >= PLAYING.0);
    a.cfg.notch_song = false;
    assert!(!a.now_playing_bar());
    assert!(anim::target(&a).0 < PLAYING.0, "idle while music plays");
    a.lyrics = lyrics::Lyrics::Synced(vec![lyrics::LyricLine { at_ms: 0, text: "daiji na koto wa".into(), roma: String::new() }], lyrics::Source::LrcRed);
    assert!(!a.now_playing_bar(), "lyrics found, but the lyrics view is closed");
    a.lyric_mode = true;
    assert!(a.now_playing_bar(), "the lyrics view is open: the line shows in the small notch");
    shot("playing-song-off", 1.0, |a| {
        a.media.playing = true;
        a.media.title = "Eiyu".into();
        a.cfg.notch_song = false;
    });
}

#[test]
fn touching_the_volume_overlay_again_does_not_restart_its_fade_in() {
    let mut a = test_app(1.0);
    music_with_outputs(&mut a);
    a.vol_state = (30, false);
    // nothing showing: the first overlay fades in from zero
    a.vol_touch();
    assert!(a.vol_overlay_alpha() < 0.5, "a fresh overlay fades in");
    // showing at full opacity: another wheel notch, click or WM_VOLUME must not drop it back to zero
    a.vol_t = Instant::now() - Duration::from_millis(400);
    let before = a.vol_overlay_alpha();
    assert!(before > 0.99, "the overlay is fully shown after 0.4 s");
    a.vol_state = (32, false);
    a.vol_touch();
    assert!(a.vol_overlay_alpha() > 0.99, "touching it again keeps it at full opacity (was {before})");
    assert!(a.vol_t.elapsed() < Duration::from_millis(300), "and it lives about as long as a new one");
}

#[test]
fn the_volume_overlay_takes_over_from_the_device_overlay_without_a_gap() {
    let mut a = test_app(1.0);
    music_with_outputs(&mut a);
    a.out_pick("hp");
    a.out_t = Instant::now() - Duration::from_millis(400);
    assert!(a.overlay_showing());
    a.vol_state = (40, false);
    a.vol_touch();
    assert!(a.vol_t > a.out_t, "the volume overlay is the newer one");
    assert!(a.vol_overlay_alpha() > 0.99, "it replaces the device overlay at full opacity");
    // and the other way round
    a.out_touch();
    assert!(a.out_t > a.vol_t);
    assert!(music::overlay_alpha(a.out_t.elapsed().as_secs_f32()) > 0.99);
}

#[test]
fn overlay_alpha_fades_in_then_out_and_ends() {
    assert_eq!(music::overlay_alpha(0.0), 0.0);
    assert!(music::overlay_alpha(0.05) > 0.4 && music::overlay_alpha(0.05) < 0.6);
    assert_eq!(music::overlay_alpha(0.5), 1.0);
    assert!(music::overlay_alpha(1.35) < 0.6);
    assert_eq!(music::overlay_alpha(1.5), 0.0);
    assert!(!test_app(1.0).overlay_showing(), "nothing is showing at the start");
}

#[test]
fn no_overlay_is_left_over_the_buttons_after_it_ends() {
    let mut a = test_app(1.0);
    music_with_outputs(&mut a);
    a.vol_state = (64, false);
    a.vol_t = Instant::now() - Duration::from_millis(1600);
    assert!(!a.vol_overlay_active(), "the overlay is over after 1.5 s");
}

/// Pin zone of visible row `vi`: just left of the ×.
fn clip_pin_x(a: &App) -> f32 {
    LX + clipboard::row_w(a.clips.len()) - 28.0 - 12.0
}

#[test]
fn snap_clipboard_pinned() {
    shot("clipboard-pinned", 1.0, |a| {
        with_clips(a, &CLIPS);
        a.clips.toggle_pin(1);
        a.clips.toggle_pin(3);
        open_slide(a, SlideId::Clipboard);
    });
    let _lang = i18n::restore_on_drop();
    shot("id-clipboard-pinned", 1.0, |a| {
        a.cfg.lang = i18n::ID;
        i18n::set(i18n::ID);
        with_clips(a, &CLIPS);
        a.clips.toggle_pin(2);
        open_slide(a, SlideId::Clipboard);
    });
}

#[test]
fn the_pin_button_pins_and_unpins_a_row() {
    let mut a = test_app(1.0);
    with_clips(&mut a, &CLIPS); // rhezaardiansyah, Meeting notes, fn main, github
    open_slide(&mut a, SlideId::Clipboard);
    let hit = a.clip_hit(clip_pin_x(&a), clip_row_y(1)).expect("the pin of the second row");
    assert_eq!(hit, clipboard::ClipHit::Pin(1));
    assert_eq!(a.clip_apply(hit), None, "pinning copies nothing");
    assert!(a.clips.items()[0].text.starts_with("Meeting notes") && a.clips.items()[0].pinned, "it moved to the top");
    // the same button on that (now first) row unpins it again
    let hit = a.clip_hit(clip_pin_x(&a), clip_row_y(0)).expect("the pin of the first row");
    assert_eq!(hit, clipboard::ClipHit::Pin(0));
    a.clip_apply(hit);
    assert_eq!(a.clips.pinned_count(), 0);
    // the × and the row itself still do what they did
    assert_eq!(a.clip_hit(LX + clipboard::row_w(4) - 5.0, clip_row_y(0)), Some(clipboard::ClipHit::Remove(0)));
    assert_eq!(a.clip_hit(LX + 60.0, clip_row_y(0)), Some(clipboard::ClipHit::Copy(0)));
}

#[test]
fn clear_asks_twice_and_leaves_the_pins() {
    let mut a = test_app(1.0);
    with_clips(&mut a, &CLIPS);
    open_slide(&mut a, SlideId::Clipboard);
    a.clips.toggle_pin(2);
    a.clip_apply(clipboard::ClipHit::Clear);
    assert_eq!(a.clips.len(), 4, "the first click only asks");
    a.clip_apply(clipboard::ClipHit::Clear);
    assert_eq!(a.clips.len(), 1, "the second clears everything but the pin");
    assert!(a.clips.items()[0].pinned);
    a.clip_apply(clipboard::ClipHit::Clear);
    assert!(a.clip_clear_t.is_none(), "with only pins left there is nothing to ask about");
    // turning the slide off forgets the pins as well
    set_slide(&mut a, SlideId::Clipboard, false);
    a.on_clipboard(None, Instant::now());
    assert!(a.clips.is_empty());
}

#[test]
fn copying_a_pinned_row_flashes_that_row() {
    let mut a = test_app(1.0);
    with_clips(&mut a, &CLIPS);
    open_slide(&mut a, SlideId::Clipboard);
    a.clips.toggle_pin(3); // github is pinned and first
    let text = a.clip_apply(clipboard::ClipHit::Copy(0)).expect("text");
    assert!(text.contains("github.com"));
    assert_eq!(a.clip_flash.map(|f| f.0), Some(0), "the pinned row keeps its place and shows \"Copied\"");
    assert!(a.clips.items()[0].pinned);
}

// ---------------------------------------------------------------- to-do due times

/// Tasks with due times spread around now, for the badges.
fn todos_with_due(a: &mut App) {
    let now = notif::now_unix() as i64;
    let mk = |text: &str, due: Option<i64>| Todo { done: false, text: text.to_string(), due };
    a.todos = vec![
        mk("Send the invoice", Some(now - 3600)),
        mk("Call the dentist about the appointment next week", Some(now + 1800)),
        mk("Pick up the parcel", Some(now + 26 * 3600)),
        mk("Renew the passport", Some(now + 4 * 86400)),
        mk("Plan the holiday", Some(now + 40 * 86400)),
        Todo { done: true, text: "Water the plants".into(), due: Some(now - 86400) },
        mk("Read a book", None),
    ];
}

#[test]
fn snap_todo_due() {
    for s in SCALES {
        shot("todo-due", s, |a| {
            todos_with_due(a);
            open_slide(a, SlideId::Todo);
        });
    }
    shot("todo-due-scrolled", 1.0, |a| {
        todos_with_due(a);
        open_slide(a, SlideId::Todo);
        a.todo_scroll = 3;
    });
    shot("todo-due-edit-mode", 1.0, |a| {
        todos_with_due(a);
        open_slide(a, SlideId::Todo);
        a.edit_mode = true;
    });
    shot("todo-editing-hint", 1.0, |a| {
        open_slide(a, SlideId::Todo);
        a.editing = true;
        a.edit_start = Instant::now() - Duration::from_secs(1);
    });
    shot("todo-toast", 1.0, |a| {
        open_slide(a, SlideId::Music);
        let due = notif::now_unix() as i64;
        show_toast(a, ToastKind::Todo { text: "Send the invoice to the client".into(), due, more: 0 });
    });
    shot("todo-toast-more", 1.0, |a| {
        let due = notif::now_unix() as i64;
        show_toast(a, ToastKind::Todo { text: "Send the invoice to the client and wait for the confirmation".into(), due, more: 2 });
    });
    let _lang = i18n::restore_on_drop();
    let id = |a: &mut App| {
        a.cfg.lang = i18n::ID;
        i18n::set(i18n::ID);
    };
    shot("id-todo-due", 1.0, |a| {
        id(a);
        todos_with_due(a);
        open_slide(a, SlideId::Todo);
    });
    shot("id-todo-editing-hint", 1.0, |a| {
        id(a);
        open_slide(a, SlideId::Todo);
        a.editing = true;
        a.edit_start = Instant::now() - Duration::from_secs(1);
    });
    shot("id-todo-toast", 1.0, |a| {
        id(a);
        let due = notif::now_unix() as i64;
        show_toast(a, ToastKind::Todo { text: "Kirim faktur ke klien".into(), due, more: 1 });
    });
}

#[test]
fn due_times_survive_the_todo_file_and_old_lines_still_read() {
    let todos = vec![
        Todo { done: false, text: "buy milk".into(), due: Some(1_795_000_000) },
        Todo { done: true, text: "a | b".into(), due: None },
        Todo { done: false, text: "pay rent".into(), due: Some(-5) },
    ];
    let text = todo::format_todos(&todos);
    assert_eq!(text, "0|buy milk\t@1795000000\n1|a | b\n0|pay rent\t@-5\n");
    assert_eq!(todo::parse_todos(&text), todos, "what is saved is read back");
    // a file from before due times: same lines, no due, a bar in the text is kept, a line without a bar is dropped
    let old = "1|done thing\n0|has | a bar\nno bar here\n0|text with \t@ marker\n0|ends in \t@x\n";
    let read = todo::parse_todos(old);
    assert_eq!(read.len(), 4);
    assert_eq!((read[0].done, read[0].text.as_str(), read[0].due), (true, "done thing", None));
    assert_eq!(read[1].text, "has | a bar");
    assert_eq!(read[2].text, "text with \t@ marker", "a mark that is not followed by a number is just text");
    assert_eq!(read[3].text, "ends in \t@x");
    assert!(read.iter().all(|t| t.due.is_none()));
}

#[test]
fn open_tasks_are_ordered_by_due_time_and_done_ones_come_last() {
    let mut a = test_app(1.0);
    let mk = |text: &str, done: bool, due: Option<i64>| Todo { done, text: text.to_string(), due };
    a.todos = vec![
        mk("no due 1", false, None),
        mk("later", false, Some(500)),
        mk("done", true, Some(10)),
        mk("soon", false, Some(100)),
        mk("no due 2", false, None),
        mk("same as soon", false, Some(100)),
    ];
    let names: Vec<&str> = a.todo_order().iter().map(|&i| a.todos[i].text.as_str()).collect();
    assert_eq!(names, ["soon", "same as soon", "later", "no due 1", "no due 2", "done"]);
    a.todos.iter_mut().for_each(|t| t.due = None);
    let plain: Vec<usize> = a.todo_order();
    assert_eq!(plain, [0, 1, 3, 4, 5, 2], "without due times the order is the old one: open first, then done");
}

#[test]
fn a_due_phrase_typed_at_the_end_becomes_the_due_time() {
    let mut a = test_app(1.0);
    a.todos.clear();
    a.editing = true;
    a.input = "call mom tomorrow 14:00".into();
    unsafe { a.finish_edit(true, false) };
    assert_eq!(a.todos.len(), 1);
    assert_eq!(a.todos[0].text, "call mom");
    let due = a.todos[0].due.expect("a due time");
    let now = notif::now_unix() as i64;
    assert_eq!(duedate::when(due, now, calendar::local_offset()), duedate::When::Tomorrow);
    // a plain task keeps its text exactly (inner spaces too) and has no due time
    a.editing = true;
    a.input = "  buy   milk ".into();
    unsafe { a.finish_edit(true, false) };
    assert_eq!((a.todos[1].text.as_str(), a.todos[1].due), ("buy   milk", None));
    // editing a task replaces both its text and its due time
    a.editing = true;
    a.edit_idx = Some(1);
    a.input = "buy oat milk besok".into();
    unsafe { a.finish_edit(true, false) };
    assert_eq!(a.todos[1].text, "buy oat milk");
    assert!(a.todos[1].due.is_some());
    a.editing = true;
    a.edit_idx = Some(1);
    a.input = "buy oat milk".into();
    unsafe { a.finish_edit(true, false) };
    assert_eq!(a.todos[1].due, None, "removing the phrase removes the due time");
}

#[test]
fn a_task_raises_one_toast_when_it_comes_due() {
    let mut a = test_app(1.0);
    let now = notif::now_unix() as i64;
    let mk = |text: &str, due: i64| Todo { done: false, text: text.to_string(), due: Some(due) };
    a.todos = vec![mk("future", now + 600), mk("now", now - 30)];
    assert!(a.todo_minute(now), "the one that came due raises a toast");
    assert!(matches!(&a.toast.as_ref().expect("toast").kind, ToastKind::Todo { text, more: 0, .. } if text == "now"));
    a.toast = None;
    assert!(!a.todo_minute(now + 60), "and only once");
    assert!(a.todo_minute(now + 601), "the other when its time comes");
    a.toast = None;
    // several at once: one summary toast
    a.todos = vec![mk("a", now - 100), mk("b", now - 90), mk("c", now - 80)];
    a.todo_fired.clear();
    assert!(a.todo_minute(now));
    assert!(matches!(&a.toast.as_ref().expect("toast").kind, ToastKind::Todo { text, more: 2, .. } if text == "a"));
    a.toast = None;
    // done tasks, tasks without a due time and tasks long overdue stay quiet
    a.todo_fired.clear();
    a.todos = vec![
        Todo { done: true, text: "done".into(), due: Some(now - 10) },
        Todo { done: false, text: "no due".into(), due: None },
        mk("long gone", now - 3 * 3600),
    ];
    assert!(!a.todo_minute(now));
    assert!(a.toast.is_none());
    // editing the due time of a task that already fired makes it fire again at the new time
    a.todos = vec![mk("moved", now - 10)];
    assert!(a.todo_minute(now));
    a.toast = None;
    a.todos[0].due = Some(now + 120);
    assert!(!a.todo_minute(now));
    assert!(a.todo_minute(now + 130));
}

// ---------------------------------------------------------------- game mode

/// A song with synced lyrics is playing and its first line is showing.
fn song_with_lyric_line(a: &mut App) {
    a.media.playing = true;
    a.media.title = "Eiyu".into();
    a.lyrics = lyrics::Lyrics::Synced(
        vec![lyrics::LyricLine { at_ms: 0, text: "kokorokara sou omotta".into(), roma: String::new() }],
        lyrics::Source::Lrclib,
    );
    a.lyric_update();
    a.lyric_t = Instant::now() - Duration::from_secs(2); // faded in
    assert!(a.lyric_text().is_some(), "the line is showing");
}

/// A fullscreen app is open on the notch's monitor.
fn fullscreen(a: &mut App) {
    a.busy = true;
    a.fg = 2;
    a.game_fs = true;
}

#[test]
fn fullscreen_keeps_the_lyric_line_in_the_small_notch() {
    let mut a = test_app(1.0);
    song_with_lyric_line(&mut a);
    fullscreen(&mut a);
    assert!(a.game_lyrics() && !a.thin(), "the line stays over the game");
    assert!(anim::target(&a).0 > THIN.0 + 60.0, "as the playing notch, not a thin line");
    // each condition on its own
    a.cfg.game_lyrics = false;
    assert!(a.thin() && anim::target(&a) == THIN, "setting off: the thin line as before");
    a.cfg.game_lyrics = true;
    a.game_fs = false;
    assert!(a.thin(), "busy for another reason (an Adobe app, a maximized window): still thin");
    a.game_fs = true;
    a.media.playing = false;
    assert!(a.thin(), "no song playing: thin");
    a.media.playing = true;
    a.lyrics = lyrics::Lyrics::None;
    assert!(a.thin(), "no synced lyrics: thin");
    song_with_lyric_line(&mut a);
    a.cfg.notch_song = false;
    assert!(a.thin(), "the song is not shown in the small notch at all");
    a.cfg.notch_song = true;
    // it does not change anything off a fullscreen app
    a.busy = false;
    a.game_fs = false;
    a.fg = 0;
    assert!(!a.thin() && !a.game_lyrics());
}

#[test]
fn the_lyric_line_over_a_game_steps_aside_for_the_pointer() {
    let mut a = test_app(1.0);
    song_with_lyric_line(&mut a);
    fullscreen(&mut a);
    (a.w, a.h) = anim::target(&a);
    assert!(a.h > THIN.1 + 10.0);
    // the pointer at the bottom edge of the bar: the notch turns thin so the game's own buttons are reachable
    assert!(a.pointer_step(CX, a.h - 4.0));
    assert!(a.dodging && a.thin() && !a.expanded());
    // away from it: back to the lyric line
    a.pointer_step(CX, 400.0);
    assert!(!a.dodging && !a.thin());
    // far to the side: nothing happens
    assert!(!a.pointer_step(CX + 300.0, 5.0));
    assert!(!a.dodging);
}

#[test]
fn game_mode_holds_toasts_over_a_fullscreen_app_but_not_the_important_ones() {
    let mut a = test_app(1.0);
    let held = [
        ToastKind::Charging { pct: 50 },
        ToastKind::Unplugged { pct: 50 },
        ToastKind::Bluetooth { name: "Buds".into(), pct: None, connected: true },
        ToastKind::Notification { id: 1 },
        ToastKind::Downloaded { path: "C:/a.zip".into() },
        ToastKind::Ext { id: "x".into(), title: "t".into(), sub: "s".into(), count: 1 },
        ToastKind::Water,
        ToastKind::Todo { text: "t".into(), due: 0, more: 0 },
        ToastKind::Hud { kind: HudKind::Volume(40, false), on: true },
        ToastKind::Hud { kind: HudKind::Brightness(40), on: true },
        ToastKind::Hud { kind: HudKind::Caps, on: true },
    ];
    let through = [
        ToastKind::LowBattery { pct: 10 },
        ToastKind::NotifOpenFailed { app: "x".into() },
        ToastKind::Privacy { cam: true, app: "x".into() },
        ToastKind::Prayer { idx: 0, at: 300 },
        ToastKind::Timer { title: "t".into(), label: "l".into() },
        ToastKind::Meeting { title: "m".into(), at: 0, link: None },
        ToastKind::Update(update::Note::UpToDate),
        ToastKind::Hud { kind: HudKind::Mic(Some(true)), on: true },
    ];
    // no fullscreen app: nothing is held
    for k in held.iter().chain(&through) {
        assert!(!a.quiet_blocks(k), "{k:?} outside a fullscreen app");
    }
    a.game_fs = true;
    for k in &held {
        assert!(a.quiet_blocks(k), "{k:?} is held over a fullscreen app");
    }
    for k in &through {
        assert!(!a.quiet_blocks(k), "{k:?} still shows");
    }
    // the setting turns it off
    a.cfg.game_mode = false;
    assert!(held.iter().all(|k| !a.quiet_blocks(k)));
    a.cfg.game_mode = true;
    // a held toast is not started and not queued; one that shows is
    a.push_toast(ToastKind::Charging { pct: 50 });
    assert!(a.toast.is_none() && a.toast_q.is_empty());
    a.push_toast(ToastKind::LowBattery { pct: 10 });
    assert!(a.toast.is_some());
}

#[test]
fn queued_toasts_are_dropped_when_the_game_starts() {
    let mut a = test_app(1.0);
    a.toast_q = vec![ToastKind::Charging { pct: 50 }, ToastKind::Timer { title: "t".into(), label: "l".into() }, ToastKind::Water];
    a.game_fs = true;
    a.drop_held_toasts();
    assert_eq!(a.toast_q.len(), 1);
    assert!(matches!(a.toast_q[0], ToastKind::Timer { .. }));
}

#[test]
fn a_held_reminder_is_not_counted_as_given() {
    let mut a = test_app(1.0);
    let now = notif::now_unix() as i64;
    a.todos = vec![Todo { done: false, text: "call mom".into(), due: Some(now - 20) }];
    a.game_fs = true;
    assert!(!a.todo_minute(now), "held during the game");
    assert!(a.todo_fired.is_empty() && a.toast.is_none(), "and not marked as shown");
    a.game_fs = false;
    assert!(a.todo_minute(now + 60), "it comes when the game is over");
    assert!(matches!(a.toast.as_ref().map(|t| &t.kind), Some(ToastKind::Todo { .. })));
}

#[test]
fn game_mode_settings_flip_in_the_settings_window() {
    let mut a = test_app(1.0);
    assert!(a.cfg.game_mode && a.cfg.game_lyrics, "both on by default");
    a.opt_press(opts::Rid::GameMode);
    a.opt_press(opts::Rid::GameLyrics);
    assert!(!a.cfg.game_mode && !a.cfg.game_lyrics);
    assert!(!a.opt_on(opts::Rid::GameMode) && !a.opt_on(opts::Rid::GameLyrics));
    a.opt_press(opts::Rid::GameMode);
    assert!(a.opt_on(opts::Rid::GameMode));
}

#[test]
fn snap_game_lyrics() {
    shot("game-lyrics", 1.0, |a| {
        song_with_lyric_line(a);
        fullscreen(a);
    });
    shot("game-lyrics-off", 1.0, |a| {
        song_with_lyric_line(a);
        fullscreen(a);
        a.cfg.game_lyrics = false;
    });
    let _lang = i18n::restore_on_drop();
    sw_shot("settingswin-screens", page(SCREENS));
    sw_shot("id-settingswin-screens", |a| {
        a.cfg.lang = i18n::ID;
        i18n::set(i18n::ID);
        a.sw_show_page(SCREENS);
    });
}

// ---------------------------------------------------------------- do not disturb

#[test]
fn do_not_disturb_holds_the_same_toasts_as_game_mode_but_not_its_own_hud() {
    let mut a = test_app(1.0);
    let held = [
        ToastKind::Water,
        ToastKind::Notification { id: 1 },
        ToastKind::Charging { pct: 50 },
        ToastKind::Bluetooth { name: "Buds".into(), pct: None, connected: false },
        ToastKind::Todo { text: "t".into(), due: 0, more: 0 },
        ToastKind::Hud { kind: HudKind::Caps, on: true },
        ToastKind::Hud { kind: HudKind::Volume(10, false), on: true },
    ];
    let through = [
        ToastKind::LowBattery { pct: 10 },
        ToastKind::Privacy { cam: false, app: "x".into() },
        ToastKind::Prayer { idx: 1, at: 700 },
        ToastKind::Meeting { title: "m".into(), at: 0, link: None },
        ToastKind::Timer { title: "t".into(), label: "l".into() },
        ToastKind::Hud { kind: HudKind::Mic(Some(true)), on: true },
        ToastKind::Hud { kind: HudKind::Dnd, on: true },
        ToastKind::Hud { kind: HudKind::Dnd, on: false },
    ];
    assert!(held.iter().chain(&through).all(|k| !a.quiet_blocks(k)), "off: nothing is held");
    a.cfg.dnd = true;
    assert!(held.iter().all(|k| a.quiet_blocks(k)), "on: these are held, without any fullscreen app");
    assert!(through.iter().all(|k| !a.quiet_blocks(k)), "on: these still show");
    a.push_toast(ToastKind::Water);
    assert!(a.toast.is_none() && a.toast_q.is_empty());
    a.push_toast(ToastKind::Meeting { title: "Standup".into(), at: 0, link: None });
    assert!(a.toast.is_some(), "a meeting still shows");
}

#[test]
fn turning_do_not_disturb_on_clears_what_it_holds() {
    let mut a = test_app(1.0);
    a.push_toast(ToastKind::Charging { pct: 80 });
    assert!(a.toast.is_some());
    a.toast_q = vec![ToastKind::Water, ToastKind::Timer { title: "t".into(), label: "l".into() }];
    a.set_dnd(true);
    assert!(a.cfg.dnd);
    assert!(a.toast.is_none(), "the charger toast that was showing is gone");
    assert_eq!(a.toast_q.len(), 1, "and so is the water reminder that was waiting");
    assert!(matches!(a.toast_q[0], ToastKind::Timer { .. }), "the timer stays");
    // a toast that is not held keeps showing when it is turned on
    a.toast_q.clear();
    a.push_toast(ToastKind::LowBattery { pct: 10 });
    a.set_dnd(true);
    assert!(a.toast.is_some());
    a.set_dnd(false);
    assert!(!a.cfg.dnd);
}

#[test]
fn the_hotkey_toggles_do_not_disturb_and_says_so() {
    let mut a = test_app(1.0);
    a.dnd_hotkey();
    assert!(a.cfg.dnd);
    assert!(matches!(a.toast.as_ref().map(|t| &t.kind), Some(ToastKind::Hud { kind: HudKind::Dnd, on: true })), "the HUD says on");
    a.end_toast();
    a.dnd_hotkey();
    assert!(!a.cfg.dnd);
    assert!(matches!(a.toast.as_ref().map(|t| &t.kind), Some(ToastKind::Hud { kind: HudKind::Dnd, on: false })), "and off");
}

#[test]
fn a_task_that_comes_due_during_do_not_disturb_is_shown_after_it() {
    let mut a = test_app(1.0);
    let now = notif::now_unix() as i64;
    a.todos = vec![Todo { done: false, text: "call mom".into(), due: Some(now - 60) }];
    a.cfg.dnd = true;
    assert!(!a.todo_minute(now));
    assert!(a.todo_fired.is_empty() && a.toast.is_none());
    a.cfg.dnd = false;
    assert!(a.todo_minute(now + 60));
}

#[test]
fn the_moon_shows_in_the_small_notch_while_do_not_disturb_is_on() {
    let mut a = test_app(1.0);
    assert!(!a.priv_marks().contains(&privacy::Mark::Dnd([176, 166, 255])));
    assert_eq!(a.priv_extra(), 0.0);
    a.cfg.dnd = true;
    assert!(a.priv_marks().iter().any(|m| matches!(m, privacy::Mark::Dnd(_))));
    assert!(a.priv_extra() > 0.0, "the notch makes room for it");
    // the privacy dots stay at the edge: the moon comes after them
    a.cfg.privacy_dot = true;
    a.priv_cam = vec!["Zoom".into()];
    let marks = a.priv_marks();
    assert!(matches!(marks.first(), Some(privacy::Mark::Dot(_))) && matches!(marks.last(), Some(privacy::Mark::Dnd(_))));
}

#[test]
fn snap_do_not_disturb() {
    shot("dnd-moon", 1.0, |a| {
        a.cfg.dnd = true;
        a.priv_t = Instant::now() - Duration::from_secs(2);
    });
    shot("dnd-hud-on", 1.0, |a| show_toast(a, ToastKind::Hud { kind: HudKind::Dnd, on: true }));
    shot("dnd-hud-off", 1.0, |a| show_toast(a, ToastKind::Hud { kind: HudKind::Dnd, on: false }));
    sw_shot("settingswin-notifs-dnd", |a| {
        a.cfg.dnd = true;
        a.sw_show_page(NOTIFS);
    });
    let _lang = i18n::restore_on_drop();
    shot("id-dnd-hud-on", 1.0, |a| {
        a.cfg.lang = i18n::ID;
        i18n::set(i18n::ID);
        show_toast(a, ToastKind::Hud { kind: HudKind::Dnd, on: true });
    });
    sw_shot("id-settingswin-notifs-dnd", |a| {
        a.cfg.lang = i18n::ID;
        i18n::set(i18n::ID);
        a.sw_show_page(NOTIFS);
    });
}

#[test]
fn do_not_disturb_settings_flip_in_the_settings_window() {
    let mut a = test_app(1.0);
    a.opt_press(opts::Rid::Dnd);
    assert!(a.cfg.dnd && a.opt_on(opts::Rid::Dnd));
    a.opt_press(opts::Rid::Dnd);
    assert!(!a.cfg.dnd);
    assert!(a.opt_on(opts::Rid::DndHotkey), "the key is on by default");
    a.opt_press(opts::Rid::DndHotkey);
    assert!(!a.opt_on(opts::Rid::DndHotkey));
}

// ---------------------------------------------------------------- quick launcher
fn launcher_apps() {
    let app = |n: &str| (n.to_string(), format!("C:/Start/{n}.lnk"));
    launcher::set_test_apps(vec![
        app("Notepad"),
        app("Notes"),
        app("Visual Studio Code"),
        app("Google Chrome"),
        app("Calculator"),
        app("A very long application name that cannot possibly fit in one row of the launcher"),
    ]);
}

fn type_in(a: &mut App, s: &str) {
    for c in s.chars() {
        a.launcher_char(c as u32);
    }
}

/// Draw the open launcher at scale `s`, check it has content, and save it as `<name>@<percent>.png` when asked.
fn launcher_shot(name: &str, s: f32, setup: impl FnOnce(&mut App)) {
    let mut a = test_app(s);
    launcher_apps();
    a.launcher_open_now();
    a.launcher.as_mut().unwrap().scale = s;
    setup(&mut a);
    launcher::launcher_render(&mut a);
    let g = a.launcher.as_ref().unwrap().gfx.as_ref().expect("launcher canvas");
    let opaque = g.pm.data().chunks_exact(4).filter(|p| p[3] == 255).count();
    assert!(opaque as f32 > (g.pm.width() * g.pm.height()) as f32 * 0.98, "{name}: the window is drawn ({opaque} opaque pixels)");
    let Some(dir) = std::env::var_os("SNAPSHOT_DIR") else { return };
    std::fs::create_dir_all(&dir).expect("create snapshot folder");
    let file = std::path::Path::new(&dir).join(format!("{name}@{}.png", (s * 100.0).round() as u32));
    g.pm.save_png(&file).expect("save png");
}

#[test]
fn snap_launcher() {
    for s in SCALES {
        launcher_shot("launcher-empty", s, |_| {});
        launcher_shot("launcher-results", s, |a| {
            type_in(a, "note");
            a.launcher_key(0x28, false, false);
        });
        launcher_shot("launcher-commands", s, |a| type_in(a, "s"));
        launcher_shot("launcher-calc", s, |a| type_in(a, "12*(3+4)"));
        launcher_shot("launcher-long", s, |a| {
            type_in(a, "a very long");
            a.launcher_key(0x28, false, false);
        });
        launcher_shot("launcher-long-query", s, |a| {
            type_in(a, "how to center a div in css when the parent is a flex container and more");
        });
        launcher_shot("launcher-apps-only", s, |a| {
            type_in(a, "no");
            a.launcher_key(0x09, false, false);
        });
        launcher_shot("launcher-no-results", s, |a| {
            type_in(a, "zzz");
            a.launcher_key(0x09, false, false);
            a.launcher_key(0x09, false, false);
        });
    }
    let _lang = i18n::restore_on_drop();
    let id = |a: &mut App| {
        a.cfg.lang = i18n::ID;
        i18n::set(i18n::ID);
    };
    // the language is set before the window is built, so the labels are Indonesian
    let mut a = test_app(1.0);
    id(&mut a);
    launcher_shot("id-launcher-results", 1.0, |a| type_in(a, "not"));
    launcher_shot("id-launcher-empty", 1.0, |_| {});
}

#[test]
fn the_launcher_is_its_own_window_and_closes_on_escape() {
    let mut a = test_app(1.0);
    launcher_apps();
    assert!(!a.expanded());
    a.launcher_toggle();
    assert!(a.launcher.is_some());
    assert!(!a.expanded(), "the notch does not open for it");
    a.launcher_toggle();
    assert!(a.launcher.is_none(), "the hotkey again closes it");
    a.launcher_toggle();
    type_in(&mut a, "abc");
    a.launcher_char(27);
    assert!(a.launcher.is_none(), "Esc closes it");
    a.cfg.launcher = false;
    a.launcher_toggle();
    assert!(a.launcher.is_none(), "off in Settings: the hotkey does nothing");
}

#[test]
fn the_window_is_just_the_input_until_there_is_something_to_show() {
    let mut a = test_app(1.0);
    launcher_apps();
    a.launcher_toggle();
    assert_eq!(a.launcher.as_ref().unwrap().hits.len(), 0);
    launcher::launcher_render(&mut a);
    let h = |a: &App| a.launcher.as_ref().unwrap().gfx.as_ref().unwrap().pm.height();
    assert_eq!(h(&a), launcher::BAR_H as u32, "only the input");
    type_in(&mut a, "note");
    launcher::launcher_render(&mut a);
    let rows = a.launcher.as_ref().unwrap().hits.len();
    assert!(h(&a) > launcher::BAR_H as u32 + 100, "chips and {rows} results");
    type_in(&mut a, "zzzz");
    launcher::launcher_render(&mut a);
    assert!(h(&a) > launcher::BAR_H as u32, "the chips stay while there is text");
}

#[test]
fn the_chips_filter_the_results_and_tab_goes_through_them() {
    use launcher::{Act, Filter};
    let mut a = test_app(1.0);
    launcher_apps();
    a.launcher_toggle();
    type_in(&mut a, "s");
    let kinds = |a: &App| a.launcher.as_ref().unwrap().hits.iter().map(|h| std::mem::discriminant(&h.act)).collect::<std::collections::HashSet<_>>().len();
    assert!(kinds(&a) >= 2, "all: commands and the web row at least");
    a.launcher_key(0x09, false, false); // Tab: Apps
    assert_eq!(a.launcher.as_ref().unwrap().filter, Filter::Apps);
    assert!(a.launcher.as_ref().unwrap().hits.iter().all(|h| matches!(h.act, Act::Open(_))));
    a.launcher_key(0x09, false, false); // Commands
    assert!(a.launcher.as_ref().unwrap().hits.iter().all(|h| matches!(h.act, Act::Cmd(_))));
    a.launcher_key(0x09, false, false); // Web
    assert!(a.launcher.as_ref().unwrap().hits.iter().all(|h| matches!(h.act, Act::Url(_) | Act::Copy(_))));
    a.launcher_key(0x09, false, false); // around to All
    assert_eq!(a.launcher.as_ref().unwrap().filter, Filter::All);
    a.launcher_key(0x09, false, true); // Shift+Tab: back to Web
    assert_eq!(a.launcher.as_ref().unwrap().filter, Filter::Web);
    // a click on a chip does the same
    launcher::launcher_render(&mut a);
    let (cx, cw) = a.launcher.as_ref().unwrap().chip_rects()[1];
    a.launcher_click(cx + cw / 2.0, launcher::CHIP_Y + 5.0);
    assert_eq!(a.launcher.as_ref().unwrap().filter, Filter::Apps);
}

#[test]
fn enter_opens_the_chosen_app_and_remembers_it() {
    let mut a = test_app(1.0);
    launcher_apps();
    launcher::done();
    a.launcher_toggle();
    type_in(&mut a, "note");
    assert_eq!(a.launcher.as_ref().unwrap().hits[0].title, "Notes");
    a.launcher_key(0x28, false, false); // down: Notepad
    a.launcher_char(13);
    assert_eq!(launcher::done(), ["open:C:/Start/Notepad.lnk"]);
    assert!(a.launcher.is_none(), "it closes after running");
    assert_eq!(a.launcher_freq.count("Notepad"), 1);
    // next time, with no text, it is offered first
    a.launcher_toggle();
    assert_eq!(a.launcher.as_ref().unwrap().hits[0].title, "Notepad");
    type_in(&mut a, "no");
    assert_eq!(a.launcher.as_ref().unwrap().hits[0].title, "Notepad", "and ahead of Notes");
}

#[test]
fn the_arrows_move_the_selection_and_the_list_scrolls_with_it() {
    let mut a = test_app(1.0);
    launcher::set_test_apps((0..9).map(|i| (format!("App {i}"), format!("{i}.lnk"))).collect());
    a.launcher_toggle();
    type_in(&mut a, "app");
    let n = a.launcher.as_ref().unwrap().hits.len();
    assert_eq!(n, 8);
    assert_eq!(a.launcher.as_ref().unwrap().first(), 0);
    for _ in 0..20 {
        a.launcher_key(0x28, false, false);
    }
    let l = a.launcher.as_ref().unwrap();
    assert_eq!(l.sel, n - 1, "stops at the last one");
    assert_eq!(l.first(), n - launcher::VISIBLE, "the selected row is on the canvas");
    for _ in 0..20 {
        a.launcher_key(0x26, false, false);
    }
    assert_eq!(a.launcher.as_ref().unwrap().sel, 0);
    assert!(!a.launcher_key(0x41, false, false), "other keys are not used");
    // editing keys
    a.launcher_key(0x24, false, false); // Home
    a.launcher_key(0x2E, false, false); // Delete the first letter
    assert_eq!(a.launcher.as_ref().unwrap().field.text(), "pp");
    a.launcher_char(8); // Backspace at the start: nothing
    assert_eq!(a.launcher.as_ref().unwrap().field.text(), "pp");
    // Ctrl+Backspace (127) and Ctrl+Delete remove whole words
    a.launcher_key(0x23, false, false); // End
    a.launcher_char(' ' as u32);
    type_in(&mut a, "one two");
    a.launcher_char(127);
    assert_eq!(a.launcher.as_ref().unwrap().field.text(), "pp one ");
    a.launcher_key(0x24, false, false);
    a.launcher_key(0x2E, true, false);
    assert_eq!(a.launcher.as_ref().unwrap().field.text(), " one ");
}

#[test]
fn a_calculation_is_copied_and_the_web_row_opens_a_search() {
    let mut a = test_app(1.0);
    launcher_apps();
    launcher::done();
    sys::opened();
    a.launcher_toggle();
    type_in(&mut a, "2+2*3");
    a.launcher_char(13);
    assert_eq!(launcher::done(), ["copy:8"]);
    assert_eq!(a.launcher_freq.count("= 8"), 0, "results are not remembered");
    a.launcher_toggle();
    type_in(&mut a, "rust lang");
    let n = a.launcher.as_ref().unwrap().hits.len();
    a.launcher_key(0x28, false, false);
    assert_eq!(a.launcher.as_ref().unwrap().sel, n - 1.min(n), "the web row is the only result");
    a.launcher_char(13);
    assert_eq!(sys::opened(), ["https://www.google.com/search?q=rust+lang"]);
    // a typed address is opened as it is
    a.launcher_toggle();
    type_in(&mut a, "example.com");
    a.launcher_char(13);
    assert_eq!(sys::opened(), ["https://example.com"]);
}

#[test]
fn clicking_a_result_runs_it_and_a_click_elsewhere_does_nothing() {
    let mut a = test_app(1.0);
    launcher_apps();
    launcher::done();
    a.launcher_toggle();
    type_in(&mut a, "calc");
    a.launcher_click(100.0, 20.0);
    assert!(a.launcher.is_some() && launcher::done().is_empty(), "a click on the input does not run anything");
    assert_eq!(a.launcher_cursor(100.0, 20.0), 2, "an I-beam over the input");
    assert_eq!(a.launcher_cursor(100.0, launcher::ROWS_Y + 5.0), 1, "a hand over a result");
    a.launcher_click(100.0, launcher::ROWS_Y + 5.0);
    assert_eq!(launcher::done(), ["open:C:/Start/Calculator.lnk"]);
    assert!(a.launcher.is_none());
}

#[test]
fn commands_run_from_the_launcher() {
    let mut a = test_app(1.0);
    launcher_apps();
    a.launcher_toggle();
    type_in(&mut a, "do not dist");
    assert_eq!(a.launcher.as_ref().unwrap().hits[0].act, launcher::Act::Cmd(launcher::Cmd::Dnd));
    assert!(!a.cfg.dnd);
    a.launcher_char(13);
    assert!(a.cfg.dnd, "Do Not Disturb is on");
    a.cfg.dnd = false;
    // a slide by name
    a.launcher_toggle();
    type_in(&mut a, "water");
    a.launcher_char(13);
    assert_eq!(a.cur_id(), SlideId::Water);
    assert!(a.expanded(), "the slide is shown for a while");
    assert!(a.launcher.is_none());
}

#[test]
fn the_lyrics_view_shows_a_hand_over_its_buttons() {
    let mut a = test_app(1.0);
    open_slide(&mut a, SlideId::Music);
    a.lyric_mode = true;
    a.media.title = "Song".into();
    a.media.dur = 200;
    let hand = |a: &App, x: f32, y: f32| a.cursor_kind(x, y) == 1;
    assert!(hand(&a, lyricview::X_PIN, lyricview::Y_PIN), "the pin");
    assert!(hand(&a, LX + 14.0, lyricview::LM_CY), "the lyrics button");
    assert!(hand(&a, LX + 100.0, lyricview::LM_CY), "play");
    assert!(!hand(&a, LX + 60.0, 4.0), "empty space is an arrow");
}

#[test]
fn the_same_text_with_other_line_endings_is_one_entry() {
    let mut h = clipboard::History::default();
    let t0 = Instant::now();
    assert!(h.push("one\r\ntwo", t0));
    assert!(!h.push("one\ntwo", t0), "copied back with other line ends: nothing new");
    assert!(!h.push("one\r\ntwo", t0));
    assert_eq!(h.len(), 1);
}

#[test]
fn snap_launcher_do_not_disturb_icon() {
    for s in SCALES {
        launcher_shot("launcher-dnd-icon", s, |a| type_in(a, "do not"));
    }
}

#[test]
fn the_shortcuts_page_lists_every_hotkey_and_dims_the_ones_that_are_off() {
    let mut cfg = settings::Settings::default();
    let g = settingswin::shortcut_groups(&cfg);
    let flat: Vec<_> = g.iter().flat_map(|(_, r)| r.iter()).collect();
    assert!(flat.iter().all(|r| r.2), "all on by default");
    for k in ["Space", "M", "D", "H"] {
        assert!(flat.iter().any(|r| r.1.contains(&k)), "{k} is listed");
    }
    cfg.launcher = false;
    cfg.dnd_hotkey = false;
    let off: Vec<_> = settingswin::shortcut_groups(&cfg).into_iter().flat_map(|(_, r)| r).filter(|r| !r.2).map(|r| r.1.last().copied().unwrap()).collect();
    assert_eq!(off, ["Space", "D"]);
}

#[test]
fn snap_shortcuts_page() {
    let a = sw_shot("settingswin-shortcuts", page(SECS_SHORTCUTS));
    assert!(settingswin::cut(&a).is_empty(), "cut: {:?}", settingswin::cut(&a));
    let _lang = i18n::restore_on_drop();
    let a = sw_shot("id-settingswin-shortcuts", |a| {
        a.cfg.lang = i18n::ID;
        i18n::set(i18n::ID);
        a.sw_show_page(SECS_SHORTCUTS);
    });
    assert!(settingswin::cut(&a).is_empty(), "cut (id): {:?}", settingswin::cut(&a));
}

const SECS_SHORTCUTS: usize = 9;
