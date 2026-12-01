//! The master-password prompt for a reprompt-protected item.

use gpui_kit::component::button::*;
use gpui_kit::component::input::Input;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

use rust_i18n::t;

use super::{Root, problem_text};

impl Root {
    pub(super) fn render_reprompt(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let Some(pane) = &self.reprompt else {
            return div();
        };
        let name = pane.name.clone();
        let password = self.reprompt_password.clone();
        let busy = pane.busy;
        let action = pane.action;
        let problem = pane
            .problem
            .as_ref()
            .map(|problem| problem_text(Some(problem)));
        let focus = pane.focus.clone();
        let muted = cx.theme().muted_foreground;
        let danger = cx.theme().danger;
        let border = cx.theme().border;

        let overlay = super::modal_overlay().on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, window, cx| this.close_reprompt(window, cx)),
        );

        let card = v_flex()
            .id("reprompt-dialog")
            .w(px(420.))
            .max_w_full()
            .role(Role::Dialog)
            .aria_label(t!("reprompt.title"))
            .bg(cx.theme().background)
            .border_1()
            .border_color(border)
            .rounded_lg()
            .p_5()
            .gap_4()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::BOLD)
                            .child(t!("reprompt.title")),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(muted)
                            .child(t!("reprompt.body", name = name)),
                    ),
            )
            .child(
                v_flex()
                    .gap_1()
                    .child(
                        div()
                            .text_sm()
                            .text_color(muted)
                            .child(t!("login.password")),
                    )
                    .child(
                        Input::new(&password)
                            .id("reprompt-password")
                            .aria_label(t!("login.password"))
                            .disabled(busy),
                    ),
            )
            .when_some(problem, |this, problem| {
                this.child(
                    div()
                        .id("reprompt-problem")
                        .role(Role::Alert)
                        .text_sm()
                        .text_color(danger)
                        .child(problem),
                )
            })
            .child(
                h_flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        Button::new("reprompt-cancel")
                            .ghost()
                            .label(t!("common.cancel"))
                            .disabled(busy)
                            .on_click(
                                cx.listener(|this, _, window, cx| this.close_reprompt(window, cx)),
                            ),
                    )
                    .child(
                        Button::new("reprompt-confirm")
                            .primary()
                            .label(match action {
                                super::RepromptAction::OpenDetail => t!("reprompt.confirm"),
                                super::RepromptAction::CopyPassword => t!("detail.copy"),
                            })
                            .loading(busy)
                            .on_click(cx.listener(|this, _, _, cx| this.submit_reprompt(cx))),
                    ),
            );

        overlay.child(card.focus_trap("reprompt-dialog-trap", &focus))
    }
}
