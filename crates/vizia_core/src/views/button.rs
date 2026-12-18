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
                // PressDown can bubble from a child or arrive after a release and another press.
                if *mouse
                    && meta.target == cx.current()
                    && cx.mouse().left.state == MouseButtonState::Pressed
                    && cx.mouse().left.pressed == cx.current()
                {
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
            cx.emit_custom(Event::new(event).origin(Entity::root()).target(Entity::root()));
        }
        let mut manager = EventManager::new();
        while manager.flush_events(cx) {}
    }

    fn place_side_by_side(cx: &mut Context, a: Entity, b: Entity) {
        cx.cache.set_bounds(Entity::root(), BoundingBox { x: 0.0, y: 0.0, w: 40.0, h: 20.0 });
        cx.cache.set_bounds(a, BoundingBox { x: 0.0, y: 0.0, w: 20.0, h: 20.0 });
        cx.cache.set_bounds(b, BoundingBox { x: 20.0, y: 0.0, w: 20.0, h: 20.0 });
    }

    #[test]
    fn batched_click_does_not_capture_the_next_click() {
        let mut cx = Context::default();
        let clicks = Rc::default();
        let a = button(&mut cx, &clicks);
        let b = button(&mut cx, &clicks);
        place_side_by_side(&mut cx, a, b);
        dispatch(&mut cx, [WindowEvent::MouseEnter]);

        let mut click = |target, x| {
            dispatch(
                &mut cx,
                [
                    WindowEvent::MouseMove(x, 10.0),
                    WindowEvent::MouseDown(MouseButton::Left),
                    WindowEvent::MouseUp(MouseButton::Left),
                ],
            );
            assert_eq!(cx.captured, Entity::null());
            assert_eq!(cx.focused, target);
        };

        click(a, 10.0);
        assert_eq!(*clicks.borrow(), [a]);
        click(b, 30.0);
        assert_eq!(*clicks.borrow(), [a, b]);
    }

    #[test]
    fn deferred_press_does_not_steal_capture_from_a_later_mouse_down() {
        let mut cx = Context::default();
        let clicks = Rc::default();
        let a = button(&mut cx, &clicks);
        let b = Element::new(&mut cx)
            .on_mouse_down(|cx, _| cx.capture())
            .on_mouse_up(|cx, _| cx.release())
            .entity();
        place_side_by_side(&mut cx, a, b);

        dispatch(
            &mut cx,
            [
                WindowEvent::MouseEnter,
                WindowEvent::MouseMove(10.0, 10.0),
                WindowEvent::MouseDown(MouseButton::Left),
                WindowEvent::MouseUp(MouseButton::Left),
                WindowEvent::MouseMove(30.0, 10.0),
                WindowEvent::MouseDown(MouseButton::Left),
            ],
        );
        assert_eq!(*clicks.borrow(), [a]);
        assert_eq!(cx.mouse.left.pressed, b);
        assert_eq!(cx.captured, b);

        dispatch(
            &mut cx,
            [WindowEvent::MouseMove(10.0, 10.0), WindowEvent::MouseUp(MouseButton::Left)],
        );
        assert_eq!(cx.captured, Entity::null());
    }

    #[test]
    fn bubbled_press_does_not_steal_capture_from_child() {
        let mut cx = Context::default();
        let clicks = Rc::default();
        let parent = button(&mut cx, &clicks);
        let child = cx.with_current(parent, |cx| {
            Element::new(cx).on_mouse_down(|cx, _| cx.capture()).entity()
        });
        cx.hovered = child;
        cx.mouse.cursorx = 10.0;
        dispatch(&mut cx, [WindowEvent::MouseDown(MouseButton::Left)]);
        assert_eq!(cx.captured, child);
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
