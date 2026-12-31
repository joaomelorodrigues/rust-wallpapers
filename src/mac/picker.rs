//! The window to choose a scene in: groups at the side, and a card for each scene, alive.

use super::{App, Plate};
use crate::scenes::{clock, Preview, CARD, FRAME, GROUPS, SCENES};
use objc2::rc::Retained;
use objc2::{define_class, msg_send, sel, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_foundation::*;

/// A sign of the system for each of `GROUPS`.
const SIGNS: [&str; GROUPS.len()] = ["square.grid.2x2", "building.2", "gamecontroller", "mountain.2", "leaf"];

const SIDE: f64 = 190.;
const EDGE: f64 = 28.;
const GAP: f64 = 22.;
const TOP: f64 = 72.;
/// Where the groups begin, under the search.
const FIRST: f64 = 88.;
const ACROSS: usize = 3;
const PICTURE: NSSize = NSSize { width: CARD.0 as f64, height: CARD.1 as f64 };
/// Rows that are seen at once: a part of the third says that there is more.
const SEEN: f64 = 2.3;
/// Round the cards, inside what scrolls, so their frames are whole.
const ROOM: f64 = 4.;
/// The picture, and the two lines under it.
const HIGH: f64 = PICTURE.height + 48.;

define_class!(
    // SAFETY: NSView has no rules that a view without state breaks.
    /// A view whose first row is the top one.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    struct Flipped;

    impl Flipped {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }
    }
);

fn flipped(frame: NSRect, mtm: MainThreadMarker) -> Retained<Flipped> {
    // SAFETY: the plain way to make a view.
    unsafe { msg_send![Flipped::alloc(mtm), initWithFrame: frame] }
}
fn rect(x: f64, y: f64, w: f64, h: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(w, h))
}

struct Card {
    view: Retained<Flipped>,
    picture: Retained<NSView>,
    tick: Retained<NSImageView>,
    button: Retained<NSButton>,
    plate: Plate,
    preview: Preview,
}

pub struct Picker {
    window: Retained<NSWindow>,
    cards: Vec<Card>,
    groups: Vec<Retained<NSButton>>,
    search: Retained<NSSearchField>,
    /// What has the cards, and goes up and down.
    list: Retained<Flipped>,
    lit: Retained<NSView>,
    title: Retained<NSTextField>,
    /// The hour on the cards, for whoever wants to see a scene at another: now, each time it opens.
    hour: f64,
    slider: Retained<NSSlider>,
    time: Retained<NSTextField>,
    /// Still pictures are drawn once each time it opens.
    fresh: bool,
}

/// How high so many rows of cards are.
fn list_height(rows: f64) -> f64 {
    ROOM * 2. + rows * HIGH + (rows - 1.).max(0.) * GAP + EDGE * 0.4
}

fn sign(name: &str) -> Option<Retained<NSImage>> {
    NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(name), None)
}

fn label(text: &str, font: &NSFont, colour: &NSColor, frame: NSRect, mtm: MainThreadMarker) -> Retained<NSTextField> {
    let label = NSTextField::labelWithString(&NSString::from_str(text), mtm);
    label.setFont(Some(font));
    label.setTextColor(Some(colour));
    label.setFrame(frame);
    label
}

