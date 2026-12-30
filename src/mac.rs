//! A window behind the Finder's icons on every screen, and an icon in the menu bar.

use crate::art::{Canvas, Scene};
use crate::scenes::{self, Kind, SCENES};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{define_class, msg_send, sel, AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_core_foundation::{CFDictionary, CFNumber, CFRetained, CFString, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{kCGColorSpaceSRGB, CGWindowLevelForKey, CGWindowLevelKey};
use objc2_foundation::*;
use objc2_io_surface::*;
use objc2_quartz_core::{kCAFilterNearest, CALayer, CATransaction};
use objc2_service_management::{SMAppService, SMAppServiceStatus};
use std::cell::{Cell, RefCell};
use std::time::Instant;

/// Fifteen frames a second: the look of the thing, and kind to a battery.
const FRAME: f64 = 1. / 15.;
/// Standing still, one a minute, for the light.
const STILL: f64 = 60.;

struct Screen {
    window: Retained<NSWindow>,
    layer: Retained<CALayer>,
    scene: Box<dyn Scene>,
    surfaces: Vec<CFRetained<IOSurfaceRef>>,
    /// When it was last drawn; never, or not since it was covered, is `None`.
    drawn: Option<Instant>,
}

#[derive(Default)]
struct State {
    screens: RefCell<Vec<Screen>>,
    paused: Cell<bool>,
    tray: RefCell<Option<Retained<NSStatusItem>>>,
}

define_class!(
    // SAFETY: NSObject has no rules for its subclasses, and this one does not implement Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = State]
    struct App;

    impl App {
        #[unsafe(method(tick:))]
        fn tick(&self, _: &AnyObject) {
            self.draw();
        }
        #[unsafe(method(screensChanged:))]
        fn screens_changed(&self, _: &AnyObject) {
            self.cover();
        }
        #[unsafe(method(pause:))]
        fn pause(&self, item: &NSMenuItem) {
            let paused = !self.ivars().paused.get();
            self.ivars().paused.set(paused);
            item.setState(tick_mark(paused));
        }
        #[unsafe(method(scene:))]
        fn scene(&self, item: &NSMenuItem) {
            let Some(kind) = SCENES.get(item.tag() as usize) else { return };
            // SAFETY: a string is among what the defaults keep.
            unsafe { NSUserDefaults::standardUserDefaults().setObject_forKey(Some(&NSString::from_str(kind.0)), ns_string!("scene")) };
            // SAFETY: plain call, on the main thread.
            if let Some(menu) = unsafe { item.menu() } {
                for other in menu.itemArray().iter().filter(|i| i.action() == Some(sel!(scene:))) {
                    other.setState(tick_mark(other.tag() == item.tag()));
                }
            }
            self.cover();
        }
        #[unsafe(method(login:))]
        fn login(&self, item: &NSMenuItem) {
            // SAFETY: plain calls, on the main thread.
            let result = unsafe {
                let service = SMAppService::mainAppService();
                if starts_at_login() { service.unregisterAndReturnError() } else { service.registerAndReturnError() }
            };
            if let Err(error) = result {
                NSAlert::alertWithError(&error, self.mtm()).runModal();
            }
            // The tick says what is so, also when the change failed.
            item.setState(tick_mark(starts_at_login()));
        }
    }
);

fn tick_mark(on: bool) -> NSControlStateValue {
    if on { NSControlStateValueOn } else { NSControlStateValueOff }
}

fn starts_at_login() -> bool {
    // SAFETY: plain calls, on the main thread.
    unsafe { SMAppService::mainAppService().status() == SMAppServiceStatus::Enabled }
}

/// The time of day here, in hours.
fn hour() -> f64 {
    let units = NSCalendarUnit::Hour | NSCalendarUnit::Minute | NSCalendarUnit::Second;
    let now = NSCalendar::currentCalendar().components_fromDate(units, &NSDate::now());
    now.hour() as f64 + now.minute() as f64 / 60. + now.second() as f64 / 3600.
}

/// Memory the graphics card reads directly: it also matches the colours to the screen, which costs
/// the processor more than drawing the scene.
fn surface(canvas: &Canvas) -> Option<CFRetained<IOSurfaceRef>> {
    let number = |n: i32| CFNumber::new_i32(n);
    // SAFETY: constants of the system, each with a value of the kind it takes.
    unsafe {
        let properties = CFDictionary::<CFString, CFNumber>::from_slices(
            &[kIOSurfaceWidth, kIOSurfaceHeight, kIOSurfaceBytesPerElement, kIOSurfacePixelFormat],
            &[&number(canvas.width), &number(canvas.height), &number(4), &number(i32::from_be_bytes(*b"BGRA"))],
        );
        let surface = IOSurfaceRef::new(properties.as_opaque())?;
        surface.set_value(kIOSurfaceColorSpace, kCGColorSpaceSRGB);
        Some(surface)
    }
}

fn fill(surface: &IOSurfaceRef, canvas: &Canvas) {
    let row_pixels = surface.bytes_per_row() / 4;
    // SAFETY: the surface was made for this canvas, 4 bytes to a pixel, and is locked while written.
    unsafe {
        surface.lock(IOSurfaceLockOptions(0), std::ptr::null_mut());
        let to = std::slice::from_raw_parts_mut(surface.base_address().cast::<u32>().as_ptr(), row_pixels * canvas.height as usize);
        for (to, from) in to.chunks_exact_mut(row_pixels).zip(canvas.pixels.chunks_exact(canvas.width as usize)) {
            for (to, from) in to.iter_mut().zip(from) {
                // Red and blue change places.
                *to = from.swap_bytes().rotate_right(8);
            }
        }
        surface.unlock(IOSurfaceLockOptions(0), std::ptr::null_mut());
    }
}

impl App {
    /// The scene that was picked last; the first, if none was or it is gone.
    fn kind(&self) -> &'static Kind {
        let kept = NSUserDefaults::standardUserDefaults().stringForKey(ns_string!("scene")).map(|id| id.to_string());
        SCENES.iter().find(|kind| Some(kind.0) == kept.as_deref()).unwrap_or(&SCENES[0])
    }

    /// One scene on each screen, in place of those that were there.
    fn cover(&self) {
        let mtm = self.mtm();
        let screens = NSScreen::screens(mtm).iter().map(|screen| open(&screen, self.kind(), mtm)).collect();
        for old in self.ivars().screens.replace(screens) {
            old.window.close();
        }
        self.draw();
    }

    fn draw(&self) {
        let calm = self.ivars().paused.get()
            || NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion();
        for screen in self.ivars().screens.borrow_mut().iter_mut() {
            // Nothing at all while windows cover the screen.
            if !screen.window.occlusionState().contains(NSWindowOcclusionState::Visible) {
                screen.drawn = None;
                continue;
            }
            let since = screen.drawn.map(|t| t.elapsed().as_secs_f64());
            if calm && since.is_some_and(|s| s < STILL) {
                continue;
            }
            let hour = hour();
            if since.is_none() {
                screen.scene.settle(hour);
            }
            screen.scene.tick(hour, if calm { 0. } else { since.unwrap_or(0.).min(0.2) });
            screen.drawn = Some(Instant::now());
            // The next one the system is not showing.
            screen.surfaces.rotate_left(1);
            if let Some(surface) = screen.surfaces.iter().find(|s| !s.is_in_use()) {
                fill(surface, screen.scene.canvas());
                CATransaction::begin();
                CATransaction::setDisableActions(true);
                // SAFETY: an IOSurface is among what a layer takes as its contents.
                unsafe { screen.layer.setContents(Some(surface.as_ref())) };
                CATransaction::commit();
            }
        }
    }
}

fn open(screen: &NSScreen, kind: &Kind, mtm: MainThreadMarker) -> Screen {
    let frame = screen.frame();
    let (scene, scale) = scenes::open(kind, frame.size.width, frame.size.height, screen.backingScaleFactor());
    // SAFETY: made on the main thread, and not released by closing: `Screen` holds it.
    let window = unsafe {
        let window = NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm), frame, NSWindowStyleMask::Borderless, NSBackingStoreType::Buffered, false,
        );
        window.setReleasedWhenClosed(false);
        window
    };
    // Over the wallpaper and under the Finder's icons, on every Space, and out of the window cycle.
    window.setLevel(CGWindowLevelForKey(CGWindowLevelKey::DesktopIconWindowLevelKey) as isize - 1);
    window.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::Stationary
            | NSWindowCollectionBehavior::IgnoresCycle,
    );
    window.setIgnoresMouseEvents(true);
    window.setHasShadow(false);
    window.setBackgroundColor(Some(&NSColor::blackColor()));

    // Whole pixels, from the top left: what does not fit hangs over the right and the bottom.
    let layer = CALayer::new();
    let size = CGSize::new(scene.canvas().width as f64 * scale, scene.canvas().height as f64 * scale);
    layer.setFrame(CGRect::new(CGPoint::new(0., frame.size.height - size.height), size));
    // SAFETY: a constant of the system.
    layer.setMagnificationFilter(unsafe { kCAFilterNearest });
    layer.setOpaque(true);
    if let Some(view) = window.contentView() {
        view.setWantsLayer(true);
        if let Some(root) = view.layer() {
            root.addSublayer(&layer);
        }
    }
    window.orderFrontRegardless();
    let surfaces = (0..3).filter_map(|_| surface(scene.canvas())).collect();
    Screen { window, layer, scene, surfaces, drawn: None }
}

