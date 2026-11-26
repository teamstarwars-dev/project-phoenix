use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use gpui::{
    Anchor, AnchoredPositionMode, AnyElement, Bounds, ContentMask, Context, Entity, FontWeight, Hsla, IntoElement, ParentElement, Pixels, SharedString, Styled, TransformationMatrix, anchored, canvas, deferred,
    div, point, prelude::*, px, radians,
};

use crate::app::PhoenixApp;
use crate::model::{Id, Message, Reaction};
use crate::theme::{c, generated::idx, tok, z};
use crate::ui::burst::Key;

pub const SHOW_DELAY: Duration = Duration::from_millis(750);
pub const HIDE_DELAY: Duration = Duration::from_millis(200);
pub const GAP: f32 = 8.;
pub const MAX_W: f32 = 288.;
pub const GLOW_BLUR: f32 = 16.;
pub const GLOW_OPACITY: f32 = 0.35;

struct Tip {
    key: Key,
    entered: Instant,
    pill: bool,
    card: bool,
    left: Option<Instant>,
    shown: bool,
}

thread_local! {
    static TIP: RefCell<Option<Tip>> = const { RefCell::new(None) };
    static PILLS: RefCell<HashMap<Key, Bounds<Pixels>>> = RefCell::new(HashMap::new());
    static REACTORS: RefCell<HashMap<Key, Vec<Id>>> = RefCell::new(HashMap::new());
    static FETCHING: RefCell<HashSet<Key>> = RefCell::new(HashSet::new());
}

fn wake(after: Duration, cx: &mut Context<PhoenixApp>) {
    cx.spawn(async move |this, cx| {
        cx.background_executor().timer(after + Duration::from_millis(16)).await;
        let _ = this.update(cx, |_, cx| cx.notify());
    })
    .detach();
}

fn fetch(app: &mut PhoenixApp, key: &Key, channel: Id, msg: Id, r: &Reaction, cx: &mut Context<PhoenixApp>) {
    if REACTORS.with(|m| m.borrow().contains_key(key)) || !FETCHING.with(|f| f.borrow_mut().insert(key.clone())) {
        return;
    }
    let k = key.clone();
    app.action(crate::actions::ActionRequest::Reactors { channel, msg, emoji: r.clone(), burst: true }, cx, move |a, res, cx| {
        FETCHING.with(|f| f.borrow_mut().remove(&k));
        if let Ok(crate::actions::ActionReply::Users(us)) = res {
            let ids = us.iter().map(|u| u.id).collect();
            for u in us {
                a.users.entry(u.id).or_insert(u);
            }
            REACTORS.with(|m| {
                let mut m = m.borrow_mut();
                if m.len() > 128 {
                    m.clear();
                }
                m.insert(k, ids);
            });
            cx.notify();
        }
    });
}

pub fn pill_hover(app: &mut PhoenixApp, key: Key, on: bool, channel: Id, msg: Id, r: &Reaction, cx: &mut Context<PhoenixApp>) {
    let now = Instant::now();
    if on {
        TIP.with(|t| {
            let mut t = t.borrow_mut();
            match t.as_mut() {
                Some(x) if x.key == key && x.shown => {
                    x.pill = true;
                    x.left = None;
                }
                _ => *t = Some(Tip { key: key.clone(), entered: now, pill: true, card: false, left: None, shown: false }),
            }
        });
        fetch(app, &key, channel, msg, r, cx);
        wake(SHOW_DELAY, cx);
    } else {
        TIP.with(|t| {
            if let Some(x) = t.borrow_mut().as_mut().filter(|x| x.key == key) {
                x.pill = false;
                x.left = Some(now);
            }
        });
        wake(HIDE_DELAY, cx);
    }
}

fn card_hover(key: &Key, on: bool) {
    TIP.with(|t| {
        if let Some(x) = t.borrow_mut().as_mut().filter(|x| &x.key == key) {
            x.card = on;
            x.left = (!on).then(Instant::now);
        }
    });
}

pub fn visible(key: &Key) -> bool {
    TIP.with(|t| {
        let mut t = t.borrow_mut();
        let Some(x) = t.as_mut().filter(|x| &x.key == key) else { return false };
        if !x.shown && x.pill && x.entered.elapsed() >= SHOW_DELAY {
            x.shown = true;
        }
        if x.shown && !x.pill && !x.card && x.left.is_some_and(|l| l.elapsed() >= HIDE_DELAY) {
            *t = None;
            return false;
        }
        x.shown
    })
}

