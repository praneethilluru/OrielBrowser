use std::sync::Arc;
use std::time::Instant;

use ardia_state::commands::Command;
use ardia_state::model::{SidebarSide, TabLayout};
use ardia_state::settings::SettingsPatch;
use ardia_state::{Action, ProfileId, ProfilePatch, WindowId};
use ardia_theme::ProfileColor;
use ardia_theme::oriel_presets::OrielPreset;
use ardia_theme::profile_theme::ThemeMode;
use gpui::{
    AnyElement, App, ElementId, FontWeight, IntoElement, MouseButton, ParentElement, RenderOnce,
    SharedString, Styled, Window, deferred, div, linear_color_stop, linear_gradient, prelude::*,
    rgb, rgba,
};

use crate::msg::{Emit, Msg};
use crate::ntp::wallpapers::{
    FluidityMode, GlassIntensity, WallpaperCategory, current_choice, render_thumbnail,
    set_fluidity_mode, set_glass_intensity, set_wallpaper, wallpapers_in,
};
use crate::primitives::icons::{Icon, icon};
use crate::primitives::theme_bridge::hsla;
use crate::scale::px;
use crate::sidebar::motion_clock;
use crate::window::chrome::Chrome;

pub const STUDIO_WIDTH: f32 = 548.0;
pub const STUDIO_PRIORITY: usize = 3;
pub const INSET: f32 = 20.0;
const OPEN_DURATION: f32 = 0.28;
const TAB_DURATION: f32 = 0.20;

fn ease_out_cubic(elapsed: f32, duration: f32) -> f32 {
    if elapsed >= duration {
        return 1.0;
    }
    let t = (elapsed / duration).clamp(0.0, 1.0);
    let inv = 1.0 - t;
    1.0 - inv * inv * inv
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum StudioTab {
    #[default]
    Wallpapers,
    Themes,
    Layout,
}

impl StudioTab {
    const ALL: [Self; 3] = [Self::Wallpapers, Self::Themes, Self::Layout];

    fn label(self) -> &'static str {
        match self {
            Self::Wallpapers => "Wallpapers (50)",
            Self::Themes => "Theme Engine",
            Self::Layout => "Layout & Extensions",
        }
    }
}

struct StudioState {
    open: bool,
    tab: StudioTab,
    category: Option<WallpaperCategory>,
    opened_at: Instant,
    tab_switched_at: Instant,
}

impl Default for StudioState {
    fn default() -> Self {
        let now = motion_clock::now();
        Self {
            open: false,
            tab: StudioTab::Wallpapers,
            category: None,
            opened_at: now,
            tab_switched_at: now,
        }
    }
}

#[derive(IntoElement)]
pub struct OrielStudioCorner {
    window: WindowId,
    profile_id: ProfileId,
    chosen_color: Option<ProfileColor>,
    layout: TabLayout,
    side: SidebarSide,
    dark: bool,
    emit: Emit,
}

impl OrielStudioCorner {
    pub fn new(c: &Chrome) -> Self {
        let chosen_color = c
            .state
            .profile(c.window.profile_id.as_str())
            .map(|p| p.color.preset());
        let dark =
            crate::ntp::wallpapers::selected_wallpaper().map_or(c.look.dark, |w| !w.dark_ink);
        Self {
            window: c.window.id.clone(),
            profile_id: c.window.profile_id.clone(),
            chosen_color,
            layout: c.state.tab_layout(c.window.id.as_str()),
            side: c.state.settings.sidebar_side,
            dark,
            emit: c.emit.clone(),
        }
    }
}

fn preset_preview_pair(preset: OrielPreset) -> (u32, u32) {
    match preset {
        OrielPreset::ObsidianGlass => (0x0E1116, 0x263147),
        OrielPreset::AlabasterLight => (0xF6F7F9, 0xDFE6F2),
        OrielPreset::NordicMist => (0xECF2F6, 0xC6D8E4),
        OrielPreset::MidnightSlate => (0x0F1220, 0x262D4D),
        OrielPreset::WarmPaper => (0xF7F2E8, 0xE7D9C6),
    }
}

