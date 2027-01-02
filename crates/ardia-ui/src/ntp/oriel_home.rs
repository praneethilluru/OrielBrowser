use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use ardia_state::commands::Command;
use ardia_state::model::TabLayout;
use ardia_state::{Action, ProfileId, TabId};
use ardia_theme::motion::Spring;
use ardia_theme::oriel_presets::ORIEL_SURFACE;
use chrono::{Datelike, Local, Timelike, Weekday};
use gpui::{
    AnyElement, App, ClipboardItem, ElementId, FontWeight, Hsla, IntoElement, MouseButton,
    ParentElement, RenderOnce, SharedString, Styled, Window, div, img, linear_color_stop,
    linear_gradient, prelude::*, rgb, rgba,
};

use crate::msg::{Emit, Msg};
use crate::ntp::wallpapers::{self, FluidityMode};
use crate::oriel_ui::oriel_logo_image;
use crate::primitives::theme_bridge::hsla;
use crate::scale::px;
use crate::sidebar::motion_clock;
use crate::window::chrome::Chrome;
use crate::window::layout::Rect;

pub const ENTRANCE_LENGTH: f64 = 0.72;

static UUID_COUNTER: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);

fn xorshift64(state: &mut u64) -> u64 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    *state = x;
    x
}

pub fn generate_uuid_v4() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos() as u64);
    let seq = UUID_COUNTER.fetch_add(0xBF58_476D_1CE4_E5B9, Ordering::Relaxed);
    let mut seed = nanos ^ seq.rotate_left(17) ^ 0xA076_1D64_78BD_642F;
    let hi = xorshift64(&mut seed);
    let lo = xorshift64(&mut seed);
    let mut b = [0u8; 16];
    b[..8].copy_from_slice(&hi.to_le_bytes());
    b[8..].copy_from_slice(&lo.to_le_bytes());
    b[6] = (b[6] & 0x0F) | 0x40;
    b[8] = (b[8] & 0x3F) | 0x80;
    format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        b[0],
        b[1],
        b[2],
        b[3],
        b[4],
        b[5],
        b[6],
        b[7],
        b[8],
        b[9],
        b[10],
        b[11],
        b[12],
        b[13],
        b[14],
        b[15]
    )
}

pub struct QuickSite {
    pub id: &'static str,
    pub label: &'static str,
    pub glyph: &'static str,
    pub url: &'static str,
    pub accent: u32,
}

pub const QUICK_SITES: [QuickSite; 8] = [
    QuickSite {
        id: "oriel-site-github",
        label: "GitHub",
        glyph: "G",
        url: "https://github.com",
        accent: 0x334155,
    },
    QuickSite {
        id: "oriel-site-youtube",
        label: "YouTube",
        glyph: "▶",
        url: "https://youtube.com",
        accent: 0xE53935,
    },
    QuickSite {
        id: "oriel-site-google",
        label: "Google",
        glyph: "G",
        url: "https://google.com",
        accent: 0x3B82F6,
    },
    QuickSite {
        id: "oriel-site-wikipedia",
        label: "Wikipedia",
        glyph: "W",
        url: "https://wikipedia.org",
        accent: 0x64748B,
    },
    QuickSite {
        id: "oriel-site-reddit",
        label: "Reddit",
        glyph: "R",
        url: "https://reddit.com",
        accent: 0xF97316,
    },
    QuickSite {
        id: "oriel-site-gmail",
        label: "Gmail",
        glyph: "M",
        url: "https://mail.google.com",
        accent: 0xEA4335,
    },
    QuickSite {
        id: "oriel-site-stackoverflow",
        label: "Stack Overflow",
        glyph: "S",
        url: "https://stackoverflow.com",
        accent: 0xD97706,
    },
    QuickSite {
        id: "oriel-site-hn",
        label: "Hacker News",
        glyph: "Y",
        url: "https://news.ycombinator.com",
        accent: 0xEA580C,
    },
];

pub fn greeting_for_hour(hour: u32) -> &'static str {
    match hour {
        5..=11 => "Good morning",
        12..=17 => "Good afternoon",
        _ => "Good evening",
    }
}