pub fn probe(key: Key) -> AnyElement {
    canvas(
        move |bounds, _, _| {
            PILLS.with(|p| {
                let mut p = p.borrow_mut();
                if p.len() > 256 {
                    p.clear();
                }
                p.insert(key.clone(), bounds);
            })
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

pub fn reactor_names(app: &PhoenixApp, key: &Key) -> Option<Vec<SharedString>> {
    let ids = REACTORS.with(|m| m.borrow().get(key).cloned())?;
    Some(
        ids.into_iter()
            .filter(|u| !app.nav.is_blocked(*u) && !app.nav.is_ignored(*u))
            .take(3)
            .map(|u| crate::ui::sidebar::voice_user_name(app, u))
            .filter(|n| !n.is_empty())
            .collect(),
    )
}

pub fn tooltip_text(names: &[SharedString], total: u32, emoji: &str) -> Option<SharedString> {
    let more = total.saturating_sub(names.len() as u32);
    let one = more == 1;
    Some(match (names, more) {
        ([], _) => return None,
        ([a], 0) => crate::t!("burst.tip_1", a = a, emoji = emoji),
        ([a], n) => crate::t!(if one { "burst.tip_1n_one" } else { "burst.tip_1n" }, a = a, n = n, emoji = emoji),
        ([a, b], 0) => crate::t!("burst.tip_2", a = a, b = b, emoji = emoji),
        ([a, b], n) => crate::t!(if one { "burst.tip_2n_one" } else { "burst.tip_2n" }, a = a, b = b, n = n, emoji = emoji),
        ([a, b, c3, ..], 0) => crate::t!("burst.tip_3", a = a, b = b, c = c3, emoji = emoji),
        ([a, b, c3, ..], n) => crate::t!(if one { "burst.tip_3n_one" } else { "burst.tip_3n" }, a = a, b = b, c = c3, n = n, emoji = emoji),
    })
}

fn body_sm(t: impl Into<SharedString>) -> gpui::Div {
    div().text_size(z(14.)).line_height(z(18.)).font_weight(FontWeight::NORMAL).text_color(c(tok(idx::TEXT_DEFAULT))).child(t.into())
}

fn prompt() -> gpui::Div {
    div().mt(z(12.)).pt(z(8.)).border_t_1().border_color(c(tok(idx::BORDER_SUBTLE))).w_full().flex().items_center()
}

fn wheel() -> gpui::Svg {
    gpui::svg().path(crate::icons::path("nitro")).size(z(24.)).flex_none().mr(z(5.)).text_color(c(tok(idx::TEXT_DEFAULT)))
}

pub fn tooltip(app: &PhoenixApp, entity: &Entity<PhoenixApp>, msg: &Message, ix: usize, r: &Reaction, key: &Key) -> Option<AnyElement> {
    if !visible(key) {
        return None;
    }
    let names = reactor_names(app, key)?;
    let emoji_name = crate::ui::modals::reactions::tab_label(r);
    let text = tooltip_text(&names, r.burst_count, &emoji_name)?;
    let b = PILLS.with(|p| p.borrow().get(key).copied())?;
    let premium = app.backend.has_premium();
    let (ch, id) = (msg.channel, msg.id);
    let selected = crate::ui::modals::reactions::entries(&msg.reactions).iter().position(|e| e.index == ix && e.burst).unwrap_or(0);
    let (e_open, e_cta, e_up) = (entity.clone(), entity.clone(), entity.clone());
    let (rc, ru) = (r.clone(), r.clone());
    let k = key.clone();
    let mut card = div()
        .id(("burst-tip", id.0.wrapping_add(ix as u64)))
        .occlude()
        .max_w(z(MAX_W))
        .p(z(16.))
        .rounded(z(4.))
        .bg(c(tok(idx::BACKGROUND_SURFACE_HIGH)))
        .shadow(crate::ui::inbox::popout_shadow())
        .text_color(c(tok(idx::TEXT_DEFAULT)))
        .font_weight(FontWeight::MEDIUM)
        .flex()
        .flex_col()
        .on_hover(move |on, window, _| {
            card_hover(&k, *on);
            window.refresh();
        })
        .child(
            div()
                .id("burst-tip-inner")
                .cursor_pointer()
                .flex()
                .items_center()
                .on_click(move |_, _, cx| e_open.update(cx, |a, cx| a.open_reactions(ch, id, selected, cx)))
                .child(div().size(z(32.)).flex_none().child(crate::media::emoji::emoji_element(&r.emoji, 32.)))
                .child(body_sm(text).ml(z(12.)).min_w_0()),
        );
    card = if r.me_burst {
        card.child(prompt().when(premium, |d| d.child(wheel())).child(body_sm(crate::t!("burst.sent"))))
    } else if premium {
        card.child(
            prompt().child(wheel()).child(
                div()
                    .id("burst-tip-cta")
                    .cursor_pointer()
                    .hover(|s| s.underline())
                    .on_click(move |_, _, cx| e_cta.update(cx, |a, cx| a.toggle_burst_reaction(ch, id, &rc, cx)))
                    .child(body_sm(crate::t!("burst.add"))),
            ),
        )
    } else {
        card.child(
            prompt().child(
                div().w_full().flex().flex_col().child(body_sm(crate::t!("burst.upsell"))).child(
                    crate::ui::controls::button_icon("burst-tip-nitro", "nitro", crate::t!("burst.unlock"), crate::ui::controls::BtnKind::Expressive)
                        .mt(z(8.))
                        .w_full()
                        .on_click(move |_, _, cx| {
                            cx.stop_propagation();
                            e_up.update(cx, |a, cx| a.toggle_burst_reaction(ch, id, &ru, cx))
                        }),
                ),
            ),
        )
    };
    let top = f32::from(b.origin.y);
    let mid = f32::from(b.origin.x + b.size.width / 2.);
    let span = f32::from(z(MAX_W + 32.));
    let below = top < f32::from(z(120.));
    let frame = div().w(px(span)).flex().flex_col().items_center().child(card);
    let (corner, y) = if below { (Anchor::TopLeft, f32::from(b.origin.y + b.size.height) + f32::from(z(GAP))) } else { (Anchor::BottomLeft, top - f32::from(z(GAP))) };
    let layer = deferred(
        anchored()
            .position_mode(AnchoredPositionMode::Window)
            .anchor(corner)
            .snap_to_window_with_margin(z(8.))
            .position(point(px(mid - span / 2.), px(y)))
            .child(frame),
    )
    .with_priority(3);
    Some(div().absolute().top_0().left_0().child(layer).into_any_element())
}

pub fn glow(color: Hsla) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            let e = z(GLOW_BLUR * 2.);
            let r = z(8.);
            let shadow = [gpui::BoxShadow { color: color.opacity(GLOW_OPACITY), offset: point(z(0.), z(0.)), blur_radius: z(GLOW_BLUR), spread_radius: z(0.), inset: false }];
            let (x0, y0, x1, y1) = (b.origin.x, b.origin.y, b.origin.x + b.size.width, b.origin.y + b.size.height);
            let strips = [
                Bounds::from_corners(point(x0 - e, y0 - e), point(x1 + e, y0)),
                Bounds::from_corners(point(x0 - e, y1), point(x1 + e, y1 + e)),
                Bounds::from_corners(point(x0 - e, y0), point(x0, y1)),
                Bounds::from_corners(point(x1, y0), point(x1 + e, y1)),
            ];
            for s in strips {
                window.with_content_mask(Some(ContentMask { bounds: s }), |w| w.paint_drop_shadows(b, r.into(), &shadow));
            }
        },
    )
    .absolute()
    .inset_0()
    .into_any_element()
}

