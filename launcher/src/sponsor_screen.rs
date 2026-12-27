//! 赞助弹窗：收款码在启动器里直接用一张图显示（不再打开系统看图器）。
//!
//! 点击「赞助」时 [`horizon_launcher::sponsor::request`] 只留一个标记，每 80 ms 的
//! drain 用 [`Launcher::sponsor_tick`] 取走并打开这里的遮罩，点任意处关闭。
use super::*;
use crate::glass_ui::{self as ui, white};
use crate::picture_cache::Look;
use horizon_launcher::sponsor;
use horizon_theme::glass::radius;

/// 收款码画多大（点）：手机对着屏幕也能扫。
const CODE: f32 = 320.;

impl Launcher {
    /// 从 drain 里取走一次「赞助」点击；打开弹窗时返回 `true`。
    pub(super) fn sponsor_tick(&mut self) -> bool {
        if !sponsor::wanted() {
            return false;
        }
        self.sponsor_open = true;
        true
    }

    /// 收款码弹窗：图片在遮罩中央，点任意处关闭。
    pub(super) fn sponsor_screen(&mut self, cx: &mut Context<Self>) -> Stateful<Div> {
        let picture = sponsor::image().and_then(|path| {
            self.picture(&path, Look::Fit((CODE * self.scale_factor) as u32), cx)
        });
        let card = ui::dialog_plate(radius::MODAL)
            .id("sponsor-card")
            .occlude()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(12.))
            .p(px(24.))
            .child(
                ui::text(17., FontWeight::SEMIBOLD, 1.)
                    .relative()
                    .child(tr("Sponsor horizonCE")),
            )
            .child(
                ui::text(13., FontWeight::NORMAL, 0.7)
                    .relative()
                    .child(tr("Scan this code to support the launcher. Thank you!")),
            )
            .child(
                div()
                    .relative()
                    .w(px(CODE))
                    .h(px(CODE))
                    .rounded(px(radius::CONTROL))
                    .overflow_hidden()
                    .bg(white(0.06))
                    .children(picture.map(|image| {
                        gpui::img(image)
                            .size_full()
                            .object_fit(gpui::ObjectFit::Contain)
                    })),
            )
            .child(
                ui::text(12., FontWeight::NORMAL, 0.5)
                    .relative()
                    .child(tr("Click anywhere to close.")),
            );
        div()
            .id("sponsor")
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p(px(24.))
            .occlude()
            .child(ui::scrim_backdrop())
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .bg(ui::scrim())
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(|this, _: &gpui::MouseDownEvent, _, cx| {
                            this.sponsor_open = false;
                            cx.notify();
                        }),
                    ),
            )
            .child(card)
    }
}