pub fn clock_and_date_label() -> (String, String) {
    let now = Local::now();
    let weekday = match now.weekday() {
        Weekday::Mon => "Mon",
        Weekday::Tue => "Tue",
        Weekday::Wed => "Wed",
        Weekday::Thu => "Thu",
        Weekday::Fri => "Fri",
        Weekday::Sat => "Sat",
        Weekday::Sun => "Sun",
    };
    let month = match now.month() {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        _ => "Dec",
    };
    (
        format!("{:02}:{:02}", now.hour(), now.minute()),
        format!("{weekday}, {month} {:02}", now.day()),
    )
}

pub fn spring_progress(elapsed: f64, delay: f64) -> f32 {
    if elapsed <= delay {
        0.0
    } else if elapsed >= ENTRANCE_LENGTH {
        1.0
    } else {
        (Spring::SMOOTH.value(elapsed - delay, 0.0) as f32).clamp(0.0, 1.0)
    }
}

fn ease_out_cubic(elapsed: f32, duration: f32) -> f32 {
    if elapsed >= duration {
        return 1.0;
    }
    let t = (elapsed / duration).clamp(0.0, 1.0);
    let inv = 1.0 - t;
    1.0 - inv * inv * inv
}

fn sleeping_count(c: &Chrome) -> (usize, u64) {
    let mut sleeping = 0usize;
    for tab in c.state.tabs.values() {
        if tab.page.is_asleep() || tab.live.discarded {
            sleeping += 1;
        }
    }
    let saved_mb = (sleeping as u64) * crate::oriel_features::perf_pill::DEFAULT_SLEEPING_TAB_MB;
    (sleeping, saved_mb)
}

struct HomeState {
    opened_at: Instant,
    notes_open: bool,
    tools_open: bool,
    drawer_toggled_at: Option<Instant>,
    checks: [bool; 3],
    last_trim: Option<usize>,
    last_uuid: Option<String>,
    clean_status: Option<String>,
}

impl HomeState {
    fn new() -> Self {
        Self {
            opened_at: motion_clock::now(),
            notes_open: false,
            tools_open: false,
            drawer_toggled_at: None,
            checks: [false; 3],
            last_trim: None,
            last_uuid: None,
            clean_status: None,
        }
    }
}

pub fn home_backdrop(dark: bool) -> AnyElement {
    if let Some(wallpaper) = wallpapers::selected_wallpaper() {
        return wallpapers::render_wallpaper(wallpaper);
    }
    let (top_tint, base_tint, sheen) = if dark {
        (rgba(0x4f8cff1a), rgba(0x0b101938), rgba(0x9b8cff0d))
    } else {
        (rgba(0x4f8cff14), rgba(0xf4f7fc4a), rgba(0x9b8cff0b))
    };
    div()
        .id("oriel-ntp-backdrop")
        .absolute()
        .inset_0()
        .overflow_hidden()
        .bg(linear_gradient(
            180.0,
            linear_color_stop(top_tint, 0.0),
            linear_color_stop(base_tint, 0.78),
        ))
        .child(div().absolute().inset_0().bg(linear_gradient(
            135.0,
            linear_color_stop(sheen, 0.0),
            linear_color_stop(rgba(0x00000000), 0.55),
        )))
        .into_any_element()
}

#[derive(IntoElement)]
struct HomeHeader {
    tab_id: TabId,
    bar: Rect,
    dark: bool,
    space_name: String,
    space_hsla: Hsla,
    asleep: usize,
    saved_mb: u64,
    fresh: bool,
}