fn rect_svg(w: f32, h: f32, r: f32, stroke: bool) -> String {
    if stroke {
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><rect x="0.5" y="0.5" width="{}" height="{}" rx="{}" fill="none" stroke="#000" stroke-width="1"/></svg>"#,
            (w - 1.).max(0.),
            (h - 1.).max(0.),
            (r - 0.5).max(0.)
        )
    } else {
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><rect width="{w}" height="{h}" rx="{r}"/></svg>"#)
    }
}

pub fn tilted(bg: Hsla, border: Option<Hsla>, deg: f32) -> AnyElement {
    canvas(
        |_, _, _| (),
        move |b, _, window, cx| {
            let sf = window.scale_factor();
            let center = b.center();
            let m = TransformationMatrix::unit().translate(center.scale(sf)).rotate(radians(deg.to_radians())).translate(center.scale(-sf));
            let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
            let r = f32::from(z(8.));
            let key = |kind: &str| SharedString::from(format!("phoenix-burst-{kind}-{w:.2}x{h:.2}-{r:.2}"));
            let fill = rect_svg(w, h, r, false);
            let _ = window.paint_svg(b, key("fill"), Some(fill.as_bytes()), m, bg, cx);
            if let Some(bc) = border {
                let line = rect_svg(w, h, r, true);
                let _ = window.paint_svg(b, key("line"), Some(line.as_bytes()), m, bc, cx);
            }
        },
    )
    .absolute()
    .top(z(-1.))
    .left(z(-1.))
    .right(z(-1.))
    .bottom(z(-1.))
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tooltip_lists_up_to_three_names() {
        let n = |v: &[&str]| v.iter().map(|s| SharedString::from(s.to_string())).collect::<Vec<_>>();
        assert!(tooltip_text(&[], 3, "🔥").is_none());
        assert_eq!(tooltip_text(&n(&["A"]), 1, "🔥"), Some(crate::t!("burst.tip_1", a = "A", emoji = "🔥")));
        assert_eq!(tooltip_text(&n(&["A"]), 2, "🔥"), Some(crate::t!("burst.tip_1n_one", a = "A", n = 1, emoji = "🔥")));
        assert_eq!(tooltip_text(&n(&["A", "B", "C"]), 9, "x"), Some(crate::t!("burst.tip_3n", a = "A", b = "B", c = "C", n = 6, emoji = "x")));
        assert!(tooltip_text(&n(&["A", "B"]), 2, "x").is_some_and(|t| t.contains('A') && t.contains('B')));
    }

    #[test]
    fn outlines_stay_inside_the_box() {
        let s = rect_svg(40., 28., 8., true);
        assert!(s.contains(r#"width="39""#) && s.contains(r#"rx="7.5""#));
        assert!(rect_svg(40., 28., 8., false).contains(r#"rx="8""#));
    }
}
