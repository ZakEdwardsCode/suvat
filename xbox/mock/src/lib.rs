#![no_std]
#![allow(warnings)]
extern crate alloc;
mod bindings { use alloc::string::String; use alloc::vec::Vec; include!("bindings.rs"); }
mod rt;
use alloc::{boxed::Box, format, string::String};
use bindings::*;
use core::{ffi::c_void, mem::{offset_of, transmute}, sync::atomic::{AtomicUsize as A, Ordering::SeqCst as S}};
use windows_core::*;
type P = *mut c_void;
windows_link::link!("kernel32.dll" "system" fn GetStdHandle(n: i32) -> P);
windows_link::link!("kernel32.dll" "system" fn WriteFile(h: P, b: *const u8, n: u32, w: *mut u32, o: P) -> i32);
windows_link::link!("kernel32.dll" "system" fn GetEnvironmentVariableA(n: *const u8, b: *mut u8, l: u32) -> u32);
fn log(s: &str) { unsafe { let t = format!("{s}\n"); let mut w = 0; WriteFile(GetStdHandle(-11), t.as_ptr(), t.len() as u32, &mut w, core::ptr::null_mut()); } }
fn scenario() -> u8 { unsafe { let mut b = [0u8; 8]; GetEnvironmentVariableA(b"SCENE\0".as_ptr(), b.as_mut_ptr(), 8); b[0] } }

#[repr(C)] struct Obj { vt: *const [usize; 300], tag: usize }
unsafe extern "system" fn not(_: P) -> i32 { 0x80004001u32 as i32 }
unsafe extern "system" fn ok(_: P) -> i32 { 0 }
unsafe extern "system" fn one(_: P) -> u32 { 1 }
static SETTER: A = A::new(0);
fn obj(iid: &GUID, tag: usize) -> P {
    let mut v = [not as usize; 300];
    v[0] = qi as usize; v[1] = one as usize; v[2] = one as usize;
    fill(iid, tag, &mut v);
    Box::into_raw(Box::new(Obj { vt: Box::into_raw(Box::new(v)), tag })) as P
}
unsafe extern "system" fn qi(this: P, iid: *const GUID, out: *mut P) -> i32 {
    let i = &*iid;
    if *i == GUID::from_u128(0x00000003_0000_0000_c000_000000000046) { *out = core::ptr::null_mut(); return 0x80004002u32 as i32; }
    *out = obj(i, (*(this as *const Obj)).tag); 0
}
macro_rules! set { ($v:ident, $t:ident, $f:ident, $x:expr) => { $v[offset_of!($t, $f) / 8] = $x as usize; } }
macro_rules! give { ($i:ty) => {{ unsafe extern "system" fn f(_: P, o: *mut P) -> i32 { *o = obj(&<$i as Interface>::IID, 0); 0 } f }} }
const ENV: usize = 1; const CTL: usize = 2;
static FAILED: A = A::new(0); static MSG: A = A::new(0); static SIZE: A = A::new(0); static TICK: A = A::new(0); static KIND: A = A::new(0); static POSTS: A = A::new(0); static TEXT: A = A::new(0);
fn keep(slot: &A, h: P) { unsafe { let f: unsafe extern "system" fn(P) -> u32 = transmute((*(*(h as *const *const [usize; 4])))[1]); f(h); } slot.store(h as usize, S); }
fn raise(slot: &A, args: P) { let h = slot.load(S) as P; if h.is_null() { log("  !! nobody listening"); return; } unsafe { let f: unsafe extern "system" fn(P, P, P) -> i32 = transmute((*(*(h as *const *const [usize; 4])))[3]); let r = f(h, obj(&IInspectable::IID, 0), args); if r != 0 { log(&format!("  !! handler said {r:x}")); } } }
fn s(h: P) -> String { unsafe { let h: &HSTRING = transmute(&h); h.to_string_lossy() } }
fn hs(t: &str) -> P { unsafe { transmute(HSTRING::from(t)) } }