impl RenderOnce for HomeHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let key = ElementId::Name(SharedString::from(format!(
            "oriel-home-state:{}",
            self.tab_id.as_str()
        )));
        let state = window.use_keyed_state(key, cx, |_, _| HomeState::new());
        let choice = wallpapers::current_choice();
        let entry_len = choice.fluidity.entrance_seconds();
        let elapsed = if cx.reduce_motion() || !self.fresh || choice.fluidity == FluidityMode::Eco {
            ENTRANCE_LENGTH
        } else {
            let raw = motion_clock::since(state.read(cx).opened_at).as_secs_f64();
            if raw < entry_len {
                window.request_animation_frame();
            }
            if entry_len > 0.0 {
                (raw / entry_len) * ENTRANCE_LENGTH
            } else {
                ENTRANCE_LENGTH
            }
        };
        let p = spring_progress(elapsed, 0.0);
        let lift = (1.0 - p) * 14.0;
        let last_trim = state.read(cx).last_trim;

        let dark = self.dark;
        let glass = choice.glass;
        let fg = if dark { rgb(0xf5f6f8) } else { rgb(0x0e1116) };
        let muted = if dark {
            rgba(0xf5f6f8b8)
        } else {
            rgba(0x0e1116a8)
        };
        let pill_bg = glass.card_bg(dark);
        let pill_border = glass.card_border(dark);
        let (clock, date) = clock_and_date_label();
        let greeting = greeting_for_hour(Local::now().hour());
        let header_h = 142.0;
        let top = (self.bar.y - header_h - 18.0 + lift).max(16.0);

        let mut pills = div()
            .flex()
            .items_center()
            .justify_center()
            .flex_wrap()
            .gap(px(ORIEL_SURFACE.space_sm))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .px(px(10.0))
                    .py(px(3.0))
                    .rounded(px(999.0))
                    .bg(pill_bg)
                    .border_1()
                    .border_color(pill_border)
                    .child(div().size(px(6.0)).rounded(px(999.0)).bg(self.space_hsla))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(fg)
                            .child(self.space_name),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .px(px(10.0))
                    .py(px(3.0))
                    .rounded(px(999.0))
                    .bg(pill_bg)
                    .border_1()
                    .border_color(pill_border)
                    .child(div().size(px(6.0)).rounded(px(999.0)).bg(rgb(0x22c55e)))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(muted)
                            .child("uBlock Origin Active"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .px(px(10.0))
                    .py(px(3.0))
                    .rounded(px(999.0))
                    .bg(pill_bg)
                    .border_1()
                    .border_color(pill_border)
                    .child(div().size(px(6.0)).rounded(px(999.0)).bg(rgb(0x9b8cff)))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(muted)
                            .child("0 Google Pings"),
                    ),
            );

        if self.asleep > 0 {
            pills = pills.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .px(px(10.0))
                    .py(px(3.0))
                    .rounded(px(999.0))
                    .bg(pill_bg)
                    .border_1()
                    .border_color(pill_border)
                    .child(div().size(px(6.0)).rounded(px(999.0)).bg(rgb(0x4f8cff)))
                    .child(div().text_size(px(11.0)).text_color(muted).child(format!(
                        "{} asleep · {} MB saved",
                        self.asleep, self.saved_mb
                    ))),
            );
        }

        if let Some(freed) = last_trim {
            pills = pills.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .px(px(10.0))
                    .py(px(3.0))
                    .rounded(px(999.0))
                    .bg(rgba(0x22c55e24))
                    .border_1()
                    .border_color(rgba(0x22c55e80))
                    .child(div().size(px(6.0)).rounded(px(999.0)).bg(rgb(0x22c55e)))
                    .child(
                        div()
                            .text_size(px(11.0))
                            .text_color(fg)
                            .child(if freed > 0 {
                                format!("RAM boosted · {freed} caches freed")
                            } else {
                                "Memory already lean".to_owned()
                            }),
                    ),
            );
        }

        div()
            .id("oriel-ntp-header")
            .absolute()
            .left(px(self.bar.x))
            .top(px(top))
            .w(px(self.bar.w))
            .opacity(p)
            .flex()
            .flex_col()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(14.0))
                    .child(
                        img(oriel_logo_image())
                            .flex_none()
                            .size(px(50.0))
                            .rounded(px(12.0)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(1.0))
                            .child(
                                div()
                                    .text_size(px(38.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(fg)
                                    .child(clock),
                            )
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .text_color(muted)
                                    .child(format!("{greeting} · {date}")),
                            ),
                    ),
            )
            .child(pills)
    }
}

