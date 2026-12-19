use super::*;
thread_local! {
 static EPOCH:Cell<u64>=const{Cell::new(0)};
 static PLAYING:Cell<bool>=const{Cell::new(false)};
 static AUTO:Cell<bool>=const{Cell::new(false)};
 static SUSPENDED:Cell<bool>=const{Cell::new(false)};
 static TIMER:Cell<id>=const{Cell::new(nil)};
 static CLOSED:Cell<bool>=const{Cell::new(false)};
}
pub unsafe fn after(seconds: f64, f: impl Fn() + 'static) -> id {
    let block = ConcreteBlock::new(move |_: id| f()).copy();
    obj![class!(NSTimer),scheduledTimerWithTimeInterval:seconds repeats:NO block:&*block]
}
pub unsafe fn invalidate() {
    EPOCH.with(|e| e.set(e.get() + 1));
    let timer = TIMER.with(|t| t.replace(nil));
    if timer != nil {
        send![timer, invalidate];
    }
}
pub unsafe fn navigation() {
    invalidate();
    PLAYING.with(|p| p.set(false))
}
pub unsafe fn reset() {
    navigation();
    SUSPENDED.with(|s| s.set(false));
    AUTO.with(|a| a.set(false))
}
unsafe fn hidden() -> bool {
    yes![app(), isHidden] || yes![ui().window, isMiniaturized]
}
pub extern "C" fn changed(_: &Object, _: Sel, _: id) {
    unsafe {
        if UI.with(Cell::get).is_some() {
            refresh()
        }
    }
}
pub extern "C" fn close(_: &Object, _: Sel, n: id) {
    unsafe {
        if obj![n, object] != ui().window {
            return;
        }
        CLOSED.with(|c| c.set(true));
        invalidate();
        web::cancel_home();
        send![view(),pauseAllMediaPlaybackWithCompletionHandler:nil];
        send![view(), stopLoading];
    }
}
pub extern "C" fn reopen(_: &Object, _: Sel, _: id, visible: BOOL) -> BOOL {
    unsafe {
        if visible == NO {
            CLOSED.with(|c| c.set(false));
            send![ui().window,makeKeyAndOrderFront:nil];
            refresh()
        }
        YES
    }
}
pub extern "C" fn message(_: &Object, _: Sel, _: id, msg: id) {
    unsafe {
        let frame = obj![msg, frameInfo];
        let body = obj![msg, body];
        if obj![msg, webView] != view()
            || !yes![frame, isMainFrame]
            || !youtube(&web::url(obj![obj![frame, request], URL]))
            || !yes![body,isKindOfClass:class!(NSDictionary)]
        {
            return;
        }
        let state = obj![body,objectForKey:ns("playing")];
        if !yes![state,isKindOfClass:class!(NSNumber)] {
            return;
        }
        let playing = yes![state, boolValue];
        if PLAYING.with(|p| p.replace(playing)) != playing {
            invalidate();
            refresh()
        }
    }
}
pub unsafe fn refresh() {
    if CLOSED.with(Cell::get) {
        return;
    }
    let background = hidden();
    if !background {
        if TIMER.with(Cell::get) != nil {
            invalidate()
        }
        if AUTO.with(|a| a.replace(false)) {
            web::create();
        }
    }
    let v = view();
    if v == nil {
        return;
    }
    let suspend = background && flag(PAUSE);
    if SUSPENDED.with(|s| s.replace(suspend)) != suspend {
        if suspend {
            send![v,pauseAllMediaPlaybackWithCompletionHandler:nil];
        }
        send![v,setAllMediaPlaybackSuspended:suspend as BOOL completionHandler:nil];
    }
    if !background {
        return;
    }
    let delay = minutes();
    if delay == 0
        || PLAYING.with(Cell::get)
        || yes![v, isLoading]
        || !youtube(&web::address())
        || TIMER.with(Cell::get) != nil
    {
        return;
    }
    let epoch = EPOCH.with(Cell::get);
    let timer = after((delay * 60) as f64, move || {
        TIMER.with(|t| t.set(nil));
        if epoch != EPOCH.with(Cell::get) || !hidden() || view() != v {
            return;
        }
        let callback = ConcreteBlock::new(move |state: isize| {
            if state != 1
                && epoch == EPOCH.with(Cell::get)
                && hidden()
                && view() == v
                && !yes![v, isLoading]
            {
                unload(true)
            }
        })
        .copy();
        send![v,requestMediaPlaybackStateWithCompletionHandler:&*callback];
    });
    TIMER.with(|t| t.set(timer));
}
pub unsafe fn unload(auto: bool) {
    let v = view();
    if v == nil {
        return;
    }
    invalidate();
    web::cancel_home();
    let epoch = EPOCH.with(Cell::get);
    let url = web::address();
    let finish = move |snap: Value| {
        if epoch != EPOCH.with(Cell::get) || v != view() || url != web::address() {
            return;
        }
        if auto
            && !idle(
                hidden(),
                yes![v, isLoading],
                PLAYING.with(Cell::get),
                &url,
                &snap,
            )
        {
            return;
        }
        let saved = restore(&url, &snap).unwrap_or_else(|| (url.clone(), Value::Null));
        SAVED.with(|s| s.replace(saved));
        web::destroy();
        AUTO.with(|a| a.set(auto));
        if testing() {
            assert_eq!(view(), nil);
            assert!(!yes![ui().resume, isHidden]);
            after(0., || web::create());
        }
    };
    if !auto {
        let timeout = finish.clone();
        after(1., move || timeout(Value::Null));
    }
    let cb = ConcreteBlock::new(move |result: id, _: id| {
        finish(serde_json::from_str(&string(result)).unwrap_or_default())
    })
    .copy();
    send![v,evaluateJavaScript:ns("JSON.stringify(window.__ytzoom?.snapshot())") completionHandler:&*cb];
}
