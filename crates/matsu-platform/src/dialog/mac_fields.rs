//! The fields of the save panel of macOS ([`Request::extras`](super::Request::extras)): the
//! `accessoryView` of `NSSavePanel`. Each list (label above, list, then the check boxes that
//! follow it) is a column; the columns sit side by side in one row at the right edge of the view,
//! which grows with the panel ([`super::groups`]). Not run by CI (CI only builds it); the user
//! checks it on a Mac.

#![expect(unsafe_code, reason = "calls libc through FFI, which needs unsafe")]

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAccessibility, NSAutoresizingMaskOptions, NSButton, NSControlStateValueOff,
    NSControlStateValueOn, NSLayoutAttribute, NSLayoutConstraint, NSLayoutRelation, NSPopUpButton,
    NSStackView, NSTextField, NSUserInterfaceLayoutOrientation, NSView,
};
use objc2_foundation::{NSArray, NSPoint, NSRect, NSSize, NSString};

use super::{Extra, ExtraValue, Follow};

/// The space around the row, and between its columns.
const MARGIN: f64 = 12.;

/// The least width of a list.
const LIST_WIDTH: f64 = 180.;

/// One field that was made, to read back.
enum Control {
    Combo(Retained<NSPopUpButton>),
    Check(Retained<NSButton>),
}

/// The fields in the panel. Keep it alive until the panel is closed: the panel does not own the
/// object that answers a choice in a list.
pub(super) struct Fields {
    pub view: Retained<NSView>,
    controls: Vec<Control>,
    _target: Option<Retained<Follower>>,
}

impl Fields {
    pub(super) fn new(
        mtm: MainThreadMarker,
        extras: &[Extra],
        follow: Option<&Follow>,
    ) -> Option<Self> {
        if extras.is_empty() {
            return None;
        }
        // `extras[i]` is made once, in the order of the request, so that `controls` lines up with
        // the fields of `Chosen::extras`; a `Recent` (left out before the panel is made) makes none.
        let mut made: Vec<Option<Vec<Retained<NSView>>>> = Vec::new();
        let mut controls = Vec::new();
        for extra in extras {
            match extra {
                Extra::Combo {
                    label,
                    items,
                    selected,
                } => {
                    let text = NSTextField::labelWithString(&NSString::from_str(label), mtm);
                    let list = NSPopUpButton::initWithFrame_pullsDown(
                        mtm.alloc(),
                        NSRect::new(NSPoint::ZERO, NSSize::new(180., 26.)),
                        false,
                    );
                    for item in items {
                        list.addItemWithTitle(&NSString::from_str(item));
                    }
                    list.selectItemAtIndex(*selected as isize);
                    // Never narrower than a list that shows its longest item (the pop-up button is
                    // sized from the selected item otherwise).
                    list.setTranslatesAutoresizingMaskIntoConstraints(false);
                    NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&[
                        min_width(&list, LIST_WIDTH),
                    ]));
                    // The label names the list for VoiceOver and the Accessibility API.
                    list.setAccessibilityLabel(Some(&NSString::from_str(label)));
                    made.push(Some(vec![
                        Retained::into_super(Retained::into_super(text)),
                        Retained::into_super(Retained::into_super(Retained::into_super(
                            list.clone(),
                        ))),
                    ]));
                    controls.push(Control::Combo(list));
                }
                Extra::Check {
                    label,
                    checked,
                    enabled,
                } => {
                    // SAFETY: no target and no action: a plain check box.
                    let check = unsafe {
                        NSButton::checkboxWithTitle_target_action(
                            &NSString::from_str(label),
                            None,
                            None,
                            mtm,
                        )
                    };
                    check.setState(state_of(*checked));
                    check.setEnabled(*enabled);
                    made.push(Some(vec![Retained::into_super(Retained::into_super(
                        check.clone(),
                    ))]));
                    controls.push(Control::Check(check));
                }
                // Left out before the panel is made (`show_with_extras`): the panel cannot change
                // its name field or its folder from a list.
                Extra::Recent { .. } => made.push(None),
            }
        }
        // One column per group: the label, the list, the check boxes of the list.
        let columns: Vec<Retained<NSView>> = super::groups::groups(extras)
            .into_iter()
            .map(|group| {
                let views: Vec<Retained<NSView>> = group
                    .into_iter()
                    .filter_map(|i| made[i].take())
                    .flatten()
                    .collect();
                let column =
                    NSStackView::stackViewWithViews(&NSArray::from_retained_slice(&views), mtm);
                column.setOrientation(NSUserInterfaceLayoutOrientation::Vertical);
                column.setAlignment(NSLayoutAttribute::Leading);
                column.setSpacing(4.);
                let column: Retained<NSView> = Retained::into_super(column);
                column.setFrameSize(column.fittingSize());
                column
            })
            .collect();
        let row = NSStackView::stackViewWithViews(&NSArray::from_retained_slice(&columns), mtm);
        row.setOrientation(NSUserInterfaceLayoutOrientation::Horizontal);
        row.setAlignment(NSLayoutAttribute::Top);
        row.setSpacing(MARGIN);
        let row: Retained<NSView> = Retained::into_super(row);
        let size = row.fittingSize();
        // The save panel lays the accessory view out with Auto Layout, and an autoresizing mask on
        // the row loses to it (seen on macOS 26: the row sat at the left). So the container takes
        // the width of the panel, and constraints pin the row to its trailing edge.
        let view = NSView::initWithFrame(
            mtm.alloc(),
            NSRect::new(
                NSPoint::ZERO,
                NSSize::new(size.width + 2. * MARGIN, size.height + 2. * MARGIN),
            ),
        );
        view.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable);
        view.addSubview(&row);
        row.setTranslatesAutoresizingMaskIntoConstraints(false);
        let constraints = [
            pin(
                &row,
                NSLayoutAttribute::Trailing,
                NSLayoutRelation::Equal,
                &view,
                -MARGIN,
            ),
            pin(
                &row,
                NSLayoutAttribute::Leading,
                NSLayoutRelation::GreaterThanOrEqual,
                &view,
                MARGIN,
            ),
            pin(
                &row,
                NSLayoutAttribute::Top,
                NSLayoutRelation::Equal,
                &view,
                MARGIN,
            ),
            pin(
                &row,
                NSLayoutAttribute::Bottom,
                NSLayoutRelation::Equal,
                &view,
                -MARGIN,
            ),
        ];
        NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&constraints));
        // BOM in step with the encoding (`OnItemSelected` of Sakura): the list tells the target
        let target = follow.and_then(|follow| {
            let (Some(Control::Combo(list)), Some(Control::Check(check))) =
                (controls.get(follow.combo), controls.get(follow.check))
            else {
                return None;
            };
            let target = Follower::new(mtm, follow.clone(), list.clone(), check.clone());
            let any: &AnyObject = &target;
            // SAFETY: the target is the `Follower`, which the dialog keeps for as long as the list.
            unsafe { list.setTarget(Some(any)) };
            // SAFETY: `choose:` is defined by `Follower` with this one argument.
            unsafe { list.setAction(Some(sel!(choose:))) };
            Some(target)
        });
        Some(Self {
            view,
            controls,
            _target: target,
        })
    }

    /// The value of every field, in the order of the request.
    pub(super) fn values(&self) -> Vec<ExtraValue> {
        self.controls
            .iter()
            .map(|control| match control {
                Control::Combo(list) => {
                    ExtraValue::Combo(list.indexOfSelectedItem().max(0) as usize)
                }
                Control::Check(check) => ExtraValue::Check(check.state() == NSControlStateValueOn),
            })
            .collect()
    }
}

