//! Context-local toast notifications stored in egui temporary data.
//!
//! Queue one with [`Toast::show`] and draw them all with [`draw`] once per frame.
//! Background tasks may use a cloned Context handle. They follow the theme set
//! with [`crate::set_theme`].
//!
//! Toasts are live regions for assistive technology: info and success are
//! announced politely (`role="status"`), warning and error immediately
//! (`role="alert"`). The timer pauses while a toast is hovered or holds focus.

use std::collections::HashMap;
use std::sync::Arc;
use web_time::{Duration, Instant};

use crate::animation::{Spring, SpringState};
use egui::accesskit::{Live, Role};
use egui::{Align2, Area, Context, Frame, Id, LayerId, Order, Ui, Vec2};

use crate::{
    components::{icon, text},
    icon::ICONS,
    theme::Theme,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastPosition {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
    TopCenter,
    BottomCenter,
}

/// A queued toast.
#[derive(Debug, Clone)]
struct Entry {
    id: u64,
    kind: ToastKind,
    /// Displayed text, or for custom toasts the optional announcement.
    message: String,
    created_at: Instant,
    duration: Duration,
}

const EXIT_DURATION: Duration = Duration::from_millis(300);

#[derive(Clone, Default)]
struct ToastTiming {
    paused_at: Option<Instant>,
    paused_for: Duration,
    exit_started_at: Option<Instant>,
}

impl ToastTiming {
    fn update(&mut self, toast: &Entry, now: Instant, paused: bool) {
        if self.exit_started_at.is_some() || toast.duration == Duration::MAX {
            return;
        }
        if paused {
            self.paused_at.get_or_insert_with(|| {
                let active = now
                    .duration_since(toast.created_at)
                    .saturating_sub(self.paused_for);
                now - active.saturating_sub(toast.duration)
            });
        } else if let Some(paused_at) = self.paused_at.take() {
            self.paused_for += now.duration_since(paused_at);
        }

        let elapsed = self
            .paused_at
            .unwrap_or(now)
            .duration_since(toast.created_at);
        let active = elapsed.saturating_sub(self.paused_for);
        if active >= toast.duration && !paused {
            self.exit_started_at = Some(now - (active - toast.duration));
        }
    }

    /// How long until its time is up, or `None` while nothing counts it down.
    fn remaining(&self, toast: &Entry, now: Instant) -> Option<Duration> {
        let counting = self.exit_started_at.is_none()
            && self.paused_at.is_none()
            && toast.duration != Duration::MAX;
        counting.then(|| {
            let active = now.duration_since(toast.created_at);
            toast
                .duration
                .saturating_add(self.paused_for)
                .saturating_sub(active)
        })
    }
}

type Content = Arc<dyn Fn(&mut Ui) + Send + Sync>;

#[derive(Clone, Default)]
struct ToastManager {
    contents: HashMap<u64, Content>,
    toasts: Vec<Entry>,
    timing: HashMap<u64, ToastTiming>,
    next_id: u64,
    position: ToastPosition,
    /// 每个 Toast 的堆叠 Y 轴 spring 状态，key 为 toast.id
    spring_states: HashMap<u64, SpringState>,
}

// All toast state belongs to this Context and is never serialized.
fn with_manager<R>(ctx: &Context, f: impl FnOnce(&mut ToastManager) -> R) -> R {
    ctx.data_mut(|data| {
        f(data.get_temp_mut_or_default::<ToastManager>(Id::unique("egui_component/toast")))
    })
}

/// Set the toast position for this context.
pub fn set_position(ctx: &Context, position: ToastPosition) {
    with_manager(ctx, |manager| manager.position = position);
    ctx.request_repaint();
}

/// A notification, queued with [`Toast::show`].
///
/// ```ignore
/// Toast::new(ToastKind::Success, "Changes saved").show(ctx);
/// ```
#[must_use = "call .show(ctx) to queue the toast"]
pub struct Toast {
    kind: ToastKind,
    message: String,
    content: Option<Content>,
    duration: Option<Duration>,
}

impl Toast {
    /// A toast showing `message`, or with [`Self::content`] announcing it to screen readers.
    pub fn new(kind: ToastKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            content: None,
            duration: Some(Duration::from_secs(3)),
        }
    }

    /// Draws this UI in place of the message. Text it draws is announced like a
    /// message; when it has none (only an icon or a progress bar), give
    /// [`Self::new`] a message to name it for screen readers, or an empty one.
    /// The callback runs without the context data lock and may show or dismiss
    /// toasts. Capture shared state to update it between frames, and call
    /// [`request_repaint`](Context::request_repaint) when that state changes: a toast that
    /// stands still is not drawn again by itself.
    pub fn content(mut self, content: impl Fn(&mut Ui) + Send + Sync + 'static) -> Self {
        self.content = Some(Arc::new(content));
        self
    }

    /// How long it stays before fading out. Defaults to 3 seconds; `None` keeps it
    /// until [`dismiss`]. The timer pauses while it is hovered or holds focus.
    pub fn duration(mut self, duration: Option<Duration>) -> Self {
        self.duration = duration;
        self
    }

    /// Queues the toast in this context. The returned id, for [`dismiss`], is local
    /// to this context.
    pub fn show(self, ctx: &Context) -> u64 {
        let id = with_manager(ctx, |manager| {
            let id = manager.next_id;
            manager.next_id += 1;
            manager.toasts.push(Entry {
                id,
                kind: self.kind,
                message: self.message,
                created_at: Instant::now(),
                duration: self.duration.unwrap_or(Duration::MAX),
            });
            if let Some(content) = self.content {
                manager.contents.insert(id, content);
            }
            id
        });
        ctx.request_repaint();
        id
    }
}