unsafe extern "system" fn run(_: P, src: P) -> i32 {
    static RUNS: A = A::new(0);
    if scenario() == b'6' && RUNS.fetch_add(1, S) == 0 { log("console: refuses the first thread"); return 0x8001010Eu32 as i32; }
    log("console: Run");
    let src: Ref<IFrameworkViewSource> = transmute(src);
    let view = src.as_ref().unwrap().CreateView().unwrap();
    let av: CoreApplicationView = CoreApplicationView::from_raw(obj(&ICoreApplicationView::IID, 0));
    let w: CoreWindow = CoreWindow::from_raw(obj(&ICoreWindow::IID, 0));
    view.Initialize(&av).unwrap(); view.SetWindow(&w).unwrap(); view.Load("").unwrap();
    let r = view.Run(); log(&format!("console: view.Run ended {:?}", r.is_ok())); 0
}
unsafe extern "system" fn on(_: P, h: P, t: *mut i64) -> i32 { *t = 1; 0 }
unsafe extern "system" fn on_failed(_: P, h: P, t: *mut i64) -> i32 { keep(&FAILED, h); *t = 2; 0 }
unsafe extern "system" fn on_msg(_: P, h: P, t: *mut i64) -> i32 { keep(&MSG, h); *t = 3; 0 }
unsafe extern "system" fn on_size(_: P, h: P, t: *mut i64) -> i32 { keep(&SIZE, h); *t = 4; 0 }
unsafe extern "system" fn bounds(_: P, r: *mut Rect) -> i32 { *r = Rect { x: 0.0, y: 0.0, width: 1920.0, height: 1080.0 }; 0 }
unsafe extern "system" fn yes(_: P, r: *mut bool) -> i32 { *r = true; 0 }
unsafe extern "system" fn arg1(_: P, v: u8, r: *mut bool) -> i32 { *r = true; 0 }
unsafe extern "system" fn arg1i(_: P, v: i32, r: *mut bool) -> i32 { log(&format!("app: bounds mode {v}")); *r = true; 0 }
unsafe extern "system" fn tick(_: P, _o: i32) -> i32 {
    let n = TICK.fetch_add(1, S);
    let say = |t: &'static str| { TEXT.store(t.as_ptr() as usize, S); KIND.store(t.len(), S); raise(&MSG, obj(&ICoreWebView2WebMessageReceivedEventArgs::IID, 0)); };
    let die = |k: i32| { KIND.store(k as usize, S); log(&format!("console: engine part {k} dies")); raise(&FAILED, obj(&ICoreWebView2ProcessFailedEventArgs::IID, 0)); };
    if scenario() == b'5' && n == 30 { log("console: the app is killed while loading"); rt::exit(9) }
    if scenario() == b'2' { if n > 60 { log("test over"); rt::exit(0) } return 0; }
    if scenario() == b'3' { if n > 40 && n % 40 == 0 { die(1); } if n > 520 { log("test over"); rt::exit(0) } return 0; }
    match n { 20 => { log("game: ready"); say("ready") } 30 => say("playing"), 40 => { log("game: rumble"); say("r 500 400 0 250 40") } 90 => { log("console: window size changed"); raise(&SIZE, obj(&IInspectable::IID, 0)) }
        120 => die(6), 150 => say("ready"), 180 => say("rubbish from a page"), 200 => die(0), 260 => { say("ready") } 300 => { log(&format!("controller updates sent: {}", POSTS.load(S))); log("test over"); rt::exit(0) } _ => {} }
    0
}
unsafe extern "system" fn status(_: P, r: *mut i32) -> i32 { *r = if scenario() == b'2' { 3 } else { 1 }; 0 }
unsafe extern "system" fn env_result(_: P, o: *mut P) -> i32 { if scenario() == b'2' { return 0x80070002u32 as i32; } *o = obj(&ICoreWebView2Environment::IID, 0); 0 }
unsafe extern "system" fn ctl_result(_: P, o: *mut P) -> i32 { *o = obj(&ICoreWebView2Controller::IID, 0); 0 }
unsafe extern "system" fn mk_env(_: P, a: P, b: P, opt: P, o: *mut P) -> i32 { log("app: start engine"); *o = obj(&IUnknown::IID, ENV); 0 }
unsafe extern "system" fn mk_ctl(_: P, w: P, o: *mut P) -> i32 { log("app: open engine in the window"); *o = obj(&IUnknown::IID, CTL); 0 }
unsafe extern "system" fn from_win(_: P, w: P, o: *mut P) -> i32 { *o = obj(&IUnknown::IID, 0); 0 }
unsafe extern "system" fn nav(_: P, u: P) -> i32 { log(&format!("app: go to {}", s(u))); 0 }
unsafe extern "system" fn map(_: P, h: P, f: P, k: i32) -> i32 { log(&format!("app: {} is {} ({k})", s(h), s(f))); 0 }
unsafe extern "system" fn args(_: P, h: P) -> i32 { log(&format!("app: engine options {}", s(h))); 0 }
unsafe extern "system" fn post(_: P, j: P) -> i32 { let n = POSTS.fetch_add(1, S); if n < 3 { log(&format!("app: controller {}", s(j))); } 0 }
unsafe extern "system" fn set_bounds(_: P, r: Rect) -> i32 { log(&format!("app: game fills {}x{}", r.width, r.height)); 0 }
unsafe extern "system" fn kind(_: P, r: *mut i32) -> i32 { *r = KIND.load(S) as i32; 0 }
unsafe extern "system" fn text(_: P, o: *mut P) -> i32 { *o = hs(core::str::from_utf8_unchecked(core::slice::from_raw_parts(TEXT.load(S) as *const u8, KIND.load(S)))); 0 }
unsafe extern "system" fn path(_: P, o: *mut P) -> i32 { *o = hs("Z:\\tmp\\notes"); 0 }
unsafe extern "system" fn pads(_: P, o: *mut P) -> i32 { *o = obj(&IUnknown::IID, 9); 0 }
unsafe extern "system" fn size1(_: P, o: *mut u32) -> i32 { *o = 1; 0 }
unsafe extern "system" fn at(_: P, i: u32, o: *mut P) -> i32 { *o = obj(&IGamepad::IID, 0); 0 }
unsafe extern "system" fn reading(_: P, r: *mut GamepadReading) -> i32 { *r = core::mem::zeroed(); (*r).buttons = GamepadButtons(4); (*r).right_trigger = 0.75; (*r).left_thumbstick_x = -0.5; (*r).left_thumbstick_y = 0.25; 0 }
unsafe extern "system" fn vib(_: P, v: GamepadVibration) -> i32 { log(&format!("app: rumble {} {} {} {}", v.left_motor, v.right_motor, v.left_trigger, v.right_trigger)); 0 }
unsafe extern "system" fn dialog(_: P, c: P, t: P, o: *mut P) -> i32 { log(&format!("app: message on screen: {}", s(c).replace('\n', " / "))); *o = obj(&IMessageDialog::IID, 0); 0 }
unsafe extern "system" fn show(_: P, o: *mut P) -> i32 { *o = obj(&IUnknown::IID, CTL); 0 }
unsafe extern "system" fn activate(this: P, o: *mut P) -> i32 { *o = obj(&IInspectable::IID, 0); 0 }