fn render_wallpapers_tab(
    state: &gpui::Entity<StudioState>,
    category: Option<WallpaperCategory>,
    dark: bool,
) -> AnyElement {
    let choice = current_choice();
    let active_id = choice.wallpaper_id.as_deref();
    let fg = if dark { rgb(0xf5f6f8) } else { rgb(0x0e1116) };
    let muted = if dark {
        rgba(0xf5f6f8a0)
    } else {
        rgba(0x0e111696)
    };
    let chip_bg = if dark {
        rgba(0xffffff12)
    } else {
        rgba(0x0e11160d)
    };
    let chip_hover = if dark {
        rgba(0xffffff22)
    } else {
        rgba(0x0e111618)
    };
    let border = if dark {
        rgba(0xffffff1f)
    } else {
        rgba(0x0e111616)
    };

    let cat_chip = |id: SharedString, label: &'static str, target: Option<WallpaperCategory>| {
        let selected = category == target;
        let st = state.clone();
        div()
            .id(id)
            .px(px(10.0))
            .py(px(4.0))
            .rounded(px(999.0))
            .cursor_pointer()
            .text_size(px(11.0))
            .font_weight(if selected {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::NORMAL
            })
            .bg(if selected { rgba(0x4f8cff2e) } else { chip_bg })
            .border_1()
            .border_color(if selected { rgb(0x4f8cff) } else { border })
            .text_color(if selected { fg } else { muted })
            .hover(move |s| s.bg(chip_hover))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, _, cx| {
                cx.stop_propagation();
                st.update(cx, |s, cx| {
                    s.category = target;
                    cx.notify();
                });
            })
            .child(label)
    };

    let mut categories = div()
        .flex()
        .items_center()
        .flex_wrap()
        .gap(px(6.0))
        .child(cat_chip("oriel-wp-cat:all".into(), "All (50)", None));
    for cat in WallpaperCategory::ALL {
        categories = categories.child(cat_chip(
            SharedString::from(format!("oriel-wp-cat:{}", cat.id())),
            cat.label(),
            Some(cat),
        ));
    }

    let items = wallpapers_in(category).into_iter().map(|w| {
        let selected = active_id == Some(w.id);
        let id = w.id.to_owned();
        let st = state.clone();
        div()
            .id(SharedString::from(format!("oriel-wp-tile:{}", w.id)))
            .w(px(95.0))
            .flex()
            .flex_col()
            .gap(px(4.0))
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                set_wallpaper(Some(id.clone()));
                st.update(cx, |_, cx| cx.notify());
                window.refresh();
            })
            .child(
                div()
                    .relative()
                    .rounded(px(11.0))
                    .p(px(2.0))
                    .border_2()
                    .border_color(if selected {
                        rgba(0x4f8cffff)
                    } else {
                        rgba(0x00000000)
                    })
                    .child(render_thumbnail(w))
                    .when(selected, |this| {
                        this.child(
                            div()
                                .absolute()
                                .top(px(5.0))
                                .right(px(5.0))
                                .size(px(16.0))
                                .rounded(px(999.0))
                                .bg(rgb(0x4f8cff))
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(10.0))
                                .text_color(rgb(0xffffff))
                                .child("✓"),
                        )
                    }),
            )
            .child(
                div()
                    .text_size(px(10.0))
                    .text_color(if selected { fg } else { muted })
                    .truncate()
                    .child(w.name),
            )
    });

    let glass_pills = GlassIntensity::ALL.into_iter().map(|level| {
        let selected = choice.glass == level;
        let st = state.clone();
        div()
            .id(SharedString::from(format!("oriel-glass:{}", level.label())))
            .px(px(9.0))
            .py(px(3.0))
            .rounded(px(999.0))
            .cursor_pointer()
            .text_size(px(10.5))
            .bg(if selected { rgba(0x4f8cff2e) } else { chip_bg })
            .border_1()
            .border_color(if selected { rgb(0x4f8cff) } else { border })
            .text_color(if selected { fg } else { muted })
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                set_glass_intensity(level);
                st.update(cx, |_, cx| cx.notify());
                window.refresh();
            })
            .child(level.label())
    });

    let reset_state = state.clone();
    let reset_btn = div()
        .id("oriel-wp-reset")
        .px(px(10.0))
        .py(px(4.0))
        .rounded(px(999.0))
        .cursor_pointer()
        .text_size(px(10.5))
        .text_color(muted)
        .bg(chip_bg)
        .border_1()
        .border_color(border)
        .hover(move |s| s.bg(chip_hover).text_color(fg))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            set_wallpaper(None);
            reset_state.update(cx, |_, cx| cx.notify());
            window.refresh();
        })
        .child("Reset Default");

    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(categories)
        .child(
            div()
                .id("oriel-wp-grid")
                .h(px(268.0))
                .overflow_y_scroll()
                .flex()
                .flex_wrap()
                .gap(px(8.0))
                .pr(px(4.0))
                .children(items),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .pt(px(8.0))
                .border_t_1()
                .border_color(border)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .child(div().text_size(px(11.0)).text_color(muted).child("Glass"))
                        .children(glass_pills),
                )
                .child(reset_btn),
        )
        .into_any_element()
}