/// Dismiss a toast in this context, allowing its exit animation to complete.
pub fn dismiss(ctx: &Context, id: u64) {
    with_manager(ctx, |manager| {
        if manager.toasts.iter().any(|toast| toast.id == id) {
            manager
                .timing
                .entry(id)
                .or_default()
                .exit_started_at
                .get_or_insert_with(Instant::now);
        }
    });
    ctx.request_repaint();
}

/// Draws every toast of this context. Call it once per frame, after the rest of the UI.
/// It asks for frames while a toast moves or fades, and for one when its time is up.
pub fn draw(ctx: &Context) {
    let theme = crate::theme::with_ctx(ctx, Theme::clone);
    let theme = &theme;
    // 使用上一帧的 Area 范围和当前指针，在清理到期 Toast 之前判定悬停。
    let toast_ids = with_manager(ctx, |manager| {
        manager
            .toasts
            .iter()
            .map(|toast| toast.id)
            .collect::<Vec<_>>()
    });
    // Keyboard users get the same pause as hover while focus is inside a toast.
    let focused_layer =
        crate::components::focus::focused_response(ctx).map(|response| response.layer_id);
    let paused: Vec<u64> = toast_ids
        .into_iter()
        .filter(|&id| {
            let layer = LayerId::new(Order::Foreground, Id::unique("toast_area").with(id));
            let rect = ctx.memory(|memory| memory.area_rect(layer.id));
            focused_layer == Some(layer)
                || rect.is_some_and(|rect| ctx.rect_contains_pointer(layer, rect))
        })
        .collect();

    let (now, toasts, pos_config) = with_manager(ctx, |manager| {
        let now = Instant::now();
        manager.toasts.retain(|toast| {
            let timing = manager.timing.entry(toast.id).or_default();
            timing.update(toast, now, paused.contains(&toast.id));
            timing
                .exit_started_at
                .is_none_or(|start| now.duration_since(start) < EXIT_DURATION)
        });
        let active_ids: Vec<u64> = manager.toasts.iter().map(|t| t.id).collect();
        manager.timing.retain(|id, _| active_ids.contains(id));
        manager.contents.retain(|id, _| active_ids.contains(id));
        manager.spring_states.retain(|id, _| {
            active_ids
                .iter()
                .any(|&tid| tid == *id || (tid ^ 0xDEAD_BEEF) == *id)
        });

        let toasts = manager
            .toasts
            .iter()
            .map(|toast| {
                let timing = &manager.timing[&toast.id];
                let remaining = timing.remaining(toast, now);
                (toast.clone(), timing.exit_started_at, remaining)
            })
            .collect::<Vec<_>>();
        (now, toasts, manager.position)
    });

    if toasts.is_empty() {
        return;
    }

    // 限制 dt 最大值：卡了一帧时入场动画仍然从头播放，而不是直接跳到终点
    // stable_dt：静止期间不重绘，再次动起来的第一帧只走一帧的时间。
    let dt = ctx.input(|i| i.stable_dt).min(0.05);

    let is_top = matches!(
        pos_config,
        ToastPosition::TopLeft | ToastPosition::TopRight | ToastPosition::TopCenter
    );

    let (anchor, base_offset) = match pos_config {
        ToastPosition::TopLeft => (Align2::LEFT_TOP, Vec2::new(20.0, 20.0)),
        ToastPosition::TopRight => (Align2::RIGHT_TOP, Vec2::new(-20.0, 20.0)),
        ToastPosition::BottomLeft => (Align2::LEFT_BOTTOM, Vec2::new(20.0, -20.0)),
        ToastPosition::BottomRight => (Align2::RIGHT_BOTTOM, Vec2::new(-20.0, -20.0)),
        ToastPosition::TopCenter => (Align2::CENTER_TOP, Vec2::new(0.0, 20.0)),
        ToastPosition::BottomCenter => (Align2::CENTER_BOTTOM, Vec2::new(0.0, -20.0)),
    };

    let mut current_stack_y = 0.0_f32;
    let spacing = 12.0_f32;

    // 刚度 200、阻尼 22（临界阻尼约 28.3）：轻微欠阻尼，入场和让位时有一次轻微回弹。
    const SPRING: Spring = Spring {
        stiffness: 200.0,
        damping: 22.0,
        mass: 1.0,
    };

    // 下一次需要重绘的时间：有动画时立刻，否则等最早到期的 Toast。
    let mut next_frame: Option<Duration> = None;
    let mut draw_in = |delay| next_frame = Some(next_frame.map_or(delay, |next| next.min(delay)));

    for (toast, exit_started_at, remaining) in &toasts {
        let elapsed = now.duration_since(toast.created_at).as_secs_f32();
        let is_exiting = exit_started_at.is_some();

        // ── 透明度动画（保持原有线性，够用） ──────────────────────────────
        let alpha = if let Some(start) = exit_started_at {
            1.0 - now.duration_since(*start).as_secs_f32() / EXIT_DURATION.as_secs_f32()
        } else if elapsed < 0.3 {
            elapsed / 0.3
        } else {
            1.0
        };

        // ── 入场 Slide 动画（Spring 驱动） ────────────────────────────────
        // 用独立的 spring 状态模拟入场位移，初始从屏幕外推入
        // 目标始终是 0（完全就位），只在首帧初始化为偏移量
        let (final_offset, moving, content) = with_manager(ctx, |manager| {
            let slide_spring = manager
                .spring_states
                .entry(toast.id ^ 0xDEAD_BEEF) // 与堆叠 spring 区分 key
                .or_insert_with(|| SpringState::new(if is_top { -50.0 } else { 50.0 })); // 初始在屏幕外

            // 入场结束后（elapsed > 0.6）不再需要继续计算，直接钳制为 0
            let slide_y = if elapsed < 0.6 {
                slide_spring.step(SPRING, 0.0, dt);
                slide_spring.value
            } else {
                *slide_spring = SpringState::new(0.0);
                0.0
            };

            // ── 堆叠位移 Spring ───────────────────────────────────────────────
            // 目标 = 当前累计高度；spring 平滑地追踪它，新 Toast 插入时自然推开已有的
            let stack_target = current_stack_y;
            let stack_spring = manager
                .spring_states
                .entry(toast.id)
                // 首帧直接落在目标位置，无需初始弹跳
                .or_insert_with(|| SpringState::new(stack_target));

            stack_spring.step(SPRING, stack_target, dt);
            let stacking = !stack_spring.is_at_rest(stack_target);
            if !stacking {
                *stack_spring = SpringState::new(stack_target);
            }
            let smooth_stack_y = stack_spring.value;

            // ── 合并偏移量 ─────────────────────────────────────────────────────
            let final_y_offset = if is_top {
                base_offset.y + smooth_stack_y + slide_y
            } else {
                base_offset.y - smooth_stack_y + slide_y
            };
            let final_offset = Vec2::new(base_offset.x, final_y_offset);

            // ── 渲染 ──────────────────────────────────────────────────────────
            let moving = is_exiting || elapsed < 0.6 || stacking;
            let content = manager.contents.get(&toast.id).cloned();
            (final_offset, moving, content)
        });
        if moving {
            draw_in(Duration::ZERO);
        } else if let Some(remaining) = remaining {
            draw_in(*remaining);
        }
        let area_id = Id::unique("toast_area").with(toast.id);
        let response = Area::new(area_id)
            .anchor(anchor, final_offset)
            .order(Order::Foreground)
            .interactable(true)
            .show(ctx, |ui| {
                ui.set_max_width(320.0);
                render_toast_ui(ui, theme, toast, alpha, content.as_ref());
            });

        // ── 堆叠高度累计 ──────────────────────────────────────────────────
        // 退出时通过 alpha 缩减占位高度，使下方 Toast 平滑上移
        let full_height = response.response.rect.height();
        if !is_exiting {
            current_stack_y += full_height + spacing;
        } else {
            current_stack_y += (full_height + spacing) * alpha;
        }
    }

    if let Some(delay) = next_frame {
        ctx.request_repaint_after(delay);
    }
}