#[derive(IntoElement)]
struct HomeDock {
    tab_id: TabId,
    active_tabs: HashSet<TabId>,
    active_profiles: HashSet<ProfileId>,
    emit: Emit,
    bar: Rect,
    page_h: f32,
    dark: bool,
    classic_layout: bool,
    fresh: bool,
}

impl RenderOnce for HomeDock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let key = ElementId::Name(SharedString::from(format!(
            "oriel-home-state:{}",
            self.tab_id.as_str()
        )));
        let state = window.use_keyed_state(key, cx, |_, _| HomeState::new());
        let choice = wallpapers::current_choice();
        let entry_len = choice.fluidity.entrance_seconds();
        let elapsed = if cx.reduce_motion() || !self.fresh || choice.fluidity == FluidityMode::Eco {
            ENTRANCE_LENGTH
        } else {
            let raw = motion_clock::since(state.read(cx).opened_at).as_secs_f64();
            if raw < entry_len {
                window.request_animation_frame();
            }
            if entry_len > 0.0 {
                (raw / entry_len) * ENTRANCE_LENGTH
            } else {
                ENTRANCE_LENGTH
            }
        };
        let dock_p = spring_progress(elapsed, 0.06);
        let tools_p = spring_progress(elapsed, 0.12);
        let notes_open = state.read(cx).notes_open;
        let tools_open = state.read(cx).tools_open;
        let drawer_toggled_at = state.read(cx).drawer_toggled_at;
        let drawer_p = if (!notes_open && !tools_open)
            || cx.reduce_motion()
            || choice.fluidity == FluidityMode::Eco
        {
            1.0
        } else if let Some(started) = drawer_toggled_at {
            let dur = if choice.fluidity == FluidityMode::Fluid120Hz {
                0.28_f32
            } else {
                0.22_f32
            };
            let ie = motion_clock::since(started).as_secs_f32();
            if ie < dur {
                window.request_animation_frame();
            }
            ease_out_cubic(ie, dur)
        } else {
            1.0
        };
        let checks = state.read(cx).checks;
        let done_count = checks.iter().filter(|&&done| done).count();
        let last_uuid = state.read(cx).last_uuid.clone();
        let last_trim = state.read(cx).last_trim;
        let clean_status = state.read(cx).clean_status.clone();

        let top = self.bar.y + self.bar.h + 22.0 + (1.0 - dock_p) * 16.0;
        let compact = self.page_h - (self.bar.y + self.bar.h) < 250.0;
        let dark = self.dark;
        let glass = choice.glass;
        let fg = if dark { rgb(0xf5f6f8) } else { rgb(0x0e1116) };
        let muted = if dark {
            rgba(0xf5f6f8b8)
        } else {
            rgba(0x0e1116a8)
        };
        let card_bg = glass.card_bg(dark);
        let card_hover = glass.card_hover(dark);
        let border = glass.card_border(dark);
        let hover_border = rgba(0x4f8cffaa);

        let tile_count = if compact { 6 } else { 8 };
        let tile_basis = (self.bar.w - 30.0) / 4.0;
        let tiles = QUICK_SITES
            .iter()
            .take(tile_count)
            .enumerate()
            .map(|(idx, site)| {
                let emit = self.emit.clone();
                let tab = self.tab_id.clone();
                let url = site.url.to_owned();
                let tile_p = spring_progress(elapsed, 0.04 + (idx as f64) * 0.028);
                let tile_lift = (1.0 - tile_p) * 14.0;
                div()
                    .id(site.id)
                    .opacity(tile_p)
                    .mt(px(tile_lift))
                    .w(px(if compact {
                        (self.bar.w - 50.0) / 6.0
                    } else {
                        tile_basis
                    }))
                    .py(px(11.0))
                    .px(px(10.0))
                    .rounded(px(14.0))
                    .bg(card_bg)
                    .border_1()
                    .border_color(border)
                    .cursor_pointer()
                    .hover(move |s| s.bg(card_hover).border_color(hover_border))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        emit.send(
                            Msg::Store(Action::Navigate {
                                tab: tab.clone(),
                                input: url.clone(),
                            }),
                            window,
                            cx,
                        );
                    })
                    .child(
                        div()
                            .size(px(32.0))
                            .rounded(px(9.0))
                            .bg(rgb(site.accent))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(14.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(0xffffff))
                            .child(site.glyph),
                    )
                    .when(!compact, |this| {
                        this.child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(fg)
                                .child(site.label),
                        )
                    })
            });

        let notes_state = state.clone();
        let notes_pill = div()
            .id("oriel-ntp-notes-toggle")
            .px(px(13.0))
            .py(px(6.0))
            .rounded(px(999.0))
            .bg(if notes_open {
                rgba(0x4f8cff28).into()
            } else {
                card_bg
            })
            .border_1()
            .border_color(if notes_open {
                hover_border.into()
            } else {
                border
            })
            .cursor_pointer()
            .hover(move |s| s.bg(card_hover).border_color(hover_border))
            .flex()
            .items_center()
            .gap(px(6.0))
            .text_size(px(11.5))
            .font_weight(if notes_open {
                FontWeight::MEDIUM
            } else {
                FontWeight::NORMAL
            })
            .text_color(if notes_open { fg } else { muted })
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                notes_state.update(cx, |s, cx| {
                    s.notes_open = !s.notes_open;
                    if s.notes_open {
                        s.tools_open = false;
                    }
                    s.drawer_toggled_at = Some(motion_clock::now());
                    cx.notify();
                });
            })
            .child(
                div()
                    .size(px(6.0))
                    .rounded(px(999.0))
                    .bg(if done_count == 3 {
                        rgb(0x22c55e)
                    } else if notes_open {
                        rgb(0x4f8cff)
                    } else {
                        rgb(0x9b8cff)
                    }),
            )
            .child(if notes_open {
                format!("Quick Intent ({done_count}/3)")
            } else {
                "Quick Intent".to_owned()
            });

        let tools_state = state.clone();
        let tools_pill = div()
            .id("oriel-ntp-tools-toggle")
            .px(px(13.0))
            .py(px(6.0))
            .rounded(px(999.0))
            .bg(if tools_open {
                rgba(0x22c55e24).into()
            } else {
                card_bg
            })
            .border_1()
            .border_color(if tools_open {
                rgba(0x22c55e99).into()
            } else {
                border
            })
            .cursor_pointer()
            .hover(move |s| s.bg(card_hover).border_color(hover_border))
            .flex()
            .items_center()
            .gap(px(6.0))
            .text_size(px(11.5))
            .font_weight(if tools_open {
                FontWeight::MEDIUM
            } else {
                FontWeight::NORMAL
            })
            .text_color(if tools_open { fg } else { muted })
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                tools_state.update(cx, |s, cx| {
                    s.tools_open = !s.tools_open;
                    if s.tools_open {
                        s.notes_open = false;
                    }
                    s.drawer_toggled_at = Some(motion_clock::now());
                    cx.notify();
                });
            })
            .child(div().size(px(6.0)).rounded(px(999.0)).bg(rgb(0x22c55e)))
            .child("Quick Tools");

        let cmd_chip = |id: &'static str, label: &'static str, cmd: &'static str| {
            let emit = self.emit.clone();
            div()
                .id(id)
                .px(px(13.0))
                .py(px(6.0))
                .rounded(px(999.0))
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .cursor_pointer()
                .hover(move |s| s.bg(card_hover).border_color(hover_border))
                .text_size(px(11.5))
                .text_color(muted)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    emit.send(Msg::command(cmd), window, cx);
                })
                .child(label)
        };

        let layout_label = if self.classic_layout {
            "Sidebar Tabs"
        } else {
            "Classic Tabs"
        };

        let primary_row = div()
            .flex()
            .items_center()
            .justify_center()
            .flex_wrap()
            .gap(px(8.0))
            .child(notes_pill)
            .child(tools_pill)
            .child(cmd_chip(
                "oriel-ntp-layout",
                layout_label,
                Command::ToggleTabLayout.id(),
            ))
            .child(cmd_chip(
                "oriel-ntp-extensions",
                "Extensions",
                Command::ManageExtensions.id(),
            ))
            .child(cmd_chip(
                "oriel-ntp-incognito",
                "Incognito",
                Command::NewIncognitoWindow.id(),
            ));

        let utility_row = div()
            .flex()
            .items_center()
            .justify_center()
            .flex_wrap()
            .gap(px(8.0))
            .child(cmd_chip(
                "oriel-ntp-focus",
                "Focus Mode",
                Command::ToggleSidebar.id(),
            ))
            .child(cmd_chip(
                "oriel-ntp-history",
                "History",
                Command::ShowHistory.id(),
            ))
            .child(cmd_chip(
                "oriel-ntp-bookmarks",
                "Bookmarks",
                Command::ManageBookmarks.id(),
            ))
            .child(cmd_chip(
                "oriel-ntp-import",
                "Import",
                Command::ImportBrowserData.id(),
            ))
            .child(cmd_chip(
                "oriel-ntp-settings",
                "Settings",
                Command::OpenSettings.id(),
            ));

        let intent_items = [
            "Deep work session without distractions",
            "Review open research tabs & sleep unused ones",
            "Keep uBlock Origin shields active across spaces",
        ];
        let intent_card = notes_open.then(|| {
            let rows = intent_items.iter().enumerate().map(|(idx, text)| {
                let st = state.clone();
                let done = checks[idx];
                div()
                    .id(SharedString::from(format!("oriel-intent-row:{idx}")))
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .px(px(10.0))
                    .py(px(7.0))
                    .rounded(px(9.0))
                    .cursor_pointer()
                    .hover(move |s| s.bg(card_hover))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        st.update(cx, |s, cx| {
                            s.checks[idx] = !s.checks[idx];
                            cx.notify();
                        });
                    })
                    .child(
                        div()
                            .size(px(15.0))
                            .rounded(px(5.0))
                            .border_1()
                            .border_color(if done { rgb(0x4f8cff).into() } else { border })
                            .bg(if done {
                                rgb(0x4f8cff)
                            } else {
                                rgba(0x00000000)
                            })
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_size(px(10.0))
                            .text_color(rgb(0xffffff))
                            .child(if done { "✓" } else { "" }),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(if done { muted } else { fg })
                            .child(*text),
                    )
            });
            div()
                .id("oriel-intent-card")
                .opacity(drawer_p)
                .mt(px((1.0 - drawer_p) * 8.0))
                .w_full()
                .max_w(px(460.0))
                .p(px(12.0))
                .rounded(px(14.0))
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px(px(10.0))
                        .pb(px(4.0))
                        .child(
                            div()
                                .text_size(px(11.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(fg)
                                .child("Today's Intent"),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(muted)
                                .child(format!("{done_count} / 3 complete")),
                        ),
                )
                .children(rows)
        });

        let tools_card = tools_open.then(|| {
            let boost_state = state.clone();
            let active_tabs = self.active_tabs.clone();
            let active_profiles = self.active_profiles.clone();
            let uuid_state = state.clone();
            let clean_state = state.clone();
            let setup_emit = self.emit.clone();

            let cheat_pills = [
                ("@tabs", "@tabs "),
                ("@history", "@history "),
                ("@commands", "@commands "),
                ("#4f8cff", "#4f8cff"),
                ("b64:hi", "b64:hi"),
                ("10km to mi", "10km to mi"),
            ]
            .into_iter()
            .map(|(label, query)| {
                let emit = self.emit.clone();
                let prefill = query.to_owned();
                div()
                    .id(SharedString::from(format!("oriel-cheat:{label}")))
                    .px(px(8.0))
                    .py(px(3.0))
                    .rounded(px(6.0))
                    .cursor_pointer()
                    .bg(if dark {
                        rgba(0xffffff12)
                    } else {
                        rgba(0x0e11160c)
                    })
                    .hover(move |s| s.bg(rgba(0x4f8cff28)).text_color(fg))
                    .text_size(px(10.5))
                    .text_color(muted)
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        emit.send(
                            Msg::OpenCommandPanel {
                                new_tab: false,
                                text: Some(prefill.clone()),
                            },
                            window,
                            cx,
                        );
                    })
                    .child(label)
            });

            div()
                .id("oriel-tools-card")
                .opacity(drawer_p)
                .mt(px((1.0 - drawer_p) * 8.0))
                .w_full()
                .max_w(px(520.0))
                .p(px(12.0))
                .rounded(px(14.0))
                .bg(card_bg)
                .border_1()
                .border_color(border)
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(11.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(fg)
                                .child("Instant Zero-Bloat Tools"),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(muted)
                                .child(format!("{} mode", choice.fluidity.label())),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.0))
                        .child(
                            div()
                                .id("oriel-tool-boost-ram")
                                .px(px(12.0))
                                .py(px(7.0))
                                .rounded(px(9.0))
                                .bg(rgba(0x22c55e1f))
                                .border_1()
                                .border_color(rgba(0x22c55e80))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgba(0x22c55e33)))
                                .text_size(px(11.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(fg)
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .on_click(move |_, window, cx| {
                                    cx.stop_propagation();
                                    let freed = crate::trim_memory_caches(
                                        true,
                                        &active_tabs,
                                        &active_profiles,
                                    );
                                    boost_state.update(cx, |s, cx| {
                                        s.last_trim = Some(freed);
                                        cx.notify();
                                    });
                                    window.refresh();
                                })
                                .child(match last_trim {
                                    Some(n) if n > 0 => format!("Boost RAM ({n} freed)"),
                                    Some(_) => "RAM Already Lean".to_owned(),
                                    None => "Boost RAM".to_owned(),
                                }),
                        )
                        .child(
                            div()
                                .id("oriel-tool-clean-link")
                                .px(px(12.0))
                                .py(px(7.0))
                                .rounded(px(9.0))
                                .bg(rgba(0x9b8cff1f))
                                .border_1()
                                .border_color(rgba(0x9b8cff80))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgba(0x9b8cff33)))
                                .text_size(px(11.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(fg)
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .on_click(move |_, _, cx| {
                                    cx.stop_propagation();
                                    let status =
                                        match cx.read_from_clipboard().and_then(|item| item.text())
                                        {
                                            Some(raw)
                                                if raw.trim().starts_with("http://")
                                                    || raw.trim().starts_with("https://") =>
                                            {
                                                let report =
                                                    crate::oriel_features::inspect_link(raw.trim());
                                                let count = report.trackers_removed.len();
                                                if count > 0 || report.unwrapped_redirect {
                                                    cx.write_to_clipboard(
                                                        ClipboardItem::new_string(report.clean_url),
                                                    );
                                                    format!("Cleaned ({count} stripped)")
                                                } else {
                                                    "Link Already Clean".to_owned()
                                                }
                                            }
                                            _ => "Copy a URL first".to_owned(),
                                        };
                                    clean_state.update(cx, |s, cx| {
                                        s.clean_status = Some(status);
                                        cx.notify();
                                    });
                                })
                                .child(
                                    clean_status
                                        .unwrap_or_else(|| "Clean Clipboard URL".to_owned()),
                                ),
                        )
                        .child(
                            div()
                                .id("oriel-tool-uuid")
                                .px(px(12.0))
                                .py(px(7.0))
                                .rounded(px(9.0))
                                .bg(rgba(0x4f8cff1f))
                                .border_1()
                                .border_color(rgba(0x4f8cff80))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgba(0x4f8cff33)))
                                .text_size(px(11.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(fg)
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .on_click(move |_, _, cx| {
                                    cx.stop_propagation();
                                    let id = generate_uuid_v4();
                                    cx.write_to_clipboard(ClipboardItem::new_string(id.clone()));
                                    uuid_state.update(cx, |s, cx| {
                                        s.last_uuid = Some(id);
                                        cx.notify();
                                    });
                                })
                                .child(if last_uuid.is_some() {
                                    "UUID Copied ✓"
                                } else {
                                    "Copy UUID v4"
                                }),
                        )
                        .child(
                            div()
                                .id("oriel-tool-setup")
                                .px(px(12.0))
                                .py(px(7.0))
                                .rounded(px(9.0))
                                .bg(card_bg)
                                .border_1()
                                .border_color(border)
                                .cursor_pointer()
                                .hover(move |s| s.bg(card_hover).border_color(hover_border))
                                .text_size(px(11.5))
                                .text_color(muted)
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .on_click(move |_, window, cx| {
                                    cx.stop_propagation();
                                    setup_emit.send(
                                        Msg::command(Command::ShowOnboarding.id()),
                                        window,
                                        cx,
                                    );
                                })
                                .child("Setup Guide"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .flex_wrap()
                        .gap(px(6.0))
                        .children(cheat_pills),
                )
        });

        div()
            .id("oriel-ntp-dock")
            .absolute()
            .left(px(self.bar.x))
            .top(px(top))
            .w(px(self.bar.w))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(16.0))
            .child(
                div()
                    .opacity(dock_p)
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .justify_center()
                    .gap(px(10.0))
                    .children(tiles),
            )
            .child(
                div()
                    .opacity(tools_p)
                    .w_full()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(8.0))
                            .child(primary_row)
                            .child(utility_row),
                    )
                    .when_some(intent_card, |this, card| this.child(card))
                    .when_some(tools_card, |this, card| this.child(card)),
            )
    }
}

