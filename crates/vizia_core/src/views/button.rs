use crate::prelude::*;

/// A simple push button with an action and a contained view.
///
/// # Examples
///
/// ## Button with an action
///
/// A button can be used to call an action when pressed. Usually this is an
/// event that is being emitted.
///
/// ```
/// # use vizia_core::prelude::*;
/// #
/// # enum AppEvent {
/// #     Action,
/// # }
/// #
/// # let cx = &mut Context::default();
/// #
/// Button::new(cx, |cx| cx.emit(AppEvent::Action), |cx| Label::new(cx, "Text"));
/// ```
///
/// ## Button without an action
///
/// A button can be used without an action and therefore do nothing when pressed.
/// This is useful for prototyping and testing out the different styling options of
/// a button without having to add an action.
///
/// ```
/// # use vizia_core::prelude::*;
/// #
/// # let cx = &mut Context::default();
/// #
/// Button::new(cx, |_| {}, |cx| Label::new(cx, "Text"));
/// ```
///
/// ## Button containing multiple views
///
/// A button can contain more than just a single view or label inside of it. This can
/// for example be done by using a [`HStack`](crate::prelude::HStack) or [`VStack`](crate::prelude::VStack).
///
/// ```
/// # use vizia_core::prelude::*;
/// #
/// # let cx = &mut Context::default();
/// #
/// Button::new(
///     cx,
///     |_| {},
///     |cx| {
///         HStack::new(cx, |cx| {
///             Label::new(cx, "Hello");
///             Label::new(cx, "World");
///         })
///     },
/// );
/// ```
pub struct Button {
    action: Option<Box<dyn Fn(&mut EventContext)>>,
}

impl Button {
    /// Creates a new button.
    ///
    /// # Examples
    ///
    /// ```
    /// # use vizia_core::prelude::*;
    /// #
    /// # let cx = &mut Context::default();
    /// #
    /// Button::new(cx, |_| {}, |cx| Label::new(cx, "Text"));
    /// ```
    pub fn new<A, C, V>(cx: &mut Context, action: A, content: C) -> Handle<Self>
    where
        A: 'static + Fn(&mut EventContext),
        C: FnOnce(&mut Context) -> Handle<V>,
        V: 'static + View,
    {
        Self { action: Some(Box::new(action)) }
            .build(cx, move |cx| {
                (content)(cx).hoverable(false).class("inner");
            })
            .role(Role::Button)
            .default_action_verb(DefaultActionVerb::Click)
            .cursor(CursorIcon::Hand)
            .navigable(true)
    }
}

impl View for Button {
    fn element(&self) -> Option<&'static str> {
        Some("button")
    }

    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        event.map(|window_event, meta| match window_event {
            WindowEvent::PressDown { mouse } => {
                // A queued MouseUp may already have run before this deferred PressDown.
                if *mouse && cx.mouse().left.state == MouseButtonState::Pressed {
                    cx.capture();
                }
                cx.focus();
            }

            WindowEvent::Press { .. } => {
                if meta.target == cx.current() {
                    if let Some(callback) = &self.action {
                        (callback)(cx);
                    }
                }
            }

            WindowEvent::MouseUp(button) if *button == MouseButton::Left => {
                cx.release();
            }

            WindowEvent::ActionRequest(action) => match action.action {
                Action::Default => {
                    if let Some(callback) = &self.action {
                        (callback)(cx);
                    }
                }

                _ => {}
            },

            _ => {}
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::EventManager;
    use std::{cell::RefCell, rc::Rc};

    fn button(cx: &mut Context, clicks: &Rc<RefCell<Vec<Entity>>>) -> Entity {
        let clicks = Rc::clone(clicks);
        Button::new(cx, move |cx| clicks.borrow_mut().push(cx.current()), Element::new).entity()
    }

    fn dispatch(cx: &mut Context, events: impl IntoIterator<Item = WindowEvent>) {
        for event in events {
            cx.emit(event);
        }
        let mut manager = EventManager::new();
        while manager.flush_events(cx) {}
    }

    #[test]
    fn batched_click_does_not_capture_the_next_click() {
        let mut cx = Context::default();
        let clicks = Rc::default();
        let a = button(&mut cx, &clicks);
        let b = button(&mut cx, &clicks);

        let mut click = |target| {
            cx.hovered = target;
            dispatch(
                &mut cx,
                [
                    WindowEvent::MouseDown(MouseButton::Left),
                    WindowEvent::MouseUp(MouseButton::Left),
                ],
            );
            assert_eq!(cx.captured, Entity::null());
            assert_eq!(cx.focused, target);
        };

        click(a);
        assert_eq!(*clicks.borrow(), [a]);
        click(b);
        assert_eq!(*clicks.borrow(), [a, b]);
    }

    #[test]
    fn held_button_captures_until_release() {
        let mut cx = Context::default();
        let clicks = Rc::default();
        let a = button(&mut cx, &clicks);
        cx.hovered = a;
        dispatch(&mut cx, [WindowEvent::MouseDown(MouseButton::Left)]);
        assert_eq!(cx.captured, a);
        assert!(clicks.borrow().is_empty());

        dispatch(&mut cx, [WindowEvent::MouseUp(MouseButton::Left)]);
        assert_eq!(cx.captured, Entity::null());
        assert_eq!(*clicks.borrow(), [a]);
    }

    #[test]
    fn release_outside_clears_capture_without_clicking() {
        let mut cx = Context::default();
        let clicks = Rc::default();
        cx.hovered = button(&mut cx, &clicks);
        dispatch(&mut cx, [WindowEvent::MouseDown(MouseButton::Left)]);
        assert_eq!(cx.captured, cx.hovered);

        cx.hovered = Entity::root();
        dispatch(&mut cx, [WindowEvent::MouseUp(MouseButton::Left)]);
        assert_eq!(cx.captured, Entity::null());
        assert!(clicks.borrow().is_empty());
    }

    #[test]
    fn keyboard_activation_does_not_capture() {
        let mut cx = Context::default();
        let clicks = Rc::default();
        let a = button(&mut cx, &clicks);
        cx.focused = a;
        dispatch(&mut cx, [WindowEvent::KeyDown(Code::Space, None)]);
        assert_eq!(cx.captured, Entity::null());
        assert!(clicks.borrow().is_empty());

        dispatch(&mut cx, [WindowEvent::KeyUp(Code::Space, None)]);
        assert_eq!(*clicks.borrow(), [a]);
    }
}
