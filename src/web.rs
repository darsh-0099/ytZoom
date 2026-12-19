use super::*;
const KEYS: [&str; 5] = [
    "URL",
    "loading",
    "estimatedProgress",
    "canGoBack",
    "canGoForward",
];
const BOOT: &str = include_str!("bootstrap.js");
const PLAYER: &str = include_str!("playback.js");
const WATCH: &str = include_str!("watch.js");
const CSS:&str="ytd-moving-thumbnail-renderer,ytd-video-preview{display:none!important}@supports(content-visibility:auto){ytd-rich-item-renderer{content-visibility:auto;contain-intrinsic-size:auto 300px}ytd-comment-thread-renderer{content-visibility:auto;contain-intrinsic-size:auto 150px}}";
const ECO:&str="ytd-rich-grid-media,ytd-compact-video-renderer,ytd-guide-entry-renderer{animation-duration:0s!important;transition-duration:0s!important}";
const RULE: &str = r#"[{"trigger":{"url-filter":"^https?://i\\.ytimg\\.com/an_webp/","resource-type":["image"],"if-domain":["*youtube.com"]},"action":{"type":"block"}}]"#;
thread_local! {
 static RECREATED:Cell<bool>=const{Cell::new(false)};
 static FILTER:Cell<id>=const{Cell::new(nil)};
 static FETCHING:Cell<bool>=const{Cell::new(false)};
 static INTEGRATION:Cell<id>=const{Cell::new(nil)};
 static PENDING:Cell<bool>=const{Cell::new(false)};
 static HOME_ID:Cell<u64>=const{Cell::new(0)};
}
unsafe fn controller() -> id {
    obj![obj![view(), configuration], userContentController]
}
unsafe fn filter() {
    if view() == nil {
        return;
    }
    let ctl = controller();
    if mode() == "compatibility" && !testing() {
        return;
    }
    let rule = FILTER.with(Cell::get);
    if rule != nil {
        send![ctl,addContentRuleList:rule];
        return;
    }
    if FETCHING.with(|f| f.replace(true)) {
        return;
    }
    let store = obj![class!(WKContentRuleListStore), defaultStore];
    let key = "ytzoom-preview-images-v1";
    let lookup=ConcreteBlock::new(move |r:id,_:id|{
 if r!=nil{save_rule(r);return}
 let compile=ConcreteBlock::new(|result:id,_:id|save_rule(result)).copy();
 send![store,compileContentRuleListForIdentifier:ns(key) encodedContentRuleList:ns(RULE) completionHandler:&*compile];
 }).copy();
    send![store,lookUpContentRuleListForIdentifier:ns(key) completionHandler:&*lookup];
}
unsafe fn save_rule(rule: id) {
    FETCHING.with(|f| f.set(false));
    if rule != nil {
        FILTER.with(|f| f.set(obj![rule, retain]));
        filter()
    }
}
unsafe fn script(src: &str, time: isize) -> id {
    obj![obj![class!(WKUserScript),alloc],initWithSource:ns(src) injectionTime:time forMainFrameOnly:YES]
}
unsafe fn scripts() -> String {
    let m = mode();
    let css = match m.as_str() {
        "compatibility" => String::new(),
        "eco" => format!("{CSS}{ECO}"),
        _ => CSS.into(),
    };
    let prefs = json!({"css":css,"rate":rate(),"pauseWhenHidden":flag(PAUSE),"suppressPreviews":m!="compatibility","darkMode":flag(DARK),"focusViewing":flag(FOCUS)});
    let point = SAVED.with(|s| s.borrow().1.clone());
    let settings = format!("window.__ytzoomSettings={prefs};");
    let ctl = controller();
    send![ctl, removeAllUserScripts];
    let first = script(
        &format!("{settings}window.__ytzoomResume={point};\n{BOOT}"),
        0,
    );
    send![ctl,addUserScript:first];
    send![first, release];
    let integration=INTEGRATION.with(|i|{if i.get()==nil{i.set(script(&format!("{PLAYER}\nwindow.__ytzoom?.configure(window.__ytzoomSettings);\n{BOOT}\n{WATCH}"),1))}i.get()});
    send![ctl,addUserScript:integration];
    settings
}
pub unsafe fn configure(mode_changed: bool) {
    if view() != nil {
        let settings = scripts();
        eval(&format!(
            "{settings}window.__ytzoom?.configure(window.__ytzoomSettings)"
        ));
        if mode_changed {
            send![controller(), removeAllContentRuleLists];
            filter();
        }
    }
}
pub unsafe fn eval(s: &str) {
    if view() != nil {
        send![view(),evaluateJavaScript:ns(s) completionHandler:nil]
    }
}
pub unsafe fn url(u: id) -> String {
    string(obj![u, absoluteString])
}
pub unsafe fn address() -> String {
    let s = url(obj![view(), URL]);
    if s.is_empty() {
        SAVED.with(|a| a.borrow().0.clone())
    } else {
        s
    }
}
pub unsafe fn external(s: &str) {
    if matches!(
        url::Url::parse(s).map(|u| u.scheme().to_owned()).as_deref(),
        Ok("http" | "https")
    ) {
        let _: BOOL = msg_send![obj![class!(NSWorkspace),sharedWorkspace],openURL:obj![class!(NSURL),URLWithString:ns(s)]];
    }
}
pub unsafe fn cancel_home() {
    HOME_ID.with(|v| v.set(v.get() + 1))
}
pub unsafe fn home() {
    let original = address();
    if view() == nil {
        load(HOME);
        return;
    }
    if original == HOME {
        return;
    }
    cancel_home();
    let token = HOME_ID.with(Cell::get);
    // Pages without a YouTube masthead need a direct navigation.
    if !youtube(&original) {
        load(HOME);
        return;
    }
    let fallback_url = original.clone();
    lifecycle::after(0.75, move || {
        if HOME_ID.with(Cell::get) == token && fallback_url == address() {
            load(HOME)
        }
    });
    let result = ConcreteBlock::new(move |ok: id, _: id| {
        if HOME_ID.with(Cell::get) != token || original != address() {
            return;
        }
        if !yes![ok, boolValue] {
            load(HOME);
            return;
        }
    })
    .copy();
    send![view(),evaluateJavaScript:ns("window.__ytzoom?.goHome()") completionHandler:&*result];
}
pub unsafe fn load(s: &str) {
    cancel_home();
    lifecycle::invalidate();
    if view() == nil {
        SAVED.with(|a| a.replace((s.into(), Value::Null)));
        create();
        return;
    }
    let u = obj![class!(NSURL),URLWithString:ns(s)];
    if u != nil {
        let _ = obj![view(),loadRequest:obj![class!(NSURLRequest),requestWithURL:u]];
    }
}
pub unsafe fn create() {
    if view() != nil {
        return;
    }
    attach(allocate(ui().delegate));
}
pub unsafe fn allocate(delegate: id) -> id {
    trace_event(3);
    let cfg = obj![class!(WKWebViewConfiguration), new];
    send![obj![cfg,preferences],setElementFullscreenEnabled:YES];
    if testing() {
        send![cfg,setWebsiteDataStore:obj![class!(WKWebsiteDataStore),nonPersistentDataStore]];
    }
    let ctl = obj![cfg, userContentController];
    send![ctl,addScriptMessageHandler:delegate name:ns("ytzoomLifecycle")];
    let v =
        obj![obj![class!(WKWebView),alloc],initWithFrame:rect(0.,24.,1180.,688.) configuration:cfg];
    send![cfg, release];
    VIEW.with(|w| w.set(v));
    send![v,setNavigationDelegate:delegate];
    send![v,setUIDelegate:delegate];
    scripts();
    filter();
    // Submit the first request before constructing the toolbar. WebKit delivers
    // navigation callbacks on the main run loop, after the window is attached.
    if testing() {
        let _ = obj![v,loadHTMLString:ns("<html><body><div id='movie_player'><video></video></div></body></html>") baseURL:obj![class!(NSURL),URLWithString:ns("https://www.youtube.com/watch?v=fixture")]];
    } else {
        load(&address());
    }
    v
}
pub unsafe fn attach(v: id) {
    let c = ui();
    let root = obj![c.window, contentView];
    let bounds: NSRect = msg_send![root, bounds];
    send![v,setFrame:rect(0.,24.,bounds.size.width,bounds.size.height-72.)];

    send![v,setAutoresizingMask:18usize];

    send![v,setAllowsBackForwardNavigationGestures:YES];
    send![root,addSubview:v];
    send![c.resume,setHidden:YES];
    for key in KEYS {
        send![v,addObserver:c.delegate forKeyPath:ns(key) options:0usize context:std::ptr::null_mut::<std::ffi::c_void>()];
    }
    ui::page_state();
    update();
}
pub unsafe fn destroy() {
    let v = view();
    if v == nil {
        return;
    }
    cancel_home();
    lifecycle::reset();
    trace_event(0);
    trace_event(2);
    let c = ui();
    let ctl = controller();
    VIEW.with(|w| w.set(nil));
    for key in KEYS {
        send![v,removeObserver:c.delegate forKeyPath:ns(key)];
    }
    send![v,setNavigationDelegate:nil];
    send![v,setUIDelegate:nil];
    send![ctl,removeScriptMessageHandlerForName:ns("ytzoomLifecycle")];
    send![ctl, removeAllUserScripts];
    send![ctl, removeAllContentRuleLists];
    send![v,pauseAllMediaPlaybackWithCompletionHandler:nil];
    send![v, stopLoading];
    send![v, removeFromSuperview];
    send![v, release];
    send![c.resume,setHidden:NO];
    ui::page_state();
    update();
    ui::status("Page unloaded · Resume restores the address and saved position. History resets.");
}
unsafe fn update() {
    let c = ui();
    let v = view();
    if obj![c.bar, currentEditor] == nil {
        let url = obj![obj![v, URL], absoluteString];
        let value = if url == nil { ns(&address()) } else { url };
        if !yes![obj![c.bar,stringValue],isEqualToString:value] {
            send![c.bar,setStringValue:value];
        }
    }
    for (button, enabled) in [
        (c.back, yes![v, canGoBack]),
        (c.forward, yes![v, canGoForward]),
    ] {
        if yes![button, isEnabled] != enabled {
            send![button,setEnabled:enabled as BOOL];
        }
    }
    let loading = yes![v, isLoading];
    if yes![c.progress, isHidden] == loading {
        send![c.progress,setHidden:(!loading) as BOOL];
    }
}
pub extern "C" fn observe(_: &Object, _: Sel, k: id, v: id, _: id, _: *mut std::ffi::c_void) {
    unsafe {
        if v != view() {
            return;
        }
        let key = string(k);
        if key == "estimatedProgress" {
            let p: f64 = msg_send![v, estimatedProgress];
            send![ui().progress,setDoubleValue:p];
            return;
        }
        if key == "URL" || key == "loading" {
            cancel_home();
            lifecycle::invalidate();
            lifecycle::refresh()
        }
        if !PENDING.with(|p| p.replace(true)) {
            lifecycle::after(0., || {
                PENDING.with(|p| p.set(false));
                update()
            });
        }
    }
}
pub extern "C" fn start(_: &Object, _: Sel, v: id, _: id) {
    unsafe {
        if v == view() {
            trace_event(1);
            lifecycle::navigation();
            ui::restore_status()
        }
    }
}
pub extern "C" fn finish(_: &Object, _: Sel, v: id, _: id) {
    unsafe {
        if v != view() {
            return;
        }
        trace_event(0);
        if SAVED.with(|s| !s.borrow_mut().1.take().is_null()) {
            scripts();
        }
        update();
        lifecycle::refresh();
        if testing() {
            fixture()
        }
    }
}
pub extern "C" fn failed(_: &Object, _: Sel, v: id, _: id, e: id) {
    unsafe {
        if v == view() {
            trace_event(0);
            let code: isize = msg_send![e, code];
            if code != -999 {
                ui::status(&format!(
                    "{} · Press ⌘R to retry",
                    string(obj![e, localizedDescription])
                ));
            }
        }
    }
}
pub extern "C" fn terminated(_: &Object, _: Sel, v: id) {
    unsafe {
        if v == view() {
            trace_event(0);
            ui::status("The web process stopped. Press ⌘R to retry.")
        }
    }
}
pub extern "C" fn decide(_: &Object, _: Sel, v: id, a: id, handler: id) {
    unsafe {
        let s = url(obj![obj![a, request], URL]);
        let frame = obj![a, targetFrame];
        let kind: isize = msg_send![a, navigationType];
        let allow = v == view()
            && url::Url::parse(&s).is_ok_and(|u| match u.scheme() {
                "about" => true,
                "https" | "http" => {
                    if kind == 0 && (frame == nil || yes![frame, isMainFrame]) && !internal(&u) {
                        external(&s);
                        false
                    } else {
                        true
                    }
                }
                _ => false,
            });
        (*(handler as *const Block<(isize,), ()>)).call((allow as isize,));
    }
}
pub extern "C" fn popup(_: &Object, _: Sel, v: id, _: id, a: id, _: id) -> id {
    unsafe {
        if v == view() {
            external(&url(obj![obj![a, request], URL]));
        }
        nil
    }
}
unsafe fn fixture() {
    let done = ConcreteBlock::new(|result: id, e: id| {
        if e != nil || !yes![result, boolValue] {
            eprintln!(
                "Failed WebKit integration {}",
                string(obj![e, localizedDescription])
            );
            std::process::exit(1)
        }
        if FILTER.with(Cell::get) == nil {
            lifecycle::after(0.1, || fixture());
            return;
        }
        if !RECREATED.with(|r|r.replace(true)){
            let c=ui();
            let mask:usize=msg_send![c.window,collectionBehavior];
            assert_ne!(mask & 128,0);
            assert_eq!(obj![c.window,delegate],c.delegate);
            let root=obj![c.window,contentView];
            for tag in [1isize,2,3,4,5,6,7,8,9,15,17,18]{
                let ctrl=obj![root,viewWithTag:tag];
                assert_ne!(ctrl,nil);
                let frame:NSRect=msg_send![ctrl,frame];
                assert!(frame.size.width>0.);
            }
            lifecycle::unload(false);
            return;
        }
        destroy();
        println!("WebKit playback, settings, preview rule, fullscreen, toolbar, unload and resume passed");
        std::process::exit(0);
    })
    .copy();
    send![view(),evaluateJavaScript:ns(r#"(()=>{const cfg={css:'body{color:red}',darkMode:true,rate:1.5};window.__ytzoom.configure(cfg);const style=document.getElementById('ytzoom-style');for(let i=0;i<1000;i++)window.__ytzoom.configure(cfg);return !!(style&&style===document.getElementById('ytzoom-style')&&document.documentElement.hasAttribute('dark')&&document.querySelector('video').playbackRate===1.5&&!window.__ytzoom.snapshot().playing&&window.__ytzoomWatch&&(document.fullscreenEnabled||document.webkitFullscreenEnabled))})()"#) completionHandler:&*done];
}
