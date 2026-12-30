//! SUVAT for Xbox: a full-screen page with the game's own files in it, and the controller read straight from the console.
//! No C runtime and no other libraries: it only asks for system files a Series S is known to have (see ../console-files.txt).
//! SPDX-License-Identifier: AGPL-3.0-or-later
#![no_std]
#![no_main]
#![windows_subsystem = "windows"]
extern crate alloc;
#[allow(warnings)]
mod bindings {
    use alloc::string::String;
    use alloc::vec::Vec;
    include!("bindings.rs");
}
mod rt;
use alloc::{format, rc::Rc, string::String, vec::Vec};
use bindings::*;
use core::cell::{Cell, RefCell};
use windows_core::*;
use windows_future::{AsyncStatus, IAsyncOperation};

/** .example is never looked up on the internet, which would cost two seconds a file */
const HOST: &str = "suvat.example";
/** The chip is ours alone: let the picture use it, and don't take a long load for a hang. Seen working on a Series S */
const ENGINE_ARGS: &str = "--disable-domain-blocking-for-3d-apis --disable-gpu-watchdog --disable-gpu-process-crash-limit --ignore-gpu-blocklist --force-gpu-mem-available-mb=3072 --force_high_performance_gpu --autoplay-policy=no-user-gesture-required";

// ---- Notes on how far it got. They stay on the console, in the app's own folder
struct Notes(core::cell::UnsafeCell<String>);
unsafe impl Sync for Notes {}
static NOTES: Notes = Notes(core::cell::UnsafeCell::new(String::new()));
fn notes_file() -> &'static str { unsafe { &*NOTES.0.get() } }
pub fn note(s: &str) { let p = notes_file(); if !p.is_empty() { rt::append(p, &format!("{s}\r\n"), false); } }
/** Opens this start's notes and gives back the last start's */
fn open_notes() -> String {
    let folder = || -> Result<String> { ApplicationData::Current()?.LocalFolder()?.cast::<IStorageItem>()?.Path() };
    let Ok(folder) = folder() else { return String::new() };
    let path = format!("{folder}\\steps.txt"); let last = rt::read(&path);
    rt::append(&path, "", true); unsafe { *NOTES.0.get() = path; }
    last
}

type Told<T> = core::result::Result<T, String>;
fn at<T>(what: &str, r: Result<T>) -> Told<T> { r.map_err(|e| format!("{what} ({:08X} {})", e.code().0 as u32, e.message())) }

/** Everything the window owns lives on its one thread: the console makes the view, its events and the loop all there */
struct Ui<T>(T);
unsafe impl<T> Send for Ui<T> {}
unsafe impl<T> Sync for Ui<T> {}
impl<T> core::ops::Deref for Ui<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
impl<T: Clone> Clone for Ui<T> { fn clone(&self) -> Self { Ui(self.0.clone()) } }

#[derive(Default)]
struct Shared {
    /** set by the engine's own events, acted on in the loop */
    failed: Cell<Option<i32>>,
    resized: Cell<bool>,
    rumble: Cell<Option<([f64; 4], u64)>>,
    ready: Cell<bool>,
}

/** An Xbox has no desktop windows, so the page is drawn into a layer of ours */
struct Screen { page: CoreWebView2Controller, web: CoreWebView2, layer: ContainerVisual, _root: ContainerVisual, _target: CompositionTarget, _host: CoreWebView2CompositionController }

#[implement(IFrameworkViewSource)]
struct Source;
impl IFrameworkViewSource_Impl for Source_Impl {
    fn CreateView(&self) -> Result<IFrameworkView> {
        Ok(View { window: Ui(RefCell::new(None)), keep: Ui(RefCell::new(Vec::new())), shared: Ui(Rc::new(Shared::default())) }.into())
    }
}

#[implement(IFrameworkView)]
struct View {
    window: Ui<RefCell<Option<CoreWindow>>>,
    /** event handlers stay connected for as long as these are kept */
    keep: Ui<RefCell<Vec<EventRevoker>>>,
    shared: Ui<Rc<Shared>>,
}