fn render_themes_tab(corner: &OrielStudioCorner) -> AnyElement {
    let dark = corner.dark;
    let fg = if dark { rgb(0xf5f6f8) } else { rgb(0x0e1116) };
    let muted = if dark {
        rgba(0xf5f6f8a0)
    } else {
        rgba(0x0e111696)
    };
    let card_bg = if dark {
        rgba(0xffffff0f)
    } else {
        rgba(0x0e111608)
    };
    let card_hover = if dark {
        rgba(0xffffff1a)
    } else {
        rgba(0x0e111612)
    };
    let border = if dark {
        rgba(0xffffff20)
    } else {
        rgba(0x0e111618)
    };

    let preset_cards = OrielPreset::ALL.into_iter().map(|preset| {
        let emit = corner.emit.clone();
        let pid = corner.profile_id.clone();
        let (c1, c2) = preset_preview_pair(preset);
        let accent = preset.accent();
        let accent_rgb = rgb(((accent.r * 255.0) as u32) << 16
            | ((accent.g * 255.0) as u32) << 8
            | (accent.b * 255.0) as u32);
        let mode_label = match preset.mode() {
            ThemeMode::Dark => "Dark",
            ThemeMode::Light => "Light",
            ThemeMode::Auto => "Auto",
        };
        div()
            .id(SharedString::from(format!(
                "oriel-studio-preset:{}",
                preset.id()
            )))
            .w(px(162.0))
            .p(px(8.0))
            .rounded(px(12.0))
            .bg(card_bg)
            .border_1()
            .border_color(border)
            .cursor_pointer()
            .hover(move |s| s.bg(card_hover).border_color(rgba(0x4f8cff99)))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                emit.send(
                    Msg::Store(Action::UpdateProfile {
                        profile: pid.clone(),
                        patch: ProfilePatch {
                            theme: Some(Some(Arc::new(preset.theme()))),
                            ..ProfilePatch::default()
                        },
                    }),
                    window,
                    cx,
                );
            })
            .child(
                div()
                    .h(px(46.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(rgba(0xffffff24))
                    .bg(linear_gradient(
                        135.0,
                        linear_color_stop(rgb(c1), 0.0),
                        linear_color_stop(rgb(c2), 1.0),
                    ))
                    .flex()
                    .items_end()
                    .justify_end()
                    .p(px(6.0))
                    .child(div().size(px(12.0)).rounded(px(999.0)).bg(accent_rgb)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_size(px(11.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(fg)
                            .child(preset.label()),
                    )
                    .child(
                        div()
                            .text_size(px(10.0))
                            .text_color(muted)
                            .child(mode_label),
                    ),
            )
    });

    let swatches = ProfileColor::ALL.into_iter().map(|color| {
        let selected = corner.chosen_color == Some(color);
        let emit = corner.emit.clone();
        let pid = corner.profile_id.clone();
        div()
            .id(SharedString::from(format!(
                "oriel-studio-swatch:{}",
                color.key()
            )))
            .size(px(26.0))
            .rounded(px(999.0))
            .cursor_pointer()
            .p(px(2.0))
            .border_2()
            .border_color(if selected {
                rgba(0x4f8cffff)
            } else {
                rgba(0x00000000)
            })
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                emit.send(
                    Msg::Store(Action::UpdateProfile {
                        profile: pid.clone(),
                        patch: ProfilePatch {
                            color: Some(color),
                            theme: Some(None),
                            ..ProfilePatch::default()
                        },
                    }),
                    window,
                    cx,
                );
            })
            .child(
                div()
                    .size_full()
                    .rounded(px(999.0))
                    .bg(hsla(color.spec().swatch)),
            )
    });

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child("OKLab Surface Themes"),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(muted)
                        .child("Applies instantly across sidebar, glass chrome, and new tabs."),
                ),
        )
        .child(div().flex().flex_wrap().gap(px(8.0)).children(preset_cards))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .pt(px(10.0))
                .border_t_1()
                .border_color(border)
                .child(
                    div()
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(fg)
                        .child("Profile Accent Tint"),
                )
                .child(div().flex().flex_wrap().gap(px(8.0)).children(swatches)),
        )
        .into_any_element()
}

