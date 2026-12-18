use gpui_kit::{
    base::{
        Disableable,
        input::{Diagnostic, DiagnosticSeverity, EditorState, InputEvent, InputState, Position},
    },
    component::{
        ActiveTheme, Theme, ThemeMode, WindowExt,
        button::{Button, ButtonVariants},
        input::{Editor, Input},
        label::Label,
        notification::Notification,
    },
    prelude::FluentBuilder,
    *,
};
use nakku_mock::{
    server,
    store::{MockRoute, MockStore},
};

struct Nakku {
    store: MockStore,
    method_input: Entity<InputState>,
    path_input: Entity<InputState>,
    editor: Entity<EditorState>,
    error: Option<SharedString>,
    _subscriptions: Vec<Subscription>,
}

impl Nakku {
    fn new(store: MockStore, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let editor = cx.new(|cx| {
            EditorState::new(window, cx)
                .language("json")
                .line_number(true)
                .folding(true)
                .show_whitespaces(true)
                .scroll_bounce(true)
                .active_line_only_when_focused(true)
                .default_value(
                    "{\n  \"sample\": \"code\",\n  \"count\": 123,\n  \"ok\": true,\n  \"empty\": null\n}",
                )
        });

        let error = validate_json(&editor, cx);
        let subscription =
            cx.subscribe_in(&editor, window, |this, state, event: &InputEvent, _, cx| {
                if matches!(event, InputEvent::Change) {
                    this.error = validate_json(&state, cx);
                    cx.notify();
                }
            });

        let method_input = cx.new(|cx| InputState::new(window, cx).default_value("GET"));
        let path_input = cx.new(|cx| InputState::new(window, cx).default_value("/sample"));
        Self {
            store,
            method_input,
            path_input,
            editor,
            error,
            _subscriptions: vec![subscription],
        }
    }
}

fn validate_json(editor: &Entity<EditorState>, cx: &mut App) -> Option<SharedString> {
    let text = editor.read(cx).value();
    let result = serde_json::from_str::<serde_json::Value>(text.as_str());

    editor.update(cx, |state, cx| {
        if let Some(set) = state.diagnostics_mut() {
            set.clear();
            if let Err(err) = &result {
                let line = err.line().saturating_sub(1) as u32;
                let col = err.column().saturating_sub(1) as u32;
                let range = Position::new(line, col)..Position::new(line, col + 1);
                set.push(
                    Diagnostic::new(range, err.to_string())
                        .with_severity(DiagnosticSeverity::Error),
                );
            }
        }
        cx.notify();
    });

    result.err().map(|e| e.to_string().into())
}

impl Render for Nakku {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_dark = cx.theme().mode.is_dark();

        div()
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .p_4()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(Label::new("http://127.0.0.1:8080"))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(
                        Button::new("registerJson")
                            .primary()
                            .label("Register")
                            .disabled(self.error.is_some())
                            .on_click(cx.listener(|this, _, window, cx| {
                                if this.error.is_none() {
                                    let method =
                                        this.method_input.read(cx).value().trim().to_string();
                                    let path = this.path_input.read(cx).value().trim().to_string();
                                    let body = this.editor.read(cx).value().to_string();
                                    this.store.upsert(MockRoute {
                                        method,
                                        path,
                                        status: 200,
                                        body,
                                    });
                                    cx.notify();
                                    window
                                        .push_notification(Notification::success("Registered"), cx);
                                }
                            })),
                    )
                    .child(
                        Button::new("toggle-theme")
                            .label(if is_dark { "Light" } else { "Dark" })
                            .on_click(|_, window, cx| {
                                let next = if cx.theme().mode.is_dark() {
                                    ThemeMode::Light
                                } else {
                                    ThemeMode::Dark
                                };
                                Theme::change(next, Some(window), cx);
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .w_full()
                    .gap_2()
                    .child(Input::new(&self.method_input).w(px(100.)))
                    .child(Input::new(&self.path_input).flex_1()),
            )
            .child(
                Editor::new(&self.editor)
                    .w_full()
                    .h(px(320.))
                    .when(self.error.is_some(), |this| {
                        this.border_color(cx.theme().danger)
                    }),
            )
            .when_some(self.error.clone(), |this, err| {
                this.child(Label::new(err).text_color(cx.theme().danger))
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .w_full()
                    .gap_1()
                    .children(self.store.list().into_iter().enumerate().map(|(ix, route)| {
                        let label = format!("{} {}", route.method, route.path);
                        let route_for_load = route.clone();
                        let route_for_del = route;

                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                Button::new(("route", ix))
                                    .ghost()
                                    .flex_1()
                                    .label(label)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        let r = &route_for_load;
                                        this.method_input.update(cx, |s, cx| {
                                            s.set_value(r.method.clone(), window, cx)
                                        });
                                        this.path_input.update(cx, |s, cx| {
                                            s.set_value(r.path.clone(), window, cx)
                                        });
                                        this.editor.update(cx, |s, cx| {
                                            s.set_value(r.body.clone(), window, cx)
                                        });
                                        this.error = validate_json(&this.editor, cx);
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Button::new(("delete", ix))
                                    .danger()
                                    .label("Delete")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.store
                                            .remove(&route_for_del.method, &route_for_del.path);
                                        cx.notify();
                                    })),
                            )
                    })),
            )
    }
}

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        let store = MockStore::new();
        server::spawn(([127, 0, 0, 1], 8080).into(), store.clone());
        Theme::change(ThemeMode::Dark, None, cx);

        open_window(WindowOptions::default(), cx, |window, cx| {
            cx.new(|cx| Nakku::new(store, window, cx))
        })
        .detach_and_log_err(cx);
    });
}