/** Waits for the console while still answering the window */
fn wait<T: RuntimeType + 'static>(w: &CoreWindow, op: &IAsyncOperation<T>, what: &str) -> Told<T> {
    let d = at("window", w.Dispatcher())?; let t = rt::now();
    loop {
        let _ = d.ProcessEvents(CoreProcessEventsOption::ProcessAllIfPresent);
        if at(what, op.Status())? != AsyncStatus::Started { return at(what, op.GetResults()); }
        if rt::now() - t > 60_000 { return Err(format!("{what}: no answer after a minute")); }
        rt::sleep(4);
    }
}
fn bounds(w: &CoreWindow) -> Rect {
    match w.Bounds() { Ok(b) if b.width >= 1.0 && b.height >= 1.0 => Rect { x: 0.0, y: 0.0, width: b.width, height: b.height }, _ => Rect { x: 0.0, y: 0.0, width: 1920.0, height: 1080.0 } }
}
/** MB the console gives us: 1000 as an App, 5000 as a Game */
fn room() -> u64 { MemoryManager::AppMemoryUsageLimit().unwrap_or(0) >> 20 }
fn url(drops: u32) -> String { format!("https://{HOST}/index.html?xbox=1&drop={drops}&room={}", room()) }
fn fit(w: &CoreWindow, s: &Screen) -> Result<()> {
    let b = bounds(w); s.layer.cast::<IVisual>()?.SetSize(windows_numerics::Vector2 { x: b.width, y: b.height })?; s.page.SetBounds(b)?;
    // Laid out 720 lines tall and drawn at every pixel of the TV: words are half as big again, to read from a sofa
    // If the console won't, the game still opens, with smaller words
    if let Err(e) = s.page.SetZoomFactor((b.height as f64 / 720.0).max(1.0)) { note(&format!("zoom {e}")); }
    Ok(())
}
/** A message on the TV, up until A is pressed. If even that can't be shown, stays open a while rather than vanish */
fn say(w: &CoreWindow, title: &str, text: &str) {
    note(&format!("message: {title}: {text}"));
    let shown = at("message", MessageDialog::CreateWithTitle(text, title).and_then(|m| m.ShowAsync())).and_then(|m| { let d = at("window", w.Dispatcher())?; while at("message", m.Status())? == AsyncStatus::Started { let _ = d.ProcessEvents(CoreProcessEventsOption::ProcessAllIfPresent); rt::sleep(8); } Ok(()) });
    if let Err(e) = shown { note(&e); let t = rt::now(); while rt::now() - t < 10_000 { if let Ok(d) = w.Dispatcher() { let _ = d.ProcessEvents(CoreProcessEventsOption::ProcessAllIfPresent); } rt::sleep(16); } }
}

impl IFrameworkView_Impl for View_Impl {
    fn Initialize(&self, view: Ref<CoreApplicationView>) -> Result<()> {
        note("initialise");
        if let Some(v) = view.as_ref() {
            let r = v.Activated(|_, _| { if let Ok(w) = CoreWindow::GetForCurrentThread() { let _ = w.Activate(); } })?;
            self.keep.borrow_mut().push(r);
        }
        // One pixel of the game is one pixel of the TV
        let _ = ApplicationViewScaling::TrySetDisableLayoutScaling(true);
        Ok(())
    }
    fn SetWindow(&self, window: Ref<CoreWindow>) -> Result<()> { *self.window.borrow_mut() = window.as_ref().cloned(); Ok(()) }
    fn Load(&self, _: &HSTRING) -> Result<()> { Ok(()) }
    fn Run(&self) -> Result<()> {
        note("run");
        let w = CoreWindow::GetForCurrentThread().or_else(|e| self.window.borrow().clone().ok_or(e))?;
        if let Err(e) = w.Activate() { note(&format!("activate {e}")); }
        if let Ok(v) = ApplicationView::GetForCurrentView().and_then(|v| v.cast::<IApplicationView2>()) { let _ = v.SetDesiredBoundsMode(ApplicationViewBoundsMode::UseCoreWindow); }
        // B is a button in the game. Left alone, the console takes it as "leave the app"
        if let Ok(r) = SystemNavigationManager::GetForCurrentView().and_then(|n| n.BackRequested(|_, e| { if let Some(e) = e.as_ref() { let _ = e.SetHandled(true); } })) { self.keep.borrow_mut().push(r); }
        let s = self.shared.clone();
        if let Ok(r) = w.SizeChanged(move |_, _| s.resized.set(true)) { self.keep.borrow_mut().push(r); }
        let b = bounds(&w); note(&format!("window {}x{}, room {} MB", b.width, b.height, room()));
        let last = LAST.take();
        if !last.is_empty() && !last.contains("playing") && !last.contains("left by the player") { say(&w, "SUVAT closed early last time", &format!("Send a photo of this. Press A to try again.\n\n{}", last.trim())); }
        if (1..2000).contains(&room()) { say(&w, "Set SUVAT to Game", "It's set to App, which gives it a fifth of the memory. In Dev Home, highlight SUVAT, press View, choose View details, and change App type to Game."); }

        let (mut drops, mut quiet_at, mut pads) = (0u32, 0u64, Pads::default());
        loop {
            self.shared.ready.set(false); self.shared.failed.set(None);
            match self.open(&w, drops) {
                Ok(s) => self.play(&w, &s, &mut drops, &mut quiet_at, &mut pads)?,
                Err(e) => say(&w, "SUVAT didn't open", &format!("Send a photo of this. Press A to try again.\n\n{e}")),
            }
            rt::sleep(1000);
        }
    }
    fn Uninitialize(&self) -> Result<()> { Ok(()) }
}