fn render_layout_tab(corner: &OrielStudioCorner, state: &gpui::Entity<StudioState>) -> AnyElement {
    let dark = corner.dark;
    let fg = if dark { rgb(0xf5f6f8) } else { rgb(0x0e1116) };
    let muted = if dark {
        rgba(0xf5f6f8a0)
    } else {
        rgba(0x0e111696)
    };
    let card_bg = if dark {
        rgba(0xffffff0f)
    } else {
        rgba(0x0e111608)
    };
    let card_hover = if dark {
        rgba(0xffffff1a)
    } else {
        rgba(0x0e111612)
    };
    let border = if dark {
        rgba(0xffffff20)
    } else {
        rgba(0x0e111618)
    };
    let sidebar_on = corner.layout == TabLayout::Sidebar;

    let layout_card = |id: &'static str,
                       layout: TabLayout,
                       title: &'static str,
                       subtitle: &'static str,
                       selected: bool| {
        let emit = corner.emit.clone();
        let win = corner.window.clone();
        div()
            .id(id)
            .flex_1()
            .p(px(12.0))
            .rounded(px(12.0))
            .cursor_pointer()
            .bg(if selected { rgba(0x4f8cff1f) } else { card_bg })
            .border_1()
            .border_color(if selected { rgb(0x4f8cff) } else { border })
            .hover(move |s| s.bg(card_hover))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                emit.send(
                    Msg::Store(Action::SetTabLayout {
                        window: Some(win.clone()),
                        layout,
                    }),
                    window,
                    cx,
                );
            })
            .child(
                div()
                    .h(px(52.0))
                    .rounded(px(8.0))
                    .border_1()
                    .border_color(border)
                    .bg(if dark {
                        rgba(0x0b0f1780)
                    } else {
                        rgba(0xffffff90)
                    })
                    .p(px(5.0))
                    .flex()
                    .when(layout == TabLayout::Top, |this| {
                        this.flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .h(px(9.0))
                                    .w_full()
                                    .rounded(px(3.0))
                                    .bg(rgba(0x4f8cff66)),
                            )
                            .child(div().flex_1().rounded(px(4.0)).bg(card_bg))
                    })
                    .when(layout == TabLayout::Sidebar, |this| {
                        this.gap(px(4.0))
                            .child(
                                div()
                                    .w(px(34.0))
                                    .h_full()
                                    .rounded(px(3.0))
                                    .bg(rgba(0x4f8cff66)),
                            )
                            .child(div().flex_1().rounded(px(4.0)).bg(card_bg))
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(fg)
                            .child(title),
                    )
                    .child(div().text_size(px(10.5)).text_color(muted).child(subtitle)),
            )
    };

    let side_btn = |id: &'static str, label: &'static str, side: SidebarSide| {
        let selected = corner.side == side;
        let emit = corner.emit.clone();
        let value = if side == SidebarSide::Right {
            "right"
        } else {
            "left"
        };
        div()
            .id(id)
            .px(px(12.0))
            .py(px(5.0))
            .rounded(px(999.0))
            .cursor_pointer()
            .text_size(px(11.0))
            .bg(if selected { rgba(0x4f8cff2e) } else { card_bg })
            .border_1()
            .border_color(if selected { rgb(0x4f8cff) } else { border })
            .text_color(if selected { fg } else { muted })
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                emit.send(
                    Msg::Store(Action::UpdateSettings {
                        patch: SettingsPatch::new().set("sidebarSide", value),
                        from_sync: false,
                    }),
                    window,
                    cx,
                );
            })
            .child(label)
    };

    let cmd_tile = |id: &'static str, title: &'static str, sub: &'static str, cmd: &'static str| {
        let emit = corner.emit.clone();
        div()
            .id(id)
            .w(px(244.0))
            .p(px(10.0))
            .rounded(px(10.0))
            .bg(card_bg)
            .border_1()
            .border_color(border)
            .cursor_pointer()
            .hover(move |s| s.bg(card_hover).border_color(rgba(0x4f8cff88)))
            .flex()
            .flex_col()
            .gap(px(2.0))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                emit.send(Msg::command(cmd), window, cx);
            })
            .child(
                div()
                    .text_size(px(11.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(fg)
                    .child(title),
            )
            .child(div().text_size(px(10.0)).text_color(muted).child(sub))
    };

    let current_fluidity = current_choice().fluidity;
    let fluidity_pills = FluidityMode::ALL.into_iter().map(|mode| {
        let selected = current_fluidity == mode;
        let st = state.clone();
        div()
            .id(SharedString::from(format!(
                "oriel-fluidity:{}",
                mode.label()
            )))
            .px(px(11.0))
            .py(px(5.0))
            .rounded(px(999.0))
            .cursor_pointer()
            .text_size(px(11.0))
            .bg(if selected { rgba(0x4f8cff2e) } else { card_bg })
            .border_1()
            .border_color(if selected { rgb(0x4f8cff) } else { border })
            .text_color(if selected { fg } else { muted })
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(move |_, window, cx| {
                cx.stop_propagation();
                set_fluidity_mode(mode);
                st.update(cx, |_, cx| cx.notify());
                window.refresh();
            })
            .child(mode.label())
    });

    div()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .flex()
                .gap(px(10.0))
                .child(layout_card(
                    "oriel-studio-layout-classic",
                    TabLayout::Top,
                    "Classic Top Tabs",
                    "Traditional horizontal tab bar along the top edge",
                    !sidebar_on,
                ))
                .child(layout_card(
                    "oriel-studio-layout-sidebar",
                    TabLayout::Sidebar,
                    "Modern Sidebar",
                    "Vertical Arc-style spaces, folders & pinned tiles",
                    sidebar_on,
                )),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(2.0))
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(muted)
                        .child("Sidebar placement"),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(6.0))
                        .child(side_btn("oriel-side-left", "Left", SidebarSide::Left))
                        .child(side_btn("oriel-side-right", "Right", SidebarSide::Right)),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .px(px(2.0))
                .pt(px(8.0))
                .border_t_1()
                .border_color(border)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(1.0))
                        .child(
                            div()
                                .text_size(px(11.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(fg)
                                .child("Fluidity & Efficiency"),
                        )
                        .child(
                            div()
                                .text_size(px(10.0))
                                .text_color(muted)
                                .child("Syncs motion to display refresh (0% idle CPU)"),
                        ),
                )
                .child(div().flex().gap(px(6.0)).children(fluidity_pills)),
        )
        .child(
            div()
                .pt(px(10.0))
                .border_t_1()
                .border_color(border)
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(fg)
                        .child("Extensions & Quick Tools"),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(8.0))
                        .child(cmd_tile(
                            "oriel-studio-ext-manage",
                            "Manage Extensions",
                            "Built-in uBlock Origin & Chrome Web Store add-ons",
                            Command::ManageExtensions.id(),
                        ))
                        .child(cmd_tile(
                            "oriel-studio-ext-pin",
                            "Pin Extensions",
                            "Choose which extension icons sit in the toolbar",
                            Command::PinExtensions.id(),
                        ))
                        .child(cmd_tile(
                            "oriel-studio-import",
                            "Import Browser Data",
                            "Bring bookmarks, history & passwords over",
                            Command::ImportBrowserData.id(),
                        ))
                        .child(cmd_tile(
                            "oriel-studio-setup",
                            "Setup Guide",
                            "Replay the Oriel welcome walkthrough",
                            Command::ShowOnboarding.id(),
                        )),
                ),
        )
        .into_any_element()
}

