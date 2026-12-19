use super::*;
const CMD: usize = 1 << 20;
const CTRL: usize = 1 << 18;
const SHIFT: usize = 1 << 17;
unsafe fn menu(title: &str) -> id {
    let m = obj![obj![class!(NSMenu),alloc],initWithTitle:ns(title)];
    obj![m, autorelease]
}
unsafe fn item(
    m: id,
    title: &str,
    key: &str,
    mods: usize,
    target: id,
    action: Sel,
    tag: isize,
) -> id {
    let i = obj![m,addItemWithTitle:ns(title) action:action keyEquivalent:ns(key)];
    send![i,setTarget:target];
    send![i,setTag:tag];
    send![i,setKeyEquivalentModifierMask:mods];
    i
}
unsafe fn submenu(m: id, title: &str) -> id {
    let sub = menu(title);
    let i = item(m, title, "", 0, nil, sel!(act:), 0);
    send![i,setSubmenu:sub];
    sub
}
unsafe fn symbol(button: id, name: &str, label: &str) {
    let image =
        obj![class!(NSImage),imageWithSystemSymbolName:ns(name) accessibilityDescription:ns(label)];
    if image != nil {
        send![button,setImage:image];
        send![button,setImagePosition:1usize];
        send![button,setBordered:NO];
    }
    send![button,setAccessibilityLabel:ns(label)];
    send![button,setToolTip:ns(label)];
}
unsafe fn button(root: id, d: id, tag: isize, label: &str, help: &str) -> id {
    let b = obj![class!(NSButton),buttonWithTitle:ns(label) target:d action:sel!(act:)];
    send![b,setTag:tag];
    let icon = match tag {
        1 => "chevron.left",
        2 => "chevron.right",
        3 => "house",
        4 => "arrow.clockwise",
        5 => "link",
        8 => "safari",
        _ => "",
    };
    if !icon.is_empty() {
        symbol(b, icon, help)
    }
    send![b,setToolTip:ns(help)];
    send![b,setAccessibilityLabel:ns(help)];
    send![root,addSubview:b];
    b
}
unsafe fn add(root: id, control: id) -> id {
    send![root,addSubview:control];
    send![control, release];
    control
}
pub unsafe fn build(d: id) -> Controls {
    let window = obj![obj![class!(NSWindow),alloc],initWithContentRect:rect(0.,0.,1180.,760.) styleMask:15usize backing:2usize defer:NO];
    send![window,setReleasedWhenClosed:NO];
    send![window,setContentMinSize:NSSize::new(800.,460.)];
    send![window,setTitle:ns("ytZoom")];
    send![window, center];
    send![window,setCollectionBehavior:128usize];
    let root = obj![window, contentView];
    let main = menu("");
    send![app(),setMainMenu:main];
    let application = submenu(main, "ytZoom");
    item(application, "Hide ytZoom", "h", CMD, nil, sel!(hide:), 0);
    item(
        application,
        "Quit ytZoom",
        "q",
        CMD,
        nil,
        sel!(terminate:),
        0,
    );
    let edit = submenu(main, "Edit");
    for (t, k, s) in [
        ("Undo", "z", sel!(undo:)),
        ("Cut", "x", sel!(cut:)),
        ("Copy", "c", sel!(copy:)),
        ("Paste", "v", sel!(paste:)),
        ("Select All", "a", sel!(selectAll:)),
    ] {
        item(edit, t, k, CMD, nil, s, 0);
    }
    item(edit, "Redo", "z", CMD | SHIFT, nil, sel!(redo:), 0);
    let nav = submenu(main, "View");
    for (tag, title, key, mods) in [
        (1, "Back", "[", CMD),
        (2, "Forward", "]", CMD),
        (3, "Home", "", 0),
        (4, "Reload", "r", CMD),
        (5, "Focus address bar", "l", CMD),
        (6, "Toggle dark mode", "d", CMD | SHIFT),
        (7, "Toggle Full Screen", "f", CMD | CTRL),
        (8, "Open in default browser", "", 0),
        (10, "Seek back 10 seconds", "\u{f702}", CMD),
        (11, "Play or pause", "p", CMD),
        (12, "Seek forward 10 seconds", "\u{f703}", CMD),
    ] {
        item(nav, title, key, mods, d, sel!(act:), tag);
    }
    let wm = submenu(main, "Window");
    item(wm, "Minimize", "m", CMD, nil, sel!(performMiniaturize:), 0);
    item(wm, "Close", "w", CMD, nil, sel!(performClose:), 0);
    let back = button(root, d, 1, "‹", "Back");
    let forward = button(root, d, 2, "›", "Forward");
    button(root, d, 3, "⌂", "YouTube Home");
    button(root, d, 4, "↻", "Reload");
    button(root, d, 5, "⌘L", "Focus address bar");
    let bar = add(root, obj![class!(NSTextField), new]);
    send![bar,setPlaceholderString:ns("YouTube URL or search")];
    send![bar,setTarget:d];
    send![bar,setAction:sel!(act:)];
    send![bar,setTag:9isize];
    send![bar,setBezelStyle:1usize];
    let mode = add(
        root,
        obj![obj![class!(NSPopUpButton),alloc],initWithFrame:rect(0.,0.,120.,26.) pullsDown:NO],
    );
    for title in ["Balanced", "Eco", "Compatibility"] {
        send![mode,addItemWithTitle:ns(title)];
    }
    send![mode,setTarget:d];
    send![mode,setAction:sel!(act:)];
    send![mode,setTag:17isize];
    let popup = add(
        root,
        obj![obj![class!(NSPopUpButton),alloc],initWithFrame:rect(0.,0.,48.,26.) pullsDown:YES],
    );
    send![popup,setTag:18isize];
    send![popup,setToolTip:ns("Playback options")];
    send![popup,addItemWithTitle:ns("⋯")];
    let m = obj![popup, menu];
    for (tag, title) in [
        (10, "Seek back 10 seconds"),
        (11, "Play or pause"),
        (12, "Seek forward 10 seconds"),
    ] {
        item(m, title, "", 0, d, sel!(act:), tag);
    }
    let speed = submenu(m, "Playback speed");
    for (i, r) in RATES.iter().enumerate() {
        item(
            speed,
            &format!("{r}×"),
            "",
            0,
            d,
            sel!(act:),
            20 + i as isize,
        );
    }
    item(m, "Pause when hidden", "", 0, d, sel!(act:), 13);
    item(m, "Focus viewing", "", 0, d, sel!(act:), 14);
    let delay = submenu(m, "Unload hidden idle page after");
    for (tag, title) in [
        (30, "Never"),
        (35, "5 minutes"),
        (45, "15 minutes"),
        (60, "30 minutes"),
    ] {
        item(delay, title, "", 0, d, sel!(act:), tag);
    }
    item(m, "Unload page", "", 0, d, sel!(act:), 15);
    let dark = button(root, d, 6, "☾", "Toggle dark mode");
    let full = button(root, d, 7, "⤢", "Toggle fullscreen");
    button(root, d, 8, "↗", "Open in default browser");
    let resume = button(
        root,
        d,
        15,
        "Resume page",
        "Restore the last address and saved position",
    );
    send![resume,setHidden:YES];
    let status = obj![class!(NSTextField),labelWithString:ns("")];
    send![root,addSubview:status];
    send![status,setFont:obj![class!(NSFont),systemFontOfSize:11f64]];
    let progress = add(root, obj![class!(NSProgressIndicator), new]);
    send![progress,setIndeterminate:NO];
    send![progress,setMaxValue:1f64];
    send![progress,setHidden:YES];
    Controls {
        delegate: d,
        window,
        bar,
        back,
        forward,
        status,
        progress,
        mode,
        dark,
        full,
        menu: m,
        resume,
    }
}
pub unsafe fn layout() {
    let c = ui();
    let root = obj![c.window, contentView];
    let bounds: NSRect = msg_send![root, bounds];
    let (w, h) = (bounds.size.width, bounds.size.height);
    for (tag, x, width) in [
        (1, 8., 36.),
        (2, 44., 36.),
        (3, 80., 38.),
        (4, 118., 38.),
        (9, 162., w - 530.),
        (5, w - 365., 50.),
        (17, w - 315., 132.),
        (18, w - 183., 52.),
        (7, w - 131., 40.),
        (6, w - 91., 40.),
        (8, w - 51., 44.),
    ] {
        let ctrl = obj![root,viewWithTag:tag as isize];
        send![ctrl,setFrame:rect(x,h-36.,width,26.)];
    }
    send![c.status,setFrame:rect(12.,4.,w-24.,18.)];
    send![c.progress,setFrame:rect(0.,h-48.,w,5.)];
    send![c.resume,setFrame:rect(w/2.-80.,h/2.,160.,32.)];
    let mask: usize = msg_send![c.window, styleMask];
    thread_local! {static FULL:Cell<Option<bool>>=const{Cell::new(None)};}
    let full = mask & 16384 != 0;
    if FULL.with(|f| f.replace(Some(full))) == Some(full) {
        return;
    }
    if mask & 16384 != 0 {
        symbol(
            c.full,
            "arrow.down.right.and.arrow.up.left",
            "Exit fullscreen",
        )
    } else {
        symbol(
            c.full,
            "arrow.up.left.and.arrow.down.right",
            "Enter fullscreen",
        )
    }
}
pub extern "C" fn resize(_: &Object, _: Sel, _: id) {
    unsafe { layout() }
}
pub unsafe fn status(s: &str) {
    send![ui().status,setStringValue:ns(s)]
}
pub unsafe fn restore_status() {
    let label = obj![ui().mode, toolTip];
    if !yes![obj![ui().status,stringValue],isEqualToString:label] {
        send![ui().status,setStringValue:label];
    }
}
pub unsafe fn page_state() {
    let item = obj![ui().menu,itemWithTag:15isize];
    send![item,setTitle:ns(if view()==nil{"Resume page"}else{"Unload page"})];
    if view() != nil {
        restore_status()
    }
}
unsafe fn checks(m: id, speed: f64, delay: usize) {
    let n: isize = msg_send![m, numberOfItems];
    for i in 0..n {
        let it = obj![m,itemAtIndex:i];
        let sub = obj![it, submenu];
        if sub != nil {
            checks(sub, speed, delay)
        }
        let tag: isize = msg_send![it, tag];
        let on = match tag {
            13 => flag(PAUSE),
            14 => flag(FOCUS),
            15 => {
                send![it,setTitle:ns(if view()==nil{"Resume page"}else{"Unload page"})];
                false
            }
            20..=26 => RATES[(tag - 20) as usize] == speed,
            30..=60 => delay == (tag - 30) as usize,
            _ => false,
        };
        send![it,setState:on as isize];
    }
}
pub unsafe fn preferences() {
    let c = ui();
    let dark = flag(DARK);
    let appearance = obj![class!(NSAppearance),appearanceNamed:ns(if dark{"NSAppearanceNameDarkAqua"}else{"NSAppearanceNameAqua"})];
    send![c.window,setAppearance:appearance];
    if dark {
        symbol(c.dark, "sun.max", "Switch to light mode")
    } else {
        symbol(c.dark, "moon", "Switch to dark mode")
    }
    let (idx, label) = match mode().as_str() {
        "eco" => (
            1isize,
            "Eco mode · Pause previews and reduce interface motion.",
        ),
        "compatibility" => (
            2,
            "Compatibility mode · Use YouTube’s original page styling.",
        ),
        _ => (
            0,
            "Balanced mode · Hide and pause animated thumbnail previews.",
        ),
    };
    send![c.mode,selectItemAtIndex:idx];
    send![c.mode,setToolTip:ns(label)];
    status(label);
    checks(c.menu, rate(), minutes());
}
pub extern "C" fn act(_: &Object, _: Sel, sender: id) {
    unsafe {
        let c = ui();
        let v = view();
        let tag: isize = msg_send![sender, tag];
        let prefs = defaults();
        match tag {
            1 | 2 | 4 => {
                lifecycle::invalidate();
                if v == nil {
                    web::create()
                } else {
                    match tag {
                        1 => obj![v, goBack],
                        2 => obj![v, goForward],
                        _ => obj![v, reload],
                    };
                }
            }
            3 => web::home(),
            5 => {
                send![c.bar,selectText:nil];
            }
            6 | 13 | 14 => {
                let key = match tag {
                    6 => DARK,
                    13 => PAUSE,
                    _ => FOCUS,
                };
                send![prefs,setBool:(!flag(key)) as BOOL forKey:ns(key)];
            }
            7 => send![c.window,toggleFullScreen:nil],
            8 => web::external(&web::address()),
            9 => {
                let input = string(obj![c.bar, stringValue]);
                if let Some(url) = target(&input) {
                    let _: BOOL = msg_send![c.window,makeFirstResponder:nil];
                    web::load(&url)
                } else {
                    status("Could not open that address.")
                }
            }
            10..=12 => web::eval(&format!(
                "window.__ytzoom?.command('{}')",
                ["backward", "toggle", "forward"][(tag - 10) as usize]
            )),
            15 => {
                if v == nil {
                    web::create()
                } else {
                    lifecycle::unload(false)
                }
            }
            17 => {
                let idx: isize = msg_send![sender, indexOfSelectedItem];
                send![prefs,setObject:ns(match idx{1=>"eco",2=>"compatibility",_=>"balanced"}) forKey:ns("ytzoom.mode")];
            }
            20..=26 => {
                send![prefs,setDouble:RATES[(tag-20)as usize] forKey:ns("ytzoom.playbackRate")]
            }
            30 | 35 | 45 | 60 => send![prefs,setInteger:(tag-30) forKey:ns(IDLE)],
            _ => return,
        }
        if matches!(tag, 6 | 13 | 14 | 17 | 20..=60) {
            preferences();
            if tag < 30 {
                web::configure(tag == 17);
            }
            if tag == 13 || tag >= 30 {
                lifecycle::invalidate();
                lifecycle::refresh();
            }
        }
    }
}
