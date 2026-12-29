//! SUVAT for Xbox: a full-screen window with the game's own files in it, and the controller read straight from the
//! console. No C runtime and no other libraries, so it needs nothing the console doesn't already have.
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

const HOST: &str = "suvat.game";
/** Plays sound without a click first, and never drops to software drawing without saying so */
const ENGINE_ARGS: &str = "--autoplay-policy=no-user-gesture-required --ignore-gpu-blocklist --disable-background-timer-throttling --disable-renderer-backgrounding --disable-features=msSmartScreenProtection,Translate";

enum Stage {
    Start,
    Env(IAsyncOperation<CoreWebView2Environment>),
    Ctl(IAsyncOperation<CoreWebView2Controller>),
    Playing(CoreWebView2Controller, CoreWebView2),
    Stopped,
}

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

impl IFrameworkView_Impl for View_Impl {
    fn Initialize(&self, view: Ref<CoreApplicationView>) -> Result<()> {
        if let Some(v) = view.as_ref() {
            let r = v.Activated(|_, _| {
                if let Ok(w) = CoreWindow::GetForCurrentThread() { let _ = w.Activate(); }
            })?;
            self.keep.borrow_mut().push(r);
        }
        Ok(())
    }
    fn SetWindow(&self, window: Ref<CoreWindow>) -> Result<()> {
        let Some(w) = window.as_ref() else { return Ok(()) };
        // One pixel of the game is one pixel of the TV: apps get everything doubled in size unless they say no
        let _ = ApplicationViewScaling::TrySetDisableLayoutScaling(true);
        if let Ok(v) = ApplicationView::GetForCurrentView() { let _ = v.cast::<IApplicationView2>().and_then(|v| v.SetDesiredBoundsMode(ApplicationViewBoundsMode::UseCoreWindow)); }
        let _ = w.SetPointerCursor(None::<&CoreCursor>);
        let s = self.shared.clone();
        if let Ok(r) = w.SizeChanged(move |_, _| s.resized.set(true)) { self.keep.borrow_mut().push(r); }
        // B is a button in the game. Left alone, the console takes it as "leave the app"
        if let Ok(nav) = SystemNavigationManager::GetForCurrentView() {
            if let Ok(r) = nav.BackRequested(|_, e| { if let Some(e) = e.as_ref() { let _ = e.SetHandled(true); } }) { self.keep.borrow_mut().push(r); }
        }
        *self.window.borrow_mut() = Some(w.clone());
        Ok(())
    }
    fn Load(&self, _: &HSTRING) -> Result<()> { Ok(()) }
    fn Run(&self) -> Result<()> {
        let window = self.window.borrow().clone().ok_or(Error::empty())?;
        window.Activate()?;
        let dispatcher = window.Dispatcher()?;
        let mut stage = Stage::Start;
        let mut pads = Pads::default();
        let mut tries = 0u32;
        let mut drops = 0u32;
        let mut quiet_at = 0u64;
        loop {
            if window.Visible().unwrap_or(true) {
                dispatcher.ProcessEvents(CoreProcessEventsOption::ProcessAllIfPresent)?;
            } else {
                dispatcher.ProcessEvents(CoreProcessEventsOption::ProcessOneAndAllPending)?;
            }
            stage = match self.step(stage, &window, drops) {
                Ok(s) => s,
                Err((what, e)) => {
                    tries += 1;
                    if tries < 3 { rt::sleep(1200); Stage::Start } else { say(what, &e); Stage::Stopped }
                }
            };
            if let Some(kind) = self.shared.failed.take() {
                // The part that draws the game died: come back one step lower in quality rather than again as it was
                if kind == CoreWebView2ProcessFailedKind::BrowserProcessExited.0 {
                    drops += 1; tries += 1;
                    stage = if tries < 4 { rt::sleep(1200); Stage::Start } else { Stage::Stopped };
                    if matches!(stage, Stage::Stopped) { say("The game's engine kept closing", &Error::empty()); }
                } else if kind == CoreWebView2ProcessFailedKind::RenderProcessExited.0 || kind == CoreWebView2ProcessFailedKind::GpuProcessExited.0 {
                    drops += 1;
                    if let Stage::Playing(_, web) = &stage {
                        if drops < 6 { self.shared.ready.set(false); let _ = web.Navigate(&url(drops)); }
                        else { say("The game kept running out of room", &Error::empty()); stage = Stage::Stopped; }
                    }
                }
            }
            if let Stage::Playing(ctl, web) = &stage {
                if self.shared.resized.replace(false) { if let Ok(b) = window.Bounds() { let _ = ctl.SetBounds(at_origin(b)); } }
                if self.shared.ready.get() { pads.send(web); }
            }
            if let Some((v, ms)) = self.shared.rumble.take() { rumble(v); quiet_at = rt::now() + ms; }
            if quiet_at != 0 && rt::now() >= quiet_at { rumble([0.0; 4]); quiet_at = 0; }
            rt::sleep(3);
        }
    }
    fn Uninitialize(&self) -> Result<()> { Ok(()) }
}

fn at_origin(b: Rect) -> Rect { Rect { x: 0.0, y: 0.0, width: b.width, height: b.height } }
fn url(drops: u32) -> String { format!("https://{HOST}/index.html?xbox=1&drop={drops}") }

