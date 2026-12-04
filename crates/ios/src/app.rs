// The classic app-delegate window API is the simplest one that works without a scene manifest.
#![allow(deprecated)]

use std::cell::Cell;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{ClassType, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, sel};
use objc2_foundation::{NSObjectProtocol, NSString};
use objc2_ui_kit::{
    UIApplication, UIApplicationDelegate, UIColor, UILabel, UIResponder,
    UIScreen, UITapGestureRecognizer, UIView, UIViewController, UIWindow,
};

#[derive(Default)]
struct Ivars {
    taps: Cell<u32>,
    label: Cell<Option<*const UILabel>>,
}

define_class!(
    #[unsafe(super(UIResponder))]
    #[thread_kind = MainThreadOnly]
    #[name = "SonoraAppDelegate"]
    #[ivars = Ivars]
    struct AppDelegate;

    unsafe impl NSObjectProtocol for AppDelegate {}

    unsafe impl UIApplicationDelegate for AppDelegate {
        #[unsafe(method(application:didFinishLaunchingWithOptions:))]
        fn did_finish_launching(
            &self,
            _application: &UIApplication,
            _options: Option<&AnyObject>,
        ) -> bool {
            let mtm = self.mtm();
            let screen = UIScreen::mainScreen(mtm);
            let window = UIWindow::initWithFrame(UIWindow::alloc(mtm), screen.bounds());
            let controller = UIViewController::new(mtm);
            let view: Retained<UIView> = controller.view().expect("view controller has a view");
            view.setBackgroundColor(Some(&UIColor::colorWithRed_green_blue_alpha(
                0.09, 0.09, 0.12, 1.0,
            )));
            let label = UILabel::new(mtm);
            label.setText(Some(&NSString::from_str("Sonora on iOS: tap anywhere")));
            // SAFETY: called on the main thread with a valid colour.
            unsafe { label.setTextColor(Some(&UIColor::whiteColor())) };
            label.setFrame(screen.bounds());
            label.setTextAlignment(objc2_ui_kit::NSTextAlignment::Center);
            view.addSubview(&label);

            let tap = unsafe {
                UITapGestureRecognizer::initWithTarget_action(
                    UITapGestureRecognizer::alloc(mtm),
                    Some(self),
                    Some(sel!(tapped:)),
                )
            };
            view.addGestureRecognizer(&tap);
            self.ivars().label.set(Some(Retained::as_ptr(&label)));
            // The view hierarchy keeps the label alive for the life of the app.
            std::mem::forget(label);

            window.setRootViewController(Some(&controller));
            window.makeKeyAndVisible();
            std::mem::forget(window);
            std::mem::forget(tap);
            true
        }
    }

    impl AppDelegate {
        #[unsafe(method(tapped:))]
        fn tapped(&self, _sender: Option<&AnyObject>) {
            let taps = self.ivars().taps.get() + 1;
            self.ivars().taps.set(taps);
            if let Some(label) = self.ivars().label.get() {
                // SAFETY: the label was leaked in `did_finish_launching` and is never freed.
                let label = unsafe { &*label };
                label.setText(Some(&NSString::from_str(&format!("Taps: {taps}"))));
            }
        }
    }
);

pub fn run() {
    let mtm = MainThreadMarker::new().expect("main runs on the main thread");
    let delegate = NSString::from_class(AppDelegate::class());
    UIApplication::main(None, Some(&delegate), mtm);
}
