// All AppKit and WebKit callbacks run on the main thread. The application owns
// one window for its lifetime. The content view owns its controls and web view.
#![allow(unexpected_cfgs, deprecated)]
#[macro_use]
extern crate objc;
use block::{Block, ConcreteBlock};
use cocoa_foundation::{
    base::{id, nil, BOOL, NO, YES},
    foundation::{NSPoint, NSRect, NSSize, NSString},
};
use objc::{
    declare::ClassDecl,
    runtime::{Object, Protocol, Sel},
};
use policy::*;
use serde_json::{json, Value};
use std::{
    cell::{Cell, RefCell},
    ffi::CStr,
};
mod lifecycle;
mod policy;
mod ui;
mod web;
#[link(name = "AppKit", kind = "framework")]
#[link(name = "WebKit", kind = "framework")]
extern "C" {
    fn trace_event(event: i32);
}
// objc's message macro creates a Rust reference, so never pass nil to it.
trait Receiver {
    fn absent(self) -> bool;
}
impl Receiver for id {
    fn absent(self) -> bool {
        self.is_null()
    }
}
impl Receiver for &objc::runtime::Class {
    fn absent(self) -> bool {
        false
    }
}
macro_rules! send { ($target:expr,$($a:tt)*) => {{let t=$target;if !t.absent(){let _:()=msg_send![t,$($a)*];}}} }
macro_rules! obj { ($target:expr,$($a:tt)*) => {{let t=$target;if t.absent(){nil}else{let result:id=msg_send![t,$($a)*];result}}} }
macro_rules! yes { ($target:expr,$($a:tt)*) => {{let t=$target;!t.absent()&&{let result:BOOL=msg_send![t,$($a)*];result==YES}}} }
pub(crate) use {obj, send, yes};
unsafe fn ns(s: &str) -> id {
    obj![NSString::alloc(nil).init_str(s), autorelease]
}
unsafe fn string(o: id) -> String {
    if o == nil {
        return String::new();
    }
    let p: *const i8 = msg_send![o, UTF8String];
    if p.is_null() {
        String::new()
    } else {
        CStr::from_ptr(p).to_string_lossy().into_owned()
    }
}
unsafe fn rect(x: f64, y: f64, w: f64, h: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(w, h))
}
unsafe fn app() -> id {
    obj![class!(NSApplication), sharedApplication]
}
unsafe fn defaults() -> id {
    obj![class!(NSUserDefaults), standardUserDefaults]
}
unsafe fn flag(key: &str) -> bool {
    yes![defaults(),boolForKey:ns(key)]
}
unsafe fn mode() -> String {
    string(obj![defaults(),stringForKey:ns("ytzoom.mode")])
}
unsafe fn rate() -> f64 {
    let r: f64 = msg_send![defaults(),doubleForKey:ns("ytzoom.playbackRate")];
    if RATES.contains(&r) {
        r
    } else {
        1.
    }
}
const RATES: [f64; 7] = [0.5, 0.75, 1., 1.25, 1.5, 1.75, 2.];
const DARK: &str = "ytzoom.darkMode";
const PAUSE: &str = "ytzoom.pauseWhenHidden";
const FOCUS: &str = "ytzoom.focusViewing";
const IDLE: &str = "ytzoom.idleUnloadMinutes";
unsafe fn minutes() -> usize {
    if obj![defaults(),objectForKey:ns(IDLE)] == nil {
        return 5;
    }
    let m: usize = msg_send![defaults(),integerForKey:ns(IDLE)];
    if [0, 5, 15, 30].contains(&m) {
        m
    } else {
        5
    }
}
#[derive(Clone, Copy)]
struct Controls {
    delegate: id,
    window: id,
    bar: id,
    back: id,
    forward: id,
    status: id,
    progress: id,
    mode: id,
    dark: id,
    full: id,
    menu: id,
    resume: id,
}
thread_local! {
 static UI:Cell<Option<Controls>>=const{Cell::new(None)};
 static VIEW:Cell<id>=const{Cell::new(nil)};
 static SAVED:RefCell<(String,Value)>=RefCell::new((HOME.into(),Value::Null));
 static TEST:Cell<bool>=const{Cell::new(false)};
}
fn ui() -> Controls {
    UI.with(Cell::get).unwrap()
}
fn view() -> id {
    VIEW.with(Cell::get)
}
fn testing() -> bool {
    TEST.with(Cell::get)
}
unsafe fn delegate() -> id {
    let mut d = ClassDecl::new("YTZoomController", class!(NSObject)).unwrap();
    for name in [
        "NSApplicationDelegate",
        "NSWindowDelegate",
        "WKNavigationDelegate",
        "WKUIDelegate",
        "WKScriptMessageHandler",
    ] {
        if let Some(protocol) = Protocol::get(name) {
            d.add_protocol(protocol);
        }
    }
    macro_rules! method{($sel:expr,$f:path,$($ty:ty),*)=>{d.add_method($sel,$f as extern "C" fn(&Object,Sel,$($ty),*));}}
    method!(sel!(act:), ui::act, id);
    method!(sel!(windowDidResize:), ui::resize, id);
    method!(sel!(windowDidEnterFullScreen:), ui::resize, id);
    method!(sel!(windowDidExitFullScreen:), ui::resize, id);
    method!(sel!(windowDidMiniaturize:), lifecycle::changed, id);
    method!(sel!(windowDidDeminiaturize:), lifecycle::changed, id);
    method!(sel!(applicationDidHide:), lifecycle::changed, id);
    method!(sel!(applicationDidUnhide:), lifecycle::changed, id);
    method!(sel!(applicationDidBecomeActive:), lifecycle::changed, id);
    method!(sel!(windowWillClose:), lifecycle::close, id);
    d.add_method(
        sel!(applicationShouldHandleReopen:hasVisibleWindows:),
        lifecycle::reopen as extern "C" fn(&Object, Sel, id, BOOL) -> BOOL,
    );
    method!(
        sel!(observeValueForKeyPath:ofObject:change:context:),
        web::observe,
        id,
        id,
        id,
        *mut std::ffi::c_void
    );
    method!(
        sel!(webView:didStartProvisionalNavigation:),
        web::start,
        id,
        id
    );
    method!(sel!(webView:didFinishNavigation:), web::finish, id, id);
    method!(
        sel!(webView:didFailNavigation:withError:),
        web::failed,
        id,
        id,
        id
    );
    method!(
        sel!(webView:didFailProvisionalNavigation:withError:),
        web::failed,
        id,
        id,
        id
    );
    method!(
        sel!(webViewWebContentProcessDidTerminate:),
        web::terminated,
        id
    );
    method!(
        sel!(webView:decidePolicyForNavigationAction:decisionHandler:),
        web::decide,
        id,
        id,
        id
    );
    d.add_method(
        sel!(webView:createWebViewWithConfiguration:forNavigationAction:windowFeatures:),
        web::popup as extern "C" fn(&Object, Sel, id, id, id, id) -> id,
    );
    method!(
        sel!(userContentController:didReceiveScriptMessage:),
        lifecycle::message,
        id,
        id
    );
    obj![d.register(), new]
}
fn main() {
    unsafe {
        let pool = obj![class!(NSAutoreleasePool), new];
        let test = std::env::args().any(|s| s == "--self-test");
        TEST.with(|v| v.set(test));
        let a = app();
        let _: BOOL = msg_send![a,setActivationPolicy:if test{2isize}else{0isize}];
        let d = delegate();
        // Start WebKit process initialization while AppKit builds the controls.
        let browser = web::allocate(d);
        let controls = ui::build(d);
        UI.with(|u| u.set(Some(controls)));
        send![a,setDelegate:d];
        send![controls.window,setDelegate:d];
        ui::layout();
        ui::preferences();
        if !test {
            send![controls.window,makeKeyAndOrderFront:nil];
            send![a,activateIgnoringOtherApps:YES];
        }
        web::attach(browser);
        if test {
            lifecycle::after(30., || {
                eprintln!("WebKit fixture timeout");
                std::process::exit(1)
            });
        }
        send![pool, drain];
        send![a, run];
    }
}