type Step = core::result::Result<Stage, (&'static str, Error)>;

impl View_Impl {
    fn step(&self, stage: Stage, window: &CoreWindow, drops: u32) -> Step {
        Ok(match stage {
            Stage::Start => {
                self.shared.ready.set(false);
                let go = || -> Result<_> {
                    let o = CoreWebView2EnvironmentOptions::new()?;
                    o.SetAdditionalBrowserArguments(ENGINE_ARGS)?;
                    CoreWebView2Environment::CreateWithOptionsAsync("", "", &o)
                };
                Stage::Env(go().map_err(|e| ("Couldn't start the game's engine", e))?)
            }
            Stage::Env(op) => {
                if op.Status().unwrap_or(AsyncStatus::Error) == AsyncStatus::Started { return Ok(Stage::Env(op)); }
                let go = || -> Result<_> {
                    let env = op.GetResults()?;
                    env.CreateCoreWebView2ControllerAsync(&CoreWebView2ControllerWindowReference::CreateFromCoreWindow(window)?)
                };
                Stage::Ctl(go().map_err(|e| ("The game's engine isn't on this console", e))?)
            }
            Stage::Ctl(op) => {
                if op.Status().unwrap_or(AsyncStatus::Error) == AsyncStatus::Started { return Ok(Stage::Ctl(op)); }
                let go = || -> Result<_> {
                    let ctl = op.GetResults()?;
                    let web = ctl.CoreWebView2()?;
                    self.set_up(window, &ctl, &web, drops)?;
                    Ok((ctl, web))
                };
                let (ctl, web) = go().map_err(|e| ("Couldn't open the game", e))?;
                Stage::Playing(ctl, web)
            }
            s => s,
        })
    }

    fn set_up(&self, window: &CoreWindow, ctl: &CoreWebView2Controller, web: &CoreWebView2, drops: u32) -> Result<()> {
        ctl.SetBounds(at_origin(window.Bounds()?))?;
        let _ = ctl.cast::<ICoreWebView2Controller2>().and_then(|c| c.SetDefaultBackgroundColor(Color { a: 255, r: 8, g: 9, b: 13 }));
        // TV-sized text, still drawn at every pixel of the screen: 1280 x 720 laid out, 1.5 pixels to each
        let _ = ctl.SetZoomFactor((window.Bounds()?.height as f64 / 720.0).clamp(1.0, 3.0));
        ctl.SetIsVisible(true)?;
        if let Ok(s) = web.Settings() {
            let _ = s.SetAreDefaultContextMenusEnabled(false);
            let _ = s.SetIsStatusBarEnabled(false);
            let _ = s.SetIsZoomControlEnabled(false);
            let _ = s.SetAreHostObjectsAllowed(false);
            let _ = s.cast::<ICoreWebView2Settings3>().and_then(|s| s.SetAreBrowserAcceleratorKeysEnabled(false));
        }
        let game = format!("{}\\game", Package::Current()?.InstalledLocation()?.cast::<IStorageItem>()?.Path()?);
        web.cast::<ICoreWebView2_3>()?.SetVirtualHostNameToFolderMapping(HOST, &game, CoreWebView2HostResourceAccessKind::Allow)?;
        let s = self.shared.clone();
        let a = web.ProcessFailed(move |_, e| { if let Some(e) = e.as_ref() { if let Ok(k) = e.ProcessFailedKind() { s.failed.set(Some(k.0)); } } })?;
        let s = self.shared.clone();
        let b = web.WebMessageReceived(move |_, e| {
            let Some(e) = e.as_ref() else { return };
            let Ok(m) = e.TryGetWebMessageAsString() else { return };
            if m == "ready" { s.ready.set(true); return; }
            // "r strong weak left right ms", each motor in thousandths
            let mut n = m.strip_prefix("r ").unwrap_or("").split(' ').map(|x| x.parse::<u32>().unwrap_or(0));
            let mut v = [0.0; 4];
            for x in &mut v { *x = (n.next().unwrap_or(0).min(1000) as f64) / 1000.0; }
            s.rumble.set(Some((v, n.next().unwrap_or(0).min(5000) as u64)));
        })?;
        self.keep.borrow_mut().extend([a, b]);
        web.Navigate(&url(drops))?;
        let _ = ctl.MoveFocus(CoreWebView2MoveFocusReason::Programmatic);
        Ok(())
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
        if j != self.last || now - self.at > 100 {
            let _ = web.PostWebMessageAsJson(&j);
            self.last = j; self.at = now;
        }
    }
}

fn say(what: &str, e: &Error) {
    if let Ok(d) = MessageDialog::CreateWithTitle(&if e.code().0 == 0 { format!("{what}. Close it and open it again.") } else { format!("{what}.\n\nCode {:08X} {}", e.code().0 as u32, e.message()) }, "SUVAT") { let _ = d.ShowAsync(); }
}

#[no_mangle]
extern "system" fn start() -> ! {
    rt::init();
    let source: IFrameworkViewSource = Source.into();
    let code = match CoreApplication::Run(&source) { Ok(()) => 0, Err(e) => e.code().0 as u32 };
    rt::exit(code)
}