unsafe extern "system" fn set_size(_: P, v: windows_numerics::Vector2) -> i32 { log(&format!("app: layer {}x{}", v.x, v.y)); 0 }
unsafe extern "system" fn ok1(_: P, a: P) -> i32 { 0 }
unsafe extern "system" fn comp_ctl(_: P, w: P, o: *mut P) -> i32 { log("app: open engine in a layer"); *o = obj(&IUnknown::IID, CTL); 0 }
unsafe extern "system" fn comp_result(_: P, o: *mut P) -> i32 { *o = obj(&ICoreWebView2CompositionController::IID, 0); 0 }
unsafe extern "system" fn limit(_: P, o: *mut u64) -> i32 { *o = if scenario() == b'4' { 1000 << 20 } else { 5000 << 20 }; 0 }
unsafe extern "system" fn ver(_: P, o: *mut P) -> i32 { *o = hs("149.0 test"); 0 }
unsafe extern "system" fn folder(_: P, o: *mut P) -> i32 { *o = hs("Z:\\tmp\\notes"); 0 }
fn fill(i: &GUID, tag: usize, v: &mut [usize; 300]) {
    if tag == ENV || tag == CTL { v[8] = if tag == ENV { env_result as usize } else { comp_result as usize }; v[7] = status as usize; return; }
    if tag == 9 { v[6] = at as usize; v[7] = size1 as usize; return; }
    if *i == GUID::from_u128(0x00000035_0000_0000_c000_000000000046) { v[6] = activate as usize; }
    if *i == ICoreApplication::IID { set!(v, ICoreApplication_Vtbl, Run, run); }
    if *i == ICoreApplicationView::IID { set!(v, ICoreApplicationView_Vtbl, Activated, on); }
    if *i == ICoreWindow::IID { set!(v, ICoreWindow_Vtbl, Dispatcher, give!(ICoreDispatcher)); set!(v, ICoreWindow_Vtbl, Bounds, bounds); set!(v, ICoreWindow_Vtbl, Visible, yes); set!(v, ICoreWindow_Vtbl, Activate, ok); set!(v, ICoreWindow_Vtbl, SizeChanged, on_size); set!(v, ICoreWindow_Vtbl, SetPointerCursor, ok); }
    if *i == ICoreDispatcher::IID { set!(v, ICoreDispatcher_Vtbl, ProcessEvents, tick); }
    if *i == IApplicationViewScalingStatics::IID { set!(v, IApplicationViewScalingStatics_Vtbl, TrySetDisableLayoutScaling, arg1); }
    if *i == IApplicationViewStatics2::IID { set!(v, IApplicationViewStatics2_Vtbl, GetForCurrentView, give!(IApplicationView)); }
    if *i == IApplicationView2::IID { set!(v, IApplicationView2_Vtbl, SetDesiredBoundsMode, arg1i); }
    if *i == ISystemNavigationManagerStatics::IID { set!(v, ISystemNavigationManagerStatics_Vtbl, GetForCurrentView, give!(ISystemNavigationManager)); }
    if *i == ISystemNavigationManager::IID { set!(v, ISystemNavigationManager_Vtbl, BackRequested, on); }
    if *i == ICoreWebView2EnvironmentOptions::IID { set!(v, ICoreWebView2EnvironmentOptions_Vtbl, SetAdditionalBrowserArguments, args); }
    if *i == ICoreWebView2EnvironmentStatics::IID { set!(v, ICoreWebView2EnvironmentStatics_Vtbl, CreateWithOptionsAsync, mk_env); }
    if *i == ICoreWebView2ControllerWindowReferenceStatics::IID { set!(v, ICoreWebView2ControllerWindowReferenceStatics_Vtbl, CreateFromCoreWindow, from_win); }
    if *i == ICoreWebView2Environment::IID { set!(v, ICoreWebView2Environment_Vtbl, CreateCoreWebView2ControllerAsync, mk_ctl); }
    if *i == ICoreWebView2Controller::IID { set!(v, ICoreWebView2Controller_Vtbl, CoreWebView2, give!(ICoreWebView2)); set!(v, ICoreWebView2Controller_Vtbl, SetBounds, set_bounds); set!(v, ICoreWebView2Controller_Vtbl, SetIsVisible, ok); set!(v, ICoreWebView2Controller_Vtbl, MoveFocus, ok); }
    if *i == ICoreWebView2::IID { set!(v, ICoreWebView2_Vtbl, Settings, give!(ICoreWebView2Settings)); set!(v, ICoreWebView2_Vtbl, ProcessFailed, on_failed); set!(v, ICoreWebView2_Vtbl, WebMessageReceived, on_msg); set!(v, ICoreWebView2_Vtbl, Navigate, nav); set!(v, ICoreWebView2_Vtbl, PostWebMessageAsJson, post); }
    if *i == ICoreWebView2_3::IID { set!(v, ICoreWebView2_3_Vtbl, SetVirtualHostNameToFolderMapping, map); }
    if *i == ICoreWebView2ProcessFailedEventArgs::IID { set!(v, ICoreWebView2ProcessFailedEventArgs_Vtbl, ProcessFailedKind, kind); }
    if *i == ICoreWebView2WebMessageReceivedEventArgs::IID { set!(v, ICoreWebView2WebMessageReceivedEventArgs_Vtbl, TryGetWebMessageAsString, text); }
    if *i == ICompositor::IID { set!(v, ICompositor_Vtbl, CreateTargetForCurrentView, give!(ICompositionTarget)); set!(v, ICompositor_Vtbl, CreateContainerVisual, give!(IContainerVisual)); }
    if *i == IContainerVisual::IID { set!(v, IContainerVisual_Vtbl, Children, give!(IVisualCollection)); }
    if *i == IVisualCollection::IID { set!(v, IVisualCollection_Vtbl, InsertAtTop, ok1); }
    if *i == ICompositionTarget::IID { set!(v, ICompositionTarget_Vtbl, SetRoot, ok1); }
    if *i == IVisual::IID { set!(v, IVisual_Vtbl, SetSize, set_size); }
    if *i == ICoreWebView2CompositionController::IID { set!(v, ICoreWebView2CompositionController_Vtbl, SetRootVisualTarget, ok1); }
    if *i == ICoreWebView2Environment3::IID { set!(v, ICoreWebView2Environment3_Vtbl, CreateCoreWebView2CompositionControllerAsync, comp_ctl); }
    if *i == ICoreWebView2EnvironmentStatics::IID { set!(v, ICoreWebView2EnvironmentStatics_Vtbl, GetAvailableBrowserVersionString, ver); }
    if *i == IMemoryManagerStatics::IID { set!(v, IMemoryManagerStatics_Vtbl, AppMemoryUsageLimit, limit); }
    if *i == IApplicationDataStatics::IID { set!(v, IApplicationDataStatics_Vtbl, Current, give!(IApplicationData)); }
    if *i == IApplicationData::IID { set!(v, IApplicationData_Vtbl, LocalFolder, give!(IStorageFolder)); }
    if *i == IPackageStatics::IID { set!(v, IPackageStatics_Vtbl, Current, give!(IPackage)); }
    if *i == IPackage::IID { set!(v, IPackage_Vtbl, InstalledLocation, give!(IStorageFolder)); }
    if *i == IStorageItem::IID { set!(v, IStorageItem_Vtbl, Path, path); }
    if *i == IGamepadStatics::IID { set!(v, IGamepadStatics_Vtbl, Gamepads, pads); }
    if *i == IGamepad::IID { set!(v, IGamepad_Vtbl, GetCurrentReading, reading); set!(v, IGamepad_Vtbl, SetVibration, vib); }
    if *i == IMessageDialogFactory::IID { set!(v, IMessageDialogFactory_Vtbl, CreateWithTitle, dialog); }
    if *i == IMessageDialog::IID { set!(v, IMessageDialog_Vtbl, ShowAsync, show); }
}
windows_link::link!("kernel32.dll" "system" fn LoadLibraryA(n: *const u8) -> P);
windows_link::link!("kernel32.dll" "system" fn GetProcAddress(m: P, n: *const u8) -> P);
#[no_mangle] unsafe extern "system" fn Make(out: *mut P) -> i32 { *out = obj(&GUID::from_u128(0x00000035_0000_0000_c000_000000000046), 0); 0 }
// every copy of this file hands over to one of them, so they share their listeners
#[no_mangle] unsafe extern "system" fn DllGetActivationFactory(name: P, out: *mut P) -> i32 { let f: unsafe extern "system" fn(*mut P) -> i32 = transmute(GetProcAddress(LoadLibraryA(b"mockhub.dll\0".as_ptr()), b"Make\0".as_ptr())); f(out) }