fn state_of(on: bool) -> isize {
    if on {
        NSControlStateValueOn
    } else {
        NSControlStateValueOff
    }
}

struct FollowerState {
    follow: Follow,
    list: Retained<NSPopUpButton>,
    check: Retained<NSButton>,
}

define_class!(
    // SAFETY: NSObject has no requirements for subclasses that this breaks, and Follower does not
    // implement Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "MatsuSaveFieldsFollower"]
    #[ivars = FollowerState]
    struct Follower;

    unsafe impl NSObjectProtocol for Follower {}

    impl Follower {
        /// The action of the list: the check box takes the state the rule says for the item.
        #[unsafe(method(choose:))]
        fn choose(&self, _sender: Option<&AnyObject>) {
            let state = self.ivars();
            let index = state.list.indexOfSelectedItem().max(0) as usize;
            let (enabled, checked) = (state.follow.rule)(index);
            state.check.setEnabled(enabled);
            state.check.setState(state_of(checked));
        }
    }
);

impl Follower {
    fn new(
        mtm: MainThreadMarker,
        follow: Follow,
        list: Retained<NSPopUpButton>,
        check: Retained<NSButton>,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(FollowerState {
            follow,
            list,
            check,
        });
        // SAFETY: NSObject's initializer.
        unsafe { msg_send![super(this), init] }
    }
}

/// `view.attribute <relation> other.attribute + constant`.
fn pin(
    view: &NSView,
    attribute: NSLayoutAttribute,
    relation: NSLayoutRelation,
    other: &NSView,
    constant: f64,
) -> Retained<NSLayoutConstraint> {
    // SAFETY: both are views of the same hierarchy; plain attributes.
    unsafe {
        NSLayoutConstraint::constraintWithItem_attribute_relatedBy_toItem_attribute_multiplier_constant(
            view, attribute, relation, Some(other), attribute, 1., constant,
        )
    }
}

/// `view.width >= width`.
fn min_width(view: &NSView, width: f64) -> Retained<NSLayoutConstraint> {
    // SAFETY: a constant constraint on one view.
    unsafe {
        NSLayoutConstraint::constraintWithItem_attribute_relatedBy_toItem_attribute_multiplier_constant(
            view,
            NSLayoutAttribute::Width,
            NSLayoutRelation::GreaterThanOrEqual,
            None,
            NSLayoutAttribute::NotAnAttribute,
            1.,
            width,
        )
    }
}