fn render_toast_ui(
    ui: &mut Ui,
    theme: &Theme,
    toast: &Entry,
    alpha: f32,
    content: Option<&Content>,
) {
    let status_icon = match toast.kind {
        ToastKind::Info => None,
        ToastKind::Success => Some((ICONS.success.clone(), theme.colors.green.l4)),
        ToastKind::Warning => Some((ICONS.warning.clone(), theme.colors.orange.l4)),
        ToastKind::Error => Some((ICONS.error.clone(), theme.colors.red.l4)),
    };

    ui.scope(|ui| {
        let (role, live) = match toast.kind {
            ToastKind::Info | ToastKind::Success => (Role::Status, Live::Polite),
            ToastKind::Warning | ToastKind::Error => (Role::Alert, Live::Assertive),
        };
        ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
            node.set_role(role);
            node.set_live(live);
            // A built-in message is already a text node inside the region.
            if content.is_some() && !toast.message.is_empty() {
                node.set_label(toast.message.as_str());
            }
        });
        ui.multiply_opacity(alpha);
        ui.visuals_mut().override_text_color = Some(theme.colors.fg.base);
        let frame = Frame::NONE
            .fill(theme.colors.bg.base)
            .stroke(egui::Stroke::new(
                1.0_f32,
                crate::components::utils::surface_border(theme),
            ))
            .corner_radius(egui::CornerRadius::same(theme.corner_radius.lg as u8))
            .shadow(crate::components::utils::popover_shadow())
            .inner_margin(egui::Margin::symmetric(16, 12));
        // Include padding and border in the shared outer width.
        let content_width = 320.0 - frame.total_margin().sum().x;
        frame.show(ui, |ui| {
            ui.set_width(content_width);
            let render_content = |ui: &mut Ui| {
                if let Some(content) = content {
                    content(ui);
                } else {
                    ui.add(text::Text::new(&toast.message).style(text::TextStyle {
                        font: crate::font::Font::new(
                            theme.text_size.sm,
                            crate::font::FontWeight::Regular,
                        ),
                        ..text::TextStyle::of(theme, text::TextVariant::Body)
                    }));
                }
            };
            if let Some((source, color)) = status_icon {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    ui.add(icon::Icon::new(source).style(icon::IconStyle {
                        box_size: 18.0,
                        icon_size: 16.0,
                        color,
                        ..icon::IconStyle::of(theme)
                    }));
                    ui.vertical(render_content);
                });
            } else {
                render_content(ui);
            }
        });
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn contexts_isolate_queue_position_and_dismissal() {
        let a = Context::default();
        let b = Context::default();
        set_position(&a, ToastPosition::TopLeft);
        let first = Toast::new(ToastKind::Info, "")
            .content(|_| {})
            .duration(None)
            .show(&a);
        let second = Toast::new(ToastKind::Success, "")
            .content(|_| {})
            .duration(None)
            .show(&b);
        assert_eq!(first, second); // IDs are local to each Context.
        dismiss(&a, first);
        with_manager(&a, |manager| {
            assert_eq!(manager.position, ToastPosition::TopLeft);
            assert!(manager.timing[&first].exit_started_at.is_some());
        });
        with_manager(&b, |manager| {
            assert_eq!(manager.position, ToastPosition::BottomRight);
            assert_eq!(manager.toasts[0].duration, Duration::MAX);
            assert!(manager.spring_states.is_empty());
        });
        let cloned = a.clone();
        Toast::new(ToastKind::Info, "Shared context handle").show(&cloned);
        with_manager(&a, |manager| assert_eq!(manager.toasts.len(), 2));
    }

    #[test]
    fn toasts_are_live_regions_and_focus_pauses_timer() {
        use egui::accesskit::{Live, Role};
        let ctx = Context::default();
        ctx.enable_accesskit();
        Toast::new(ToastKind::Info, "Saved").show(&ctx);
        Toast::new(ToastKind::Error, "Failed").show(&ctx);
        let undo_id = Arc::new(std::sync::Mutex::new(None));
        let rendered = undo_id.clone();
        let custom_id = Toast::new(ToastKind::Info, "Uploading")
            .content(move |ui| {
                *rendered.lock().unwrap() = Some(ui.button("Undo").id);
            })
            .duration(None)
            .show(&ctx);
        let run = |ctx: &Context| {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| draw(ui.ctx()));
            output.textures_delta.clear();
            output.platform_output.accesskit_update.unwrap().nodes
        };
        run(&ctx); // Areas measure themselves invisibly on their first pass.
        let nodes = run(&ctx);
        let live = |role, live| {
            nodes
                .iter()
                .filter(|(_, n)| n.role() == role && n.live() == Some(live))
                .count()
        };
        assert_eq!(live(Role::Status, Live::Polite), 2, "info and custom");
        assert_eq!(live(Role::Alert, Live::Assertive), 1, "error");
        assert!(
            nodes
                .iter()
                .any(|(_, n)| n.role() == Role::Status && n.label() == Some("Uploading"))
        );

        // Focus the button inside the custom toast, then let its timer run out.
        let undo = undo_id.lock().unwrap().expect("button rendered");
        ctx.memory_mut(|m| m.request_focus(undo));
        run(&ctx);
        with_manager(&ctx, |manager| {
            let toast = manager
                .toasts
                .iter_mut()
                .find(|t| t.id == custom_id)
                .unwrap();
            toast.duration = Duration::from_millis(1);
        });
        run(&ctx);
        let exiting = |ctx: &Context| {
            with_manager(ctx, |manager| {
                manager.timing[&custom_id].exit_started_at.is_some()
            })
        };
        assert!(!exiting(&ctx), "focus inside pauses the timer");
        ctx.memory_mut(|m| m.surrender_focus(undo));
        run(&ctx);
        assert!(exiting(&ctx), "timer resumes once focus leaves");
    }

    #[test]
    fn custom_content_can_modify_toasts_without_losing_updates() {
        let ctx = Context::default();
        let calls = Arc::new(AtomicUsize::new(0));
        let rendered = calls.clone();
        let id = Toast::new(ToastKind::Info, "")
            .duration(None)
            .content(move |ui| {
                // This callback must run outside the context data lock.
                if rendered.fetch_add(1, Ordering::Relaxed) == 0 {
                    set_position(ui.ctx(), ToastPosition::TopLeft);
                    Toast::new(ToastKind::Success, "Created inside callback").show(ui.ctx());
                    dismiss(ui.ctx(), 0);
                }
                ui.label("Custom content");
            })
            .show(&ctx);
        with_manager(&ctx, |manager| {
            assert_eq!(manager.toasts[0].duration, Duration::MAX);
        });
        ctx.run_ui(egui::RawInput::default(), |ui| {
            draw(ui.ctx());
        })
        .textures_delta
        .clear();
        assert!(calls.load(Ordering::Relaxed) > 0);
        with_manager(&ctx, |manager| {
            assert_eq!(manager.position, ToastPosition::TopLeft);
            assert_eq!(manager.toasts.len(), 2);
            assert!(manager.timing[&id].exit_started_at.is_some());
            assert!(
                manager
                    .toasts
                    .iter()
                    .any(|t| t.message == "Created inside callback")
            );
            assert!(!manager.spring_states.is_empty());
        });
        // Expired entries release custom content and animation state together.
        with_manager(&ctx, |manager| {
            for toast in &manager.toasts {
                manager.timing.entry(toast.id).or_default().exit_started_at =
                    Some(Instant::now() - EXIT_DURATION);
            }
        });
        ctx.run_ui(egui::RawInput::default(), |ui| draw(ui.ctx()))
            .textures_delta
            .clear();
        with_manager(&ctx, |manager| {
            assert!(manager.toasts.is_empty());
            assert!(manager.contents.is_empty());
            assert!(manager.timing.is_empty());
            assert!(manager.spring_states.is_empty());
        });
    }

    #[test]
    fn a_toast_that_stands_still_lets_the_app_rest_until_its_time_is_up() {
        let ctx = Context::default();
        let run = || {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| draw(ui.ctx()));
            output.textures_delta.clear();
            output.viewport_output[&egui::ViewportId::ROOT].repaint_delay
        };
        // What it waits for once it stands still. egui's own fades and the springs run on
        // egui's time, a 60th of a second a frame.
        let settled = || {
            (0..300)
                .map(|_| run())
                .find(|delay| !delay.is_zero())
                .expect("it never stands still")
        };
        // As if all of them had been shown `age` seconds ago.
        let age = |age: f32| {
            with_manager(&ctx, |manager| {
                for toast in &mut manager.toasts {
                    toast.created_at = Instant::now() - Duration::from_secs_f32(age);
                }
            });
        };
        let kept = Toast::new(ToastKind::Info, "Kept")
            .duration(None)
            .show(&ctx);
        for _ in 0..3 {
            assert!(run().is_zero(), "it comes in");
        }
        age(1.0);
        assert_eq!(settled(), Duration::MAX, "nothing will change by itself");

        Toast::new(ToastKind::Info, "Saved").show(&ctx);
        age(1.0);
        let left = settled();
        assert!(
            left > Duration::from_millis(1000) && left <= Duration::from_secs(2),
            "wakes when the time is up, not in {left:?}"
        );

        age(3.0);
        assert!(run().is_zero(), "it fades out");
        dismiss(&ctx, kept);
        assert!(run().is_zero());
        with_manager(&ctx, |manager| {
            for timing in manager.timing.values_mut() {
                timing.exit_started_at = Some(Instant::now() - EXIT_DURATION);
            }
        });
        assert_eq!(settled(), Duration::MAX, "all gone");
    }

    #[test]
    fn hover_preserves_remaining_time_until_exit() {
        let start = Instant::now();
        let toast = Entry {
            id: 0,
            kind: ToastKind::Info,
            message: String::new(),
            created_at: start,
            duration: Duration::from_secs(3),
        };
        let at = |seconds| start + Duration::from_secs(seconds);
        let mut timing = ToastTiming::default();

        timing.update(&toast, at(1), true);
        timing.update(&toast, at(8), true);
        timing.update(&toast, at(9), false);
        timing.update(&toast, at(10), false);
        assert_eq!(timing.exit_started_at, None);

        timing.update(&toast, at(11), false);
        timing.update(&toast, at(12), true);
        assert_eq!(timing.exit_started_at, Some(at(11)));
    }
}