impl RenderOnce for OrielStudioCorner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(
            ElementId::Name(SharedString::from(format!(
                "oriel-studio:{}",
                self.window.as_str()
            ))),
            cx,
            |_, _| StudioState::default(),
        );
        let open = state.read(cx).open;
        let tab = state.read(cx).tab;
        let category = state.read(cx).category;
        let opened_at = state.read(cx).opened_at;
        let tab_switched_at = state.read(cx).tab_switched_at;
        let fluidity = current_choice().fluidity;
        let (open_p, tab_p) = if !open || cx.reduce_motion() || fluidity == FluidityMode::Eco {
            (1.0, 1.0)
        } else {
            let open_dur = if fluidity == FluidityMode::Fluid120Hz {
                0.32
            } else {
                OPEN_DURATION
            };
            let tab_dur = if fluidity == FluidityMode::Fluid120Hz {
                0.24
            } else {
                TAB_DURATION
            };
            let oe = motion_clock::since(opened_at).as_secs_f32();
            let te = motion_clock::since(tab_switched_at).as_secs_f32();
            if oe < open_dur || te < tab_dur {
                window.request_animation_frame();
            }
            (ease_out_cubic(oe, open_dur), ease_out_cubic(te, tab_dur))
        };
        let dark = self.dark;
        let fg = if dark { rgb(0xf5f6f8) } else { rgb(0x0e1116) };
        let muted = if dark {
            rgba(0xf5f6f8a8)
        } else {
            rgba(0x0e111699)
        };
        let sheet_bg = if dark {
            rgba(0x0d121ce8)
        } else {
            rgba(0xf7f9fceb)
        };
        let border = if dark {
            rgba(0xffffff28)
        } else {
            rgba(0x0e11161f)
        };
        let pill_bg = if dark {
            rgba(0x101622c8)
        } else {
            rgba(0xffffffd4)
        };
        let pill_hover = if dark {
            rgba(0x1a2336e6)
        } else {
            rgba(0xffffffff)
        };

        let toggle_state = state.clone();
        let close_state = state.clone();
        let catcher_state = state.clone();

        let sheet = open.then(|| {
            let tab_pills = StudioTab::ALL.into_iter().map(|t| {
                let selected = tab == t;
                let st = state.clone();
                div()
                    .id(SharedString::from(format!(
                        "oriel-studio-tab:{}",
                        t.label()
                    )))
                    .px(px(12.0))
                    .py(px(6.0))
                    .rounded(px(999.0))
                    .cursor_pointer()
                    .text_size(px(11.5))
                    .font_weight(if selected {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .bg(if selected {
                        rgba(0x4f8cff2e)
                    } else {
                        rgba(0x00000000)
                    })
                    .border_1()
                    .border_color(if selected {
                        rgba(0x4f8cffcc)
                    } else {
                        rgba(0x00000000)
                    })
                    .text_color(if selected { fg } else { muted })
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        st.update(cx, |s, cx| {
                            if s.tab != t {
                                s.tab = t;
                                s.tab_switched_at = motion_clock::now();
                            }
                            cx.notify();
                        });
                    })
                    .child(t.label())
            });

            let body = match tab {
                StudioTab::Wallpapers => render_wallpapers_tab(&state, category, dark),
                StudioTab::Themes => render_themes_tab(&self),
                StudioTab::Layout => render_layout_tab(&self, &state),
            };

            deferred(
                div()
                    .absolute()
                    .inset_0()
                    .child(
                        div()
                            .id("oriel-studio-catcher")
                            .absolute()
                            .inset_0()
                            .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                                cx.stop_propagation();
                                catcher_state.update(cx, |s, cx| {
                                    s.open = false;
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        div()
                            .id("oriel-studio-sheet")
                            .absolute()
                            .right(px(INSET))
                            .bottom(px(INSET + 28.0 + 16.0 * open_p))
                            .opacity(open_p)
                            .w(px(STUDIO_WIDTH))
                            .p(px(18.0))
                            .rounded(px(20.0))
                            .bg(sheet_bg)
                            .border_1()
                            .border_color(border)
                            .flex()
                            .flex_col()
                            .gap(px(14.0))
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(1.0))
                                            .child(
                                                div()
                                                    .text_size(px(14.5))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(fg)
                                                    .child("Customize Oriel"),
                                            )
                                            .child(
                                                div().text_size(px(10.5)).text_color(muted).child(
                                                    "Zero-bloat studio · instant HiDPI rendering",
                                                ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id("oriel-studio-close")
                                            .size(px(26.0))
                                            .rounded(px(999.0))
                                            .cursor_pointer()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_color(muted)
                                            .hover(move |s| s.bg(pill_hover).text_color(fg))
                                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                                cx.stop_propagation()
                                            })
                                            .on_click(move |_, _, cx| {
                                                cx.stop_propagation();
                                                close_state.update(cx, |s, cx| {
                                                    s.open = false;
                                                    cx.notify();
                                                });
                                            })
                                            .child(icon(Icon::XMark, 12.0, fg)),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .p(px(3.0))
                                    .rounded(px(999.0))
                                    .bg(if dark {
                                        rgba(0xffffff0e)
                                    } else {
                                        rgba(0x0e11160a)
                                    })
                                    .border_1()
                                    .border_color(border)
                                    .children(tab_pills),
                            )
                            .child(div().opacity(tab_p).mt(px((1.0 - tab_p) * 8.0)).child(body)),
                    ),
            )
            .with_priority(STUDIO_PRIORITY)
        });

        div()
            .absolute()
            .inset_0()
            .when_some(sheet, |this, el| this.child(el))
            .child(
                div()
                    .id("ntp-customize")
                    .debug_selector(|| "ntp-customize".into())
                    .absolute()
                    .right(px(INSET))
                    .bottom(px(INSET))
                    .px(px(14.0))
                    .py(px(8.0))
                    .rounded(px(999.0))
                    .cursor_pointer()
                    .bg(if open { rgba(0x4f8cff30) } else { pill_bg })
                    .border_1()
                    .border_color(if open { rgb(0x4f8cff) } else { border })
                    .hover(move |s| s.bg(pill_hover).border_color(rgba(0x4f8cff99)))
                    .flex()
                    .items_center()
                    .gap(px(7.0))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(move |_, _, cx| {
                        cx.stop_propagation();
                        toggle_state.update(cx, |s, cx| {
                            s.open = !s.open;
                            if s.open {
                                let now = motion_clock::now();
                                s.opened_at = now;
                                s.tab_switched_at = now;
                            }
                            cx.notify();
                        });
                    })
                    .child(icon(Icon::Palette, 13.0, fg))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(fg)
                            .child("Customize"),
                    ),
            )
            .into_any_element()
    }
}
