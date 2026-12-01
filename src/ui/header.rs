//! Sidebar navigation, unified top header toolbar, and Overview hero summary cards.

use crate::audio;
use crate::backend::{ConnectionPhase, ConnectionStatus};
use crate::ui::icons::{draw_spinner, draw_vector_icon, IconKind};
use crate::ui::theme::*;
use crate::ui::widgets::*;
use crate::ui::{Page, StudioApp};
use eframe::egui::{
    self, Color32, CursorIcon, Pos2, Rect, RichText, Rounding, Sense, Stroke, Vec2,
};

impl StudioApp {
    pub(crate) fn render_sidebar(&mut self, ui: &mut egui::Ui) {
        let p = ui_palette(ui);
        let ctx = ui.ctx().clone();
        let mut toggle_theme = false;

        // Flush console side panel (background + hairline painted by the shell).
        {
            ui.set_min_height(ui.available_height());
            {
                // Wordmark: EARFUN in ink, STUDIO in signal orange, model line in mono.
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    let (mark, _) = ui.allocate_exact_size(Vec2::new(10.0, 10.0), Sense::hover());
                    ui.painter().rect_filled(mark, Rounding::ZERO, p.accent);
                    ui.label(
                        RichText::new("EARFUN")
                            .font(font_bold(15.5))
                            .extra_letter_spacing(1.6)
                            .color(p.text_primary),
                    );
                    ui.label(
                        RichText::new("STUDIO")
                            .font(font_regular(15.5))
                            .extra_letter_spacing(1.6)
                            .color(p.accent),
                    );
                });
                ui.add_space(1.0);
                ui.horizontal(|ui| {
                    ui.add_space(15.0);
                    ui.label(
                        RichText::new("AIR PRO 4 / TW600")
                            .font(font_mono(10.0))
                            .color(p.text_muted),
                    );
                });

                ui.add_space(22.0);

                // Numbered channel-strip navigation: 01..06, active row latched with an
                // orange edge, flat card fill and ink text.
                for (idx, nav_page) in Page::ALL.into_iter().enumerate() {
                    let active = self.page == nav_page;
                    let desired = Vec2::new(ui.available_width(), 38.0);
                    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
                    let hovered = resp.hovered();
                    if hovered {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }

                    if active {
                        ui.painter().rect(
                            rect,
                            Rounding::same(RADIUS_CTRL),
                            p.nav_active_bg,
                            Stroke::new(1.0_f32, p.card_border),
                        );
                        let bar =
                            Rect::from_min_size(rect.left_top(), Vec2::new(3.0, rect.height()));
                        ui.painter().rect_filled(
                            bar,
                            Rounding {
                                nw: RADIUS_CTRL,
                                sw: RADIUS_CTRL,
                                ne: 0.0,
                                se: 0.0,
                            },
                            p.nav_active_border,
                        );
                    } else if hovered {
                        ui.painter()
                            .rect_filled(rect, Rounding::same(RADIUS_CTRL), p.nav_hover_bg);
                    }

                    let (num_col, icon_color, text_color, font) = if active {
                        (
                            p.accent,
                            p.text_primary,
                            p.text_primary,
                            font_semibold(13.2),
                        )
                    } else if hovered {
                        (
                            p.text_subtitle,
                            p.text_primary,
                            p.text_primary,
                            font_regular(13.2),
                        )
                    } else {
                        (
                            p.text_muted,
                            p.text_subtitle,
                            p.text_subtitle,
                            font_regular(13.2),
                        )
                    };

                    ui.painter().text(
                        Pos2::new(rect.left() + 12.0, rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        format!("{:02}", idx + 1),
                        font_mono(10.5),
                        num_col,
                    );
                    let icon_rect = Rect::from_min_size(
                        Pos2::new(rect.left() + 36.0, rect.center().y - 8.0),
                        Vec2::new(16.0, 16.0),
                    );
                    draw_vector_icon(ui.painter(), icon_rect, nav_page.icon(), icon_color);
                    ui.painter().text(
                        Pos2::new(rect.left() + 61.0, rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        nav_page.title(),
                        font,
                        text_color,
                    );

                    if nav_page == Page::Equalizer && self.has_unsent_eq() && self.is_connected() {
                        let dot = Rect::from_center_size(
                            Pos2::new(rect.right() - 13.0, rect.center().y),
                            Vec2::splat(6.0),
                        );
                        ui.painter().rect_filled(dot, Rounding::ZERO, p.warn_text);
                    } else if nav_page == Page::Multipoint && !self.phones.is_empty() {
                        let active_cnt = self.phones.iter().filter(|ph| ph.connected).count();
                        if active_cnt > 0 {
                            ui.painter().text(
                                Pos2::new(rect.right() - 13.0, rect.center().y),
                                egui::Align2::CENTER_CENTER,
                                format!("{}", active_cnt),
                                font_mono(10.5),
                                p.accent,
                            );
                        }
                    }

                    let shortcut_tip = format!("{} (Alt+{})", nav_page.subtitle(), idx + 1);
                    if resp.on_hover_text(shortcut_tip).clicked() {
                        self.page = nav_page;
                    }
                    ui.add_space(2.0);
                }

                // Bottom quick actions + exact-height BLE lifecycle status card
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.add_space(2.0);
                    let bottom_w = ui.available_width();
                    ui.allocate_ui_with_layout(
                        Vec2::new(bottom_w, 30.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let theme_btn_w = 30.0;
                            let bt_btn_w = (bottom_w - theme_btn_w - 6.0).max(96.0);
                            let sys_bt_label = if cfg!(target_os = "windows") {
                                tr!("Cài đặt Bluetooth", "Bluetooth settings")
                            } else {
                                tr!("Bluetooth hệ thống", "System Bluetooth")
                            };
                            let bt_btn = egui::Button::new(
                                RichText::new(sys_bt_label)
                                    .font(font_medium(11.6))
                                    .color(p.text_primary),
                            )
                            .fill(p.ctrl_bg)
                            .stroke(Stroke::new(1.0_f32, p.ctrl_border))
                            .rounding(Rounding::same(RADIUS_CTRL))
                            .min_size(Vec2::new(bt_btn_w, 30.0));
                            let bt_resp = ui.add(bt_btn);
                            if bt_resp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            if bt_resp
                                .on_hover_text(tr!(
                                    "Mở cửa sổ ghép nối Bluetooth của hệ điều hành",
                                    "Open the system Bluetooth pairing window"
                                ))
                                .clicked()
                            {
                                if let Err(e) = audio::open_bluetooth_settings() {
                                    self.show_notice(e, true);
                                }
                            }

                            let (th_rect, th_resp) = ui
                                .allocate_exact_size(Vec2::new(theme_btn_w, 30.0), Sense::click());
                            if th_resp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            let th_bg = if th_resp.hovered() {
                                p.ctrl_hover
                            } else {
                                p.ctrl_bg
                            };
                            ui.painter().rect(
                                th_rect,
                                Rounding::same(RADIUS_CTRL),
                                th_bg,
                                Stroke::new(1.0_f32, p.ctrl_border),
                            );
                            let th_icon = if p.is_dark {
                                IconKind::Sun
                            } else {
                                IconKind::Moon
                            };
                            draw_vector_icon(ui.painter(), th_rect.shrink(6.8), th_icon, p.accent);
                            let tip = tr!(
                                "Giao diện: {} (Nhấp để chuyển Sáng / Tối / Hệ thống • Alt+T)",
                                "Theme: {} (Click to cycle Light / Dark / System • Alt+T)",
                                self.settings.data.theme.label()
                            );
                            if th_resp.on_hover_text(tip).clicked() {
                                toggle_theme = true;
                            }
                        },
                    );

                    ui.add_space(8.0);

                    // LCD-style status readout anchored right above the bottom buttons.
                    let (st_rect, st_resp) =
                        ui.allocate_exact_size(Vec2::new(bottom_w, 50.0), Sense::hover());
                    let lcd_bg = if p.is_dark {
                        Color32::from_rgb(8, 8, 7)
                    } else {
                        p.ink
                    };
                    let lcd_fg = Color32::from_rgb(237, 232, 223);
                    ui.painter().rect(
                        st_rect,
                        Rounding::same(RADIUS_CTRL),
                        lcd_bg,
                        Stroke::new(1.0_f32, if p.is_dark { p.card_border } else { p.ink }),
                    );
                    let led = match self.phase {
                        ConnectionPhase::Ready => Color32::from_rgb(110, 220, 151),
                        ConnectionPhase::PairedIdle => Color32::from_rgb(242, 184, 91),
                        ConnectionPhase::Disconnected => Color32::from_rgb(112, 106, 96),
                        _ => Color32::from_rgb(255, 107, 44),
                    };
                    let dot_pos = Pos2::new(st_rect.left() + 14.0, st_rect.top() + 17.0);
                    ui.painter()
                        .circle_filled(dot_pos, 6.5, led.gamma_multiply(0.22));
                    ui.painter().circle_filled(dot_pos, 3.6, led);
                    ui.painter().text(
                        Pos2::new(st_rect.left() + 26.0, st_rect.top() + 17.0),
                        egui::Align2::LEFT_CENTER,
                        self.phase.short_label(),
                        font_medium(11.4),
                        lcd_fg,
                    );
                    let sub_info = if let Some(fw) = self.state.version.as_deref() {
                        Self::format_fw_short(fw)
                    } else {
                        concat!("EarFun Studio ", env!("CARGO_PKG_VERSION")).to_string()
                    };
                    ui.painter().text(
                        Pos2::new(st_rect.left() + 11.0, st_rect.bottom() - 13.5),
                        egui::Align2::LEFT_CENTER,
                        sub_info,
                        font_mono(10.0),
                        lcd_fg.gamma_multiply(0.55),
                    );
                    if let Some(fw) = self.state.version.as_deref() {
                        st_resp.on_hover_text(format!("Firmware: {}", fw));
                    }
                });
            }
        }

        if toggle_theme {
            self.cycle_theme_mode(&ctx);
        }
    }

    /// Overlap-proof top header: toolbar reserves right width first; page title/subtitle wrap cleanly on left.
    pub(crate) fn render_top_header(&mut self, ui: &mut egui::Ui) {
        let p = ui_palette(ui);
        let mut toggle_conn = false;
        let mut manual_refresh = false;
        let mut scan_ble = false;

        let header_w = ui.available_width();
        let header_h = if header_w < 700.0 && self.is_connected() && self.page != Page::Overview {
            58.0
        } else {
            46.0
        };
        ui.allocate_ui_with_layout(
            Vec2::new(header_w, header_h),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                let is_busy = self.busy > 0;

                if self.is_connected() {
                    if secondary_button(ui, tr!("Ngắt kết nối", "Disconnect"), !is_busy).clicked()
                    {
                        toggle_conn = true;
                    }
                    if secondary_button(ui, tr!("Đọc lại", "Re-read"), !is_busy)
                        .on_hover_text(tr!(
                            "Đọc lại trạng thái trực tiếp từ tai nghe (F5)",
                            "Re-read live status from the earbuds (F5)"
                        ))
                        .clicked()
                    {
                        manual_refresh = true;
                    }

                    if self.page != Page::Overview {
                        if let Some(codec) = self.state.codec.as_deref() {
                            readout_tag(ui, codec, p.ink, p.ink, p.on_ink);
                        }
                        let bat_summary = tr!(
                            "L {} · R {} · Hộp {}",
                            "L {} · R {} · Case {}",
                            Self::fmt_pct(self.state.bat_l),
                            Self::fmt_pct(self.state.bat_r),
                            Self::fmt_pct(self.state.bat_box),
                        );
                        readout_tag(ui, &bat_summary, p.card_bg, p.card_border, p.text_subtitle);
                    }
                } else {
                    let can_connect = !is_busy && !self.devices.is_empty();
                    let conn_label = if self.connection == ConnectionStatus::Connecting {
                        tr!("Đang nối…", "Connecting…")
                    } else {
                        tr!("Kết nối", "Connect")
                    };
                    if primary_button(ui, conn_label, can_connect)
                        .on_hover_text(if self.devices.is_empty() {
                            tr!(
                                "Bấm Quét BLE để tìm tai nghe trước",
                                "Click Scan BLE to find your earbuds first"
                            )
                        } else {
                            tr!(
                                "Mở phiên điều khiển Bluetooth LE tới tai nghe đã chọn",
                                "Open a Bluetooth LE control session to the selected earbuds"
                            )
                        })
                        .clicked()
                    {
                        toggle_conn = true;
                    }

                    if secondary_button(ui, tr!("Quét BLE", "Scan BLE"), !is_busy)
                        .on_hover_text(tr!(
                            "Quét tìm tai nghe EarFun Air Pro 4 trong 5 giây",
                            "Scan for EarFun Air Pro 4 earbuds for 5 seconds"
                        ))
                        .clicked()
                    {
                        scan_ble = true;
                    }

                    let picker_w = (ui.available_width() * 0.36).clamp(132.0, 195.0);
                    ui.add_enabled_ui(!is_busy, |ui| {
                        let selected_label = if self.devices.is_empty() {
                            tr!("Chưa thấy tai nghe", "No earbuds found").to_string()
                        } else {
                            self.devices
                                .get(self.selected_device_idx)
                                .map(|(_, name)| name.clone())
                                .unwrap_or_else(|| {
                                    tr!("Chọn tai nghe", "Select earbuds").to_string()
                                })
                        };
                        egui::ComboBox::from_id_salt("device_picker")
                            .width(picker_w)
                            .selected_text(
                                RichText::new(selected_label)
                                    .size(12.2)
                                    .color(p.text_primary),
                            )
                            .show_ui(ui, |ui| {
                                if self.devices.is_empty() {
                                    ui.label(
                                        RichText::new(tr!(
                                            "Chưa tìm thấy tai nghe. Hãy ghép đôi và bấm Quét BLE.",
                                            "No earbuds found. Pair them, then click Scan BLE."
                                        ))
                                        .size(12.0)
                                        .color(p.text_subtitle),
                                    );
                                }
                                for (i, (mac, name)) in self.devices.iter().enumerate() {
                                    let row_txt = format!("{} ({})", name, Self::short_mac(mac));
                                    ui.selectable_value(&mut self.selected_device_idx, i, row_txt);
                                }
                            });
                    });
                }

                if is_busy {
                    draw_spinner(ui, 16.0, p.accent);
                }

                let max_left = ui.available_width().max(110.0);
                let page_idx = Page::ALL
                    .iter()
                    .position(|pg| *pg == self.page)
                    .unwrap_or(0);
                ui.allocate_ui_with_layout(
                    Vec2::new(max_left, header_h),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        ui.set_max_width(max_left);
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(
                            RichText::new(format!("{:02} / {:02}", page_idx + 1, Page::ALL.len()))
                                .font(font_mono(10.5))
                                .color(p.accent),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(self.page.title())
                                    .font(font_bold(24.0))
                                    .color(p.text_primary),
                            )
                            .truncate(),
                        )
                        .on_hover_text(self.page.subtitle());
                    },
                );
            },
        );

        if toggle_conn {
            self.toggle_connect();
        }
        if manual_refresh {
            self.trigger_manual_query();
        }
        if scan_ble {
            let core = self.backend.core.clone();
            self.backend.spawn_task(async move { core.scan().await });
        }
    }

    /// Hero summary strip shown on Overview: Device Status Card + 3 Battery Cards.
    /// Dynamically scales down cleanly to 860px window width with zero horizontal overflow.
    pub(crate) fn render_hero_summary(&mut self, ui: &mut egui::Ui) {
        let p = ui_palette(ui);
        let total_w = ui.available_width();
        let gap = 10.0;
        let col_w = ((total_w - gap * 3.0 - 1.0) / 5.0).max(70.0);
        let device_card_w = col_w * 2.0;
        let card_h = 106.0;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;

            // 1. Device card (2/5 width): name, LED status, codec/multipoint tags.
            let (dev_rect, _) =
                ui.allocate_exact_size(Vec2::new(device_card_w, card_h), Sense::hover());
            ui.painter().rect(
                dev_rect,
                Rounding::same(RADIUS_CARD),
                p.card_bg,
                Stroke::new(1.0_f32, p.card_border),
            );

            let mut dev_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(dev_rect.shrink(14.0))
                    .layout(egui::Layout::top_down(egui::Align::LEFT)),
            );
            dev_ui.horizontal(|ui| {
                draw_icon_badge(ui, 38.0, p.badge_icon_bg, IconKind::Earbud, p.text_primary);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.label(
                        RichText::new("EarFun Air Pro 4")
                            .font(font_bold(15.0))
                            .color(p.text_primary),
                    );
                    let led = match self.phase {
                        ConnectionPhase::Ready => p.success_text,
                        ConnectionPhase::PairedIdle => p.warn_text,
                        ConnectionPhase::Disconnected => p.text_muted,
                        _ => p.accent,
                    };
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let (dot, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                        ui.painter()
                            .circle_filled(dot.center(), 4.0, led.gamma_multiply(0.25));
                        ui.painter().circle_filled(dot.center(), 2.6, led);
                        ui.label(
                            RichText::new(self.phase.short_label())
                                .font(font_medium(11.3))
                                .color(p.text_subtitle),
                        );
                    });
                });
            });

            dev_ui.add_space(8.0);
            dev_ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let codec = self.state.codec.as_deref().unwrap_or("Codec —");
                readout_tag(ui, codec, p.ink, p.ink, p.on_ink);

                if let Some(dual) = self.state.dual {
                    let lbl = if dual {
                        tr!("Đa điểm: Bật", "Multipoint: On")
                    } else {
                        tr!("Đa điểm: Tắt", "Multipoint: Off")
                    };
                    status_pill(ui, lbl, p.card_bg, p.ctrl_border, p.text_subtitle);
                } else if !self.is_connected() && !self.devices.is_empty() {
                    let lbl = tr!("{} đã ghép", "{} paired", self.devices.len());
                    status_pill(ui, &lbl, p.card_bg, p.ctrl_border, p.text_subtitle);
                }
                if let Some(true) = self.state.game {
                    status_pill(ui, "Game Mode", p.warn_bg, p.warn_border, p.warn_text);
                }
            });

            // 2. Three battery meters (left, right, case): tracked label, mono readout,
            //    segmented LED bar.
            let bat_items = [
                (tr!("Tai trái", "Left"), self.state.bat_l, IconKind::Earbud),
                (tr!("Tai phải", "Right"), self.state.bat_r, IconKind::Earbud),
                (tr!("Hộp sạc", "Case"), self.state.bat_box, IconKind::Case),
            ];
            for (title, val, icon_kind) in bat_items {
                let (bat_rect, bat_resp) =
                    ui.allocate_exact_size(Vec2::new(col_w, card_h), Sense::hover());
                ui.painter().rect(
                    bat_rect,
                    Rounding::same(RADIUS_CARD),
                    p.card_bg,
                    Stroke::new(1.0_f32, p.card_border),
                );

                let inner = bat_rect.shrink(14.0);
                let icon_r = Rect::from_min_size(inner.left_top(), Vec2::new(13.0, 13.0));
                draw_vector_icon(ui.painter(), icon_r, icon_kind, p.text_subtitle);
                let label_galley = ui.painter().layout_no_wrap(
                    title.to_uppercase(),
                    font_semibold(9.8),
                    p.text_subtitle,
                );
                let max_label_w = inner.width() - 19.0;
                let label_pos = Pos2::new(inner.left() + 19.0, inner.top() + 6.5);
                if label_galley.size().x <= max_label_w {
                    ui.painter().galley(
                        Pos2::new(label_pos.x, label_pos.y - label_galley.size().y * 0.5),
                        label_galley,
                        p.text_subtitle,
                    );
                } else {
                    // Narrow windows: fall back to the plain-case label, clipped to the card.
                    ui.painter().with_clip_rect(inner).text(
                        label_pos,
                        egui::Align2::LEFT_CENTER,
                        title,
                        font_semibold(9.8),
                        p.text_subtitle,
                    );
                }

                let pct_color = match val {
                    Some(v) if v <= 15 => p.danger_text,
                    Some(_) => p.text_primary,
                    None => p.text_muted,
                };
                let num = val
                    .map(|v| v.to_string())
                    .unwrap_or_else(|| "—".to_string());
                let num_galley = ui.painter().layout_no_wrap(num, font_mono(28.0), pct_color);
                let num_pos = Pos2::new(
                    inner.left(),
                    inner.center().y + 2.0 - num_galley.size().y * 0.5,
                );
                let num_w = num_galley.size().x;
                ui.painter().galley(num_pos, num_galley, pct_color);
                if val.is_some() {
                    ui.painter().text(
                        Pos2::new(inner.left() + num_w + 2.0, inner.center().y + 7.0),
                        egui::Align2::LEFT_CENTER,
                        "%",
                        font_mono(13.0),
                        p.text_subtitle,
                    );
                }

                let bar_rect = Rect::from_min_max(
                    Pos2::new(inner.left(), inner.bottom() - 8.0),
                    Pos2::new(inner.right(), inner.bottom()),
                );
                let (frac, bar_col) = match val {
                    Some(v) => ((v.min(100) as f32) / 100.0, battery_bar_color(v, p.is_dark)),
                    None => (0.0, Color32::TRANSPARENT),
                };
                draw_progress_bar(ui, bar_rect, frac, bar_col);

                if let Some(v) = val {
                    let tip = if v <= 15 {
                        tr!(
                            "{}: {}% (Pin yếu — nên sạc sớm)",
                            "{}: {}% (Low battery — charge soon)",
                            title,
                            v
                        )
                    } else {
                        format!("{}: {}%", title, v)
                    };
                    bat_resp.on_hover_text(tip);
                }
            }
        });
    }

    pub(crate) fn fmt_pct(val: Option<u8>) -> String {
        val.map(|v| format!("{}%", v))
            .unwrap_or_else(|| "—".to_string())
    }

    pub(crate) fn short_mac(mac: &str) -> String {
        let chars: Vec<char> = mac.chars().collect();
        if chars.len() > 8 {
            let tail: String = chars[chars.len() - 5..].iter().collect();
            format!("…{}", tail)
        } else {
            mac.to_string()
        }
    }

    /// Format firmware version cleanly for compact badges without splitting inside date digits.
    pub(crate) fn format_fw_short(fw: &str) -> String {
        let trimmed = fw.trim();
        if trimmed.chars().count() <= 19 {
            return format!("FW {}", trimmed);
        }
        if let Some((_, tail)) = trimmed.rsplit_once('_') {
            if !tail.is_empty() && tail.chars().count() <= 12 {
                let model = trimmed
                    .split(['-', '_'])
                    .next()
                    .filter(|m| !m.is_empty() && *m != tail);
                if let Some(m) = model {
                    let candidate = format!("FW {} · {}", m, tail);
                    if candidate.chars().count() <= 22 {
                        return candidate;
                    }
                }
                return format!("FW …{}", tail);
            }
        }
        let chars: Vec<char> = trimmed.chars().collect();
        let tail: String = chars[chars.len().saturating_sub(14)..].iter().collect();
        format!("FW …{}", tail)
    }
}