impl Picker {
    pub fn new(app: &App, mtm: MainThreadMarker) -> Self {
        let rows = SCENES.len().div_ceil(ACROSS) as f64;
        let width = SIDE + EDGE * 2. + PICTURE.width * ACROSS as f64 + GAP * (ACROSS - 1) as f64;
        let height = TOP + list_height(rows.min(SEEN));
        let style = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::FullSizeContentView;
        // SAFETY: made on the main thread, and not released by closing: `Picker` holds it.
        let window = unsafe {
            let window = NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm), rect(0., 0., width, height), style, NSBackingStoreType::Buffered, false,
            );
            window.setReleasedWhenClosed(false);
            window
        };
        window.setTitle(ns_string!("Rust Wallpapers"));
        window.setTitlebarAppearsTransparent(true);
        window.setTitleVisibility(NSWindowTitleVisibility::Hidden);
        window.setMovableByWindowBackground(true);
        // Opened again, it comes to the Space that is seen.
        window.setCollectionBehavior(NSWindowCollectionBehavior::MoveToActiveSpace);
        window.center();
        let root = flipped(rect(0., 0., width, height), mtm);
        window.setContentView(Some(&root));

        let side = NSVisualEffectView::initWithFrame(NSVisualEffectView::alloc(mtm), rect(0., 0., SIDE, height));
        side.setMaterial(NSVisualEffectMaterial::Sidebar);
        root.addSubview(&side);
        let lit = NSView::initWithFrame(NSView::alloc(mtm), rect(10., 0., SIDE - 20., 32.));
        lit.setWantsLayer(true);
        root.addSubview(&lit);

        let search = NSSearchField::initWithFrame(NSSearchField::alloc(mtm), rect(10., 44., SIDE - 20., 30.));
        search.setPlaceholderString(Some(ns_string!("Search")));
        search.setSendsSearchStringImmediately(true);
        // SAFETY: `search:` is a method of the app, which lives as long as the program.
        unsafe {
            search.setTarget(Some(app));
            search.setAction(Some(sel!(search:)));
        }
        root.addSubview(&search);

        let groups = GROUPS.iter().enumerate().map(|(i, name)| {
            let y = FIRST + i as f64 * 36.;
            // As with the cards: a sign and a name, and one button over both.
            let picture = NSImageView::initWithFrame(NSImageView::alloc(mtm), rect(20., y + 5., 24., 22.));
            picture.setImage(sign(SIGNS[i]).as_deref());
            root.addSubview(&picture);
            root.addSubview(&label(name, &NSFont::systemFontOfSize(13.5), &NSColor::labelColor(), rect(52., y + 7., SIDE - 70., 19.), mtm));
            // SAFETY: `group:` is a method of the app, which lives as long as the program.
            let button = unsafe { NSButton::buttonWithTitle_target_action(ns_string!(""), Some(app), Some(sel!(group:)), mtm) };
            button.setBordered(false);
            button.setAccessibilityLabel(Some(&NSString::from_str(name)));
            button.setTag(i as isize);
            button.setFrame(rect(10., y, SIDE - 20., 32.));
            root.addSubview(&button);
            button
        });
        let groups = groups.collect();

        let bold = NSFont::boldSystemFontOfSize(22.);
        let title = label(GROUPS[0], &bold, &NSColor::labelColor(), rect(SIDE + EDGE - 2., 26., 400., 30.), mtm);
        root.addSubview(&title);

        // SAFETY: `hour:` is a method of the app, which lives as long as the program.
        let slider = unsafe { NSSlider::sliderWithValue_minValue_maxValue_target_action(0., 0., 24., Some(app), Some(sel!(hour:)), mtm) };
        slider.setControlSize(NSControlSize::Small);
        slider.setFrame(rect(width - EDGE - 180., 32., 180., 20.));
        slider.setAccessibilityLabel(Some(ns_string!("Hour of the day")));
        root.addSubview(&slider);
        // SAFETY: a constant of the system.
        let digits = NSFont::monospacedDigitSystemFontOfSize_weight(12., unsafe { NSFontWeightRegular });
        let time = label("", &digits, &NSColor::secondaryLabelColor(), rect(width - EDGE - 234., 34., 44., 16.), mtm);
        time.setAlignment(NSTextAlignment::Right);
        root.addSubview(&time);

        let list = flipped(rect(0., 0., width - SIDE, list_height(rows)), mtm);
        let scroll = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), rect(SIDE, TOP - ROOM, width - SIDE, height - TOP + ROOM));
        scroll.setHasVerticalScroller(true);
        scroll.setDrawsBackground(false);
        scroll.setDocumentView(Some(&list));
        root.addSubview(&scroll);

        let cards = SCENES.iter().enumerate().map(|(i, kind)| {
            let view = flipped(rect(0., 0., PICTURE.width, HIGH), mtm);
            let picture = NSView::initWithFrame(NSView::alloc(mtm), rect(0., 0., PICTURE.width, PICTURE.height));
            picture.setWantsLayer(true);
            let preview = Preview::new(kind, super::hour());
            let plate = Plate::new(preview.scene.canvas(), rect(0., 0., PICTURE.width, PICTURE.height));
            if let Some(layer) = picture.layer() {
                layer.setCornerRadius(10.);
                layer.setMasksToBounds(true);
                layer.addSublayer(&plate.layer);
            }
            let tick = NSImageView::initWithFrame(NSImageView::alloc(mtm), rect(PICTURE.width - 32., 10., 22., 22.));
            tick.setImage(sign("checkmark.circle.fill").as_deref());
            tick.setImageScaling(NSImageScaling::ScaleProportionallyUpOrDown);
            tick.setContentTintColor(Some(&NSColor::whiteColor()));
            // Over all of the card: any part of it can be clicked, and the keyboard and VoiceOver find one thing.
            // SAFETY: `scene:` is a method of the app, which lives as long as the program.
            let button = unsafe { NSButton::buttonWithTitle_target_action(ns_string!(""), Some(app), Some(sel!(scene:)), mtm) };
            button.setBordered(false);
            button.setTag(i as isize);
            button.setFrame(rect(0., 0., PICTURE.width, HIGH));
            button.setAccessibilityLabel(Some(&NSString::from_str(&format!("{}, {}", kind.name, kind.line))));
            let name = label(kind.name, &NSFont::boldSystemFontOfSize(13.), &NSColor::labelColor(), rect(0., PICTURE.height + 8., PICTURE.width, 18.), mtm);
            let line = label(kind.line, &NSFont::systemFontOfSize(12.), &NSColor::secondaryLabelColor(), rect(0., PICTURE.height + 26., PICTURE.width, 17.), mtm);
            for part in [&*picture, &name, &line, &tick, &button] as [&NSView; 5] {
                view.addSubview(part);
            }
            list.addSubview(&view);
            Card { view, picture, tick, button, plate, preview }
        });
        let cards = cards.collect();
        let mut picker = Picker { window, cards, groups, search, list, lit, title, hour: 0., slider, time, fresh: true };
        picker.show_group(0);
        picker
    }

    pub fn open(&mut self, scene: &str, hour: f64) {
        if !self.search.stringValue().is_empty() {
            self.show_group(0);
        }
        self.slider.setDoubleValue(hour);
        self.show_hour(hour);
        self.mark(scene);
        // The system may not make the app the active one, as it has no Dock icon: the window comes to the front all the same.
        NSApplication::sharedApplication(self.window.mtm()).activate();
        self.window.makeKeyAndOrderFront(None);
        self.window.orderFrontRegardless();
    }

    /// Puts every card at this hour.
    pub fn show_hour(&mut self, hour: f64) {
        self.fresh = true;
        self.hour = hour;
        let time = NSString::from_str(&clock(hour));
        self.time.setStringValue(&time);
        self.slider.setAccessibilityValueDescription(Some(&time));
    }

    /// Only the scenes of one group.
    pub fn show_group(&mut self, group: usize) {
        self.search.setStringValue(ns_string!(""));
        self.show(group, "");
    }

    /// Only the scenes that a text finds, whatever their group.
    pub fn find(&mut self, text: &str) {
        self.show(0, text);
    }

    pub fn go_to_search(&self) {
        self.window.makeFirstResponder(Some(&self.search));
    }

    /// The scenes that are looked for, from the first place on.
    fn show(&mut self, group: usize, text: &str) {
        self.fresh = true;
        for (i, button) in self.groups.iter().enumerate() {
            button.setAccessibilitySelected(i == group);
        }
        self.lit.setFrameOrigin(NSPoint::new(10., FIRST + group as f64 * 36.));
        let mut place = 0;
        for (card, kind) in self.cards.iter().zip(&SCENES) {
            let there = kind.is_in(group, text);
            card.view.setHidden(!there);
            if there {
                let (x, y) = ((place % ACROSS) as f64, (place / ACROSS) as f64);
                card.view.setFrameOrigin(NSPoint::new(EDGE + x * (PICTURE.width + GAP), ROOM + y * (HIGH + GAP)));
                place += 1;
            }
        }
        self.title.setStringValue(&NSString::from_str(if place == 0 { "No scene found" } else { GROUPS[group] }));
        self.list.setFrameSize(NSSize::new(self.list.frame().size.width, list_height(place.div_ceil(ACROSS) as f64)));
        self.list.scrollPoint(NSPoint::new(0., 0.));
    }

    /// Shows which scene is on the desktop.
    pub fn mark(&self, scene: &str) {
        if let Some(layer) = self.lit.layer() {
            layer.setCornerRadius(7.);
            layer.setBackgroundColor(Some(&NSColor::labelColor().colorWithAlphaComponent(0.12).CGColor()));
        }
        for (card, kind) in self.cards.iter().zip(&SCENES) {
            let on = kind.id == scene;
            card.tick.setHidden(!on);
            card.button.setAccessibilitySelected(on);
            if let Some(layer) = card.picture.layer() {
                let colour = if on { NSColor::controlAccentColor() } else { NSColor::separatorColor() };
                layer.setBorderWidth(if on { 3. } else { 1. });
                layer.setBorderColor(Some(&colour.CGColor()));
            }
        }
    }

    pub fn draw(&mut self, calm: bool) {
        if !self.window.occlusionState().contains(NSWindowOcclusionState::Visible) || (calm && !self.fresh) {
            return;
        }
        let fresh = std::mem::take(&mut self.fresh);
        let pointer = self.window.mouseLocationOutsideOfEventStream();
        for card in self.cards.iter_mut().filter(|card| fresh || !NSIsEmptyRect(card.view.visibleRect())) {
            let at = card.view.convertPoint_fromView(pointer, None);
            let pointed = !calm && NSPointInRect(at, card.view.visibleRect());
            card.preview.step(self.hour, if calm { 0. } else { FRAME }, pointed);
            card.plate.show(card.preview.scene.canvas());
        }
    }
}