impl View_Impl {
    fn open(&self, w: &CoreWindow, drops: u32) -> Told<Screen> {
        let art = at("drawing", Compositor::new())?;
        let target = at("target", art.CreateTargetForCurrentView())?;
        let (root, layer) = (at("root", art.CreateContainerVisual())?, at("layer", art.CreateContainerVisual())?);
        at("layers", root.Children().and_then(|k| k.InsertAtTop(&layer)))?;
        at("set root", target.SetRoot(&root))?;
        note("layers ready");
        note(&match CoreWebView2Environment::GetAvailableBrowserVersionString() { Ok(v) => format!("engine {v}"), Err(e) => format!("engine missing {e}") });
        let o = at("options", CoreWebView2EnvironmentOptions::new())?;
        at("options", o.SetAdditionalBrowserArguments(ENGINE_ARGS))?;
        let env = wait(w, &at("engine", CoreWebView2Environment::CreateWithOptionsAsync("", "", &o))?, "engine")?;
        note("engine started");
        let parent = at("window", CoreWebView2ControllerWindowReference::CreateFromCoreWindow(w))?;
        let env3 = at("engine view", env.cast::<ICoreWebView2Environment3>())?;
        let host = wait(w, &at("engine view", env3.CreateCoreWebView2CompositionControllerAsync(&parent))?, "engine view")?;
        note("view made");
        at("join", host.SetRootVisualTarget(&layer))?;
        let page: CoreWebView2Controller = at("controller", host.cast())?;
        let web = at("page", page.CoreWebView2())?;
        let s = Screen { page, web, layer, _root: root, _target: target, _host: host };
        let _ = s.page.cast::<ICoreWebView2Controller2>().and_then(|c| c.SetDefaultBackgroundColor(Color { a: 255, r: 8, g: 9, b: 13 }));
        at("size", fit(w, &s))?;
        at("show", s.page.SetIsVisible(true))?;
        if let Ok(q) = s.web.Settings() {
            let _ = q.SetAreDefaultContextMenusEnabled(false);
            let _ = q.SetIsStatusBarEnabled(false);
            let _ = q.SetIsZoomControlEnabled(false);
            let _ = q.cast::<ICoreWebView2Settings3>().and_then(|q| q.SetAreBrowserAcceleratorKeysEnabled(false));
        }
        let folder = at("files", Package::Current().and_then(|p| p.InstalledLocation()).and_then(|f| f.cast::<IStorageItem>()).and_then(|f| f.Path()))?;
        at("files", s.web.cast::<ICoreWebView2_3>().and_then(|v| v.SetVirtualHostNameToFolderMapping(HOST, &format!("{folder}\\game"), CoreWebView2HostResourceAccessKind::Allow)))?;
        let h = self.shared.clone();
        let a = at("events", s.web.ProcessFailed(move |_, e| { if let Some(k) = e.as_ref().and_then(|e| e.ProcessFailedKind().ok()) { note(&format!("engine part {} failed", k.0)); h.failed.set(Some(k.0)); } }))?;
        let h = self.shared.clone();
        let b = at("events", s.web.WebMessageReceived(move |_, e| {
            let Some(m) = e.as_ref().and_then(|e| e.TryGetWebMessageAsString().ok()) else { return };
            if m == "ready" { note("page ready"); h.ready.set(true); return; }
            // "r strong weak left right ms", each motor in thousandths
            let Some(m) = m.strip_prefix("r ") else { return };
            let mut n = m.split(' ').map(|x| x.parse::<u32>().unwrap_or(0)); let mut v = [0.0; 4];
            for x in &mut v { *x = (n.next().unwrap_or(0).min(1000) as f64) / 1000.0; }
            h.rumble.set(Some((v, n.next().unwrap_or(0).min(5000) as u64)));
        }))?;
        self.keep.borrow_mut().extend([a, b]);
        at("open the game", s.web.Navigate(&url(drops)))?;
        let _ = s.page.MoveFocus(CoreWebView2MoveFocusReason::Programmatic);
        note("page asked for");
        Ok(s)
    }