fn tray(app: &App, mtm: MainThreadMarker) -> Retained<NSStatusItem> {
    let menu = NSMenu::new(mtm);
    let add = |title: &str, action, target: Option<&App>, on: bool| {
        // SAFETY: each action is a method of its target, or of NSApplication for want of one.
        unsafe {
            let item = menu.addItemWithTitle_action_keyEquivalent(&NSString::from_str(title), Some(action), ns_string!(""));
            item.setTarget(target.map(|t| t.as_ref()));
            item.setState(tick_mark(on));
            item
        }
    };
    for (i, kind) in SCENES.iter().enumerate() {
        add(kind.1, sel!(scene:), Some(app), kind.0 == app.kind().0).setTag(i as isize);
    }
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    add("Pause", sel!(pause:), Some(app), false);
    add("Start at Login", sel!(login:), Some(app), starts_at_login());
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    add("Quit Pixel Valley", sel!(terminate:), None, false);

    let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
    item.setMenu(Some(&menu));
    let icon = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(include_bytes!("../assets/tray.png")));
    if let (Some(button), Some(icon)) = (item.button(mtm), icon) {
        icon.setSize(NSSize::new(18., 18.));
        icon.setTemplate(true);
        icon.setAccessibilityDescription(Some(ns_string!("Pixel Valley")));
        button.setImage(Some(&icon));
    }
    item
}

pub fn run() {
    let mtm = MainThreadMarker::new().expect("main runs on the main thread");
    let ns_app = NSApplication::sharedApplication(mtm);
    ns_app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);

    let app = App::alloc(mtm).set_ivars(State::default());
    // SAFETY: init of NSObject; the methods named below exist; `app` lives until the end of `run`.
    let (app, timer): (Retained<App>, _) = unsafe {
        let app: Retained<App> = msg_send![super(app), init];
        NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
            &app, sel!(screensChanged:), Some(NSApplicationDidChangeScreenParametersNotification), None,
        );
        let timer = NSTimer::timerWithTimeInterval_target_selector_userInfo_repeats(FRAME, &app, sel!(tick:), None, true);
        (app, timer)
    };
    timer.setTolerance(FRAME / 5.);
    // SAFETY: a constant of the system. The common modes go on while a menu is open.
    unsafe { NSRunLoop::mainRunLoop().addTimer_forMode(&timer, NSRunLoopCommonModes) };
    app.ivars().tray.replace(Some(tray(&app, mtm)));
    app.cover();
    ns_app.run();
}