pub fn home_header(c: &Chrome, tab_id: &TabId, bar: Rect, fresh: bool) -> AnyElement {
    let profile = c.state.profile(c.window.profile_id.as_str());
    let space_name = profile
        .map(|p| p.name.clone())
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| "Personal".to_owned());
    let (asleep, saved_mb) = sleeping_count(c);
    let dark = wallpapers::selected_wallpaper().map_or(c.look.dark, |w| !w.dark_ink);
    HomeHeader {
        tab_id: tab_id.clone(),
        bar,
        dark,
        space_name,
        space_hsla: hsla(c.look.theme.hue()),
        asleep,
        saved_mb,
        fresh,
    }
    .into_any_element()
}

pub fn home_dock(
    c: &Chrome,
    tab_id: &TabId,
    bar: Rect,
    page_h: f32,
    fresh: bool,
) -> Option<AnyElement> {
    if page_h - (bar.y + bar.h + 22.0) < 110.0 {
        return None;
    }
    let dark = wallpapers::selected_wallpaper().map_or(c.look.dark, |w| !w.dark_ink);
    let classic_layout = c.state.tab_layout(c.window.id.as_str()) == TabLayout::Top;
    let active_tabs: HashSet<TabId> = c
        .state
        .windows
        .values()
        .flat_map(|w| w.active_tab_ids.values().cloned())
        .chain(std::iter::once(tab_id.clone()))
        .collect();
    let active_profiles: HashSet<ProfileId> = c
        .state
        .windows
        .values()
        .map(|w| w.profile_id.clone())
        .chain(std::iter::once(c.window.profile_id.clone()))
        .collect();
    Some(
        HomeDock {
            tab_id: tab_id.clone(),
            active_tabs,
            active_profiles,
            emit: c.emit.clone(),
            bar,
            page_h,
            dark,
            classic_layout,
            fresh,
        }
        .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_matches_time_of_day() {
        assert_eq!(greeting_for_hour(8), "Good morning");
        assert_eq!(greeting_for_hour(14), "Good afternoon");
        assert_eq!(greeting_for_hour(21), "Good evening");
    }

    #[test]
    fn quick_sites_all_use_https() {
        assert_eq!(QUICK_SITES.len(), 8);
        for site in &QUICK_SITES {
            assert!(site.url.starts_with("https://"), "{}", site.label);
        }
    }

    #[test]
    fn spring_progress_stays_bounded() {
        assert_eq!(spring_progress(0.0, 0.05), 0.0);
        assert_eq!(spring_progress(ENTRANCE_LENGTH, 0.05), 1.0);
        let mid = spring_progress(0.25, 0.05);
        assert!(mid > 0.0 && mid <= 1.0);
    }

    #[test]
    fn uuid_v4_has_expected_shape_and_uniqueness() {
        let a = generate_uuid_v4();
        let b = generate_uuid_v4();
        assert_eq!(a.len(), 36);
        assert_eq!(b.len(), 36);
        assert_ne!(a, b);
        assert_eq!(a.as_bytes()[14], b'4');
    }
}