    /** Until the engine has to be started again */
    fn play(&self, w: &CoreWindow, s: &Screen, drops: &mut u32, quiet_at: &mut u64, pads: &mut Pads) -> Result<()> {
        let d = w.Dispatcher()?; let asked = rt::now(); let (mut late, mut told, mut left) = (false, false, false);
        loop {
            // leaving by hand isn't a crash, so the next start shouldn't say it was
            if !left && !w.Visible().unwrap_or(true) { left = true; note("left by the player"); }
            if !told && self.shared.ready.get() && rt::now() - asked > 15_000 { told = true; note("playing"); }
            d.ProcessEvents(if w.Visible().unwrap_or(true) { CoreProcessEventsOption::ProcessAllIfPresent } else { CoreProcessEventsOption::ProcessOneAndAllPending })?;
            if let Some(kind) = self.shared.failed.take() {
                // The part that draws the game died: come back one step lower in quality, not again as it was
                if kind == CoreWebView2ProcessFailedKind::BrowserProcessExited.0 { *drops += 1; return Ok(()); }
                if kind == CoreWebView2ProcessFailedKind::RenderProcessExited.0 || kind == CoreWebView2ProcessFailedKind::GpuProcessExited.0 {
                    *drops += 1;
                    if *drops > 5 { say(w, "SUVAT keeps running out of room", "Restart the console, then make sure App type is set to Game. Press A to try again."); *drops = 5; }
                    self.shared.ready.set(false); let _ = s.web.Navigate(&url(*drops));
                }
            }
            if !late && !self.shared.ready.get() && rt::now() - asked > 45_000 { late = true; say(w, "The game page isn't answering", "Send a photo of this. Press A to try again."); return Ok(()); }
            if self.shared.resized.replace(false) { let _ = fit(w, s); }
            if self.shared.ready.get() { pads.send(&s.web); }
            if let Some((v, ms)) = self.shared.rumble.take() { rumble(v); *quiet_at = rt::now() + ms; }
            if *quiet_at != 0 && rt::now() >= *quiet_at { rumble([0.0; 4]); *quiet_at = 0; }
            rt::sleep(3);
        }
    }
}

fn first_pads() -> Vec<Gamepad> {
    let mut out = Vec::new();
    if let Ok(list) = Gamepad::Gamepads() {
        for i in 0..list.Size().unwrap_or(0).min(4) { if let Ok(p) = list.GetAt(i) { out.push(p); } }
    }
    out
}

fn rumble(v: [f64; 4]) {
    for p in first_pads() { let _ = p.SetVibration(GamepadVibration { left_motor: v[0], right_motor: v[1], left_trigger: v[2], right_trigger: v[3] }); }
}

/** The controllers, sent to the game when something moves and ten times a second otherwise */
#[derive(Default)]
struct Pads { last: String, at: u64 }
impl Pads {
    fn send(&mut self, web: &CoreWebView2) {
        let mut j = String::from("{\"pads\":[");
        for (i, p) in first_pads().iter().enumerate() {
            let Ok(r) = p.GetCurrentReading() else { continue };
            if i > 0 { j.push(','); }
            let k = |v: f64| (v * 10000.0) as i32;
            j.push_str(&format!("[{},{},{},{},{},{},{}]", r.buttons.0, k(r.left_trigger), k(r.right_trigger), k(r.left_thumbstick_x), k(r.left_thumbstick_y), k(r.right_thumbstick_x), k(r.right_thumbstick_y)));
        }
        j.push_str("]}");
        let now = rt::now();
        if j != self.last || now - self.at > 100 { let _ = web.PostWebMessageAsJson(&j); self.last = j; self.at = now; }
    }
}

struct Last(core::cell::UnsafeCell<String>);
unsafe impl Sync for Last {}
impl Last { fn take(&self) -> String { unsafe { core::mem::take(&mut *self.0.get()) } } fn set(&self, s: String) { unsafe { *self.0.get() = s; } } }
static LAST: Last = Last(core::cell::UnsafeCell::new(String::new()));

/** Hands over to the console, which insists the thread asking has been marked first */
fn hand_over() -> bool {
    let h = rt::init(); note(&format!("thread {h:x}"));
    let source: IFrameworkViewSource = Source.into();
    match CoreApplication::Run(&source) { Ok(()) => true, Err(e) => { note(&format!("console said no: {:08X} {}", e.code().0 as u32, e.message())); false } }
}
unsafe extern "system" fn second_try(_: *mut core::ffi::c_void) -> u32 { hand_over(); 0 }

#[no_mangle]
extern "system" fn start() -> ! {
    let h = rt::init(); // before anything else touches the system
    rt::watch();
    LAST.set(open_notes());
    note(&format!("SUVAT {} start {h:x}", env!("CARGO_PKG_VERSION")));
    // a thread already marked the other way can't be changed, so then ask from a fresh one
    if !hand_over() { rt::thread(second_try); }
    note("ended"); rt::exit(0)
}
