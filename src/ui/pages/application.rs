//! Application settings: Light/Dark/System theme switcher, auto-reconnect policy,
//! keyboard shortcuts, and privacy-redacted virtualized BLE diagnostic log.

use crate::audio;
use crate::i18n::{self, Language};
use crate::protocol as p;
use crate::settings::{self, ThemeMode};
use crate::ui::theme::*;
use crate::ui::widgets::*;
use crate::ui::{NoticeTone, StudioApp};
use eframe::egui::{self, RichText, Rounding, Stroke};

fn contains_case_insensitive(haystack: &str, needle_lower: &str) -> bool {
    if needle_lower.is_empty() {
        return true;
    }
    if haystack.is_ascii() && needle_lower.is_ascii() {
        let nb = needle_lower.as_bytes();
        haystack
            .as_bytes()
            .windows(nb.len())
            .any(|w| w.eq_ignore_ascii_case(nb))
    } else {
        haystack.to_lowercase().contains(needle_lower)
    }
}

impl StudioApp {
    pub(crate) fn render_application(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let pal = ui_palette(ui);
        let enabled = self.is_enabled();
        let mut chosen_theme: Option<ThemeMode> = None;
        let mut auto_changed: Option<bool> = None;
        let mut chosen_language: Option<Language> = None;

        draw_card(
            ui,
            Some(tr!("Tùy chọn ứng dụng", "App preferences")),
            None,
            |ui| {
                // 0. Interface language (Tiếng Việt / English). The title always names both
                // languages so the switch stays findable whichever one is active.
                let cur_lang = i18n::current();
                setting_row(
                    ui,
                    38.0,
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        for lang in Language::ALL.into_iter().rev() {
                            let active = cur_lang == lang;
                            if chip_button(ui, lang.native_name(), active, true).clicked()
                                && !active
                            {
                                chosen_language = Some(lang);
                            }
                        }
                    },
                    |ui| {
                        let rem = ui.available_width().max(80.0);
                        ui.vertical(|ui| {
                            ui.set_max_width(rem);
                            ui.spacing_mut().item_spacing.y = 1.5;
                            ui.label(
                                RichText::new(tr!("Ngôn ngữ (Language)", "Language (Ngôn ngữ)"))
                                    .font(font_semibold(13.5))
                                    .color(pal.text_primary),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(tr!(
                                        "Ngôn ngữ hiển thị của giao diện và thông báo.",
                                        "Display language for the interface and notifications."
                                    ))
                                    .size(11.4)
                                    .color(pal.text_subtitle),
                                )
                                .wrap(),
                            );
                        });
                    },
                );

                draw_row_divider(ui);

                // 1. Theme selector (Light / Dark / System)
                let cur_theme = self.settings.data.theme;
                setting_row(
                    ui,
                    38.0,
                    |ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        for mode in [ThemeMode::System, ThemeMode::Dark, ThemeMode::Light] {
                            let active = cur_theme == mode;
                            if chip_button(ui, mode.label(), active, true).clicked() && !active {
                                chosen_theme = Some(mode);
                            }
                        }
                    },
                    |ui| {
                        let rem = ui.available_width().max(80.0);
                        ui.vertical(|ui| {
                        ui.set_max_width(rem);
                        ui.spacing_mut().item_spacing.y = 1.5;
                        ui.label(
                            RichText::new(tr!("Chế độ giao diện (Theme)", "Theme"))
                                .font(font_semibold(13.5))
                                .color(pal.text_primary),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(tr!(
                                    "Chọn giao diện Sáng, Tối hoặc tự động đồng bộ theo hệ điều hành (Alt+T).",
                                    "Choose Light, Dark or follow the system setting (Alt+T)."
                                ))
                                .size(11.4)
                                .color(pal.text_subtitle),
                            )
                            .wrap(),
                        );
                    });
                    },
                );

                draw_row_divider(ui);

                // 2. Auto-reconnect toggle
                let mut auto = self.settings.data.auto_connect;
                setting_row(
                    ui,
                    40.0,
                    |ui| {
                        if toggle_switch(ui, "sw_auto_connect", &mut auto, true) {
                            auto_changed = Some(auto);
                        }
                    },
                    |ui| {
                        let rem = ui.available_width().max(80.0);
                        ui.vertical(|ui| {
                        ui.set_max_width(rem);
                        ui.spacing_mut().item_spacing.y = 1.5;
                        ui.label(
                            RichText::new(tr!(
                                "Tự động kết nối lại khi đang mở ứng dụng",
                                "Auto-reconnect while the app is open"
                            ))
                                .font(font_semibold(13.5))
                                .color(pal.text_primary),
                        );
                        ui.add(
                            egui::Label::new(
                                RichText::new(tr!(
                                    "Tự động quét và kết nối lại theo chu kỳ tăng dần (8–60 giây) khi tai nghe lấy ra khỏi hộp. Đóng cửa sổ sẽ giải phóng kênh BLE ngay.",
                                    "Scans and reconnects with increasing intervals (8–60 seconds) when the earbuds leave the case. Closing the window releases the BLE channel immediately."
                                ))
                                .size(11.4)
                                .color(pal.text_subtitle),
                            )
                            .wrap(),
                        );
                    });
                    },
                );

                draw_row_divider(ui);

                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.label(
                        RichText::new(tr!("Phím tắt nhanh:", "Shortcuts:"))
                            .font(font_medium(12.0))
                            .color(pal.text_subtitle),
                    );
                    for badge in [
                        tr!("Alt + 1..6: Chuyển trang", "Alt + 1..6: Switch page"),
                        tr!(
                            "Alt + T: Đổi giao diện Sáng/Tối",
                            "Alt + T: Toggle Light/Dark theme"
                        ),
                        tr!("F5: Đọc lại tai nghe", "F5: Re-read earbuds"),
                        tr!(
                            "Enter / Esc: Xác nhận / Hủy hộp thoại",
                            "Enter / Esc: Confirm / cancel dialog"
                        ),
                    ] {
                        status_pill(
                            ui,
                            badge,
                            pal.card_subtle_bg,
                            pal.ctrl_border,
                            pal.text_subtitle,
                        );
                    }
                });
            },
        );

        if let Some(lang) = chosen_language {
            self.set_language(lang);
            self.set_notice(
                tr!(
                    "Đã chuyển ngôn ngữ sang Tiếng Việt.",
                    "Interface language switched to English."
                ),
                NoticeTone::Info,
            );
        }
        if let Some(mode) = chosen_theme {
            self.set_theme_mode(ctx, mode);
            self.set_notice(
                tr!(
                    "Đã áp dụng chế độ giao diện: {}.",
                    "Applied {} theme.",
                    mode.label()
                ),
                NoticeTone::Info,
            );
        }
        if let Some(auto) = auto_changed {
            self.settings.data.auto_connect = auto;
            self.save_settings();
        }

        ui.add_space(10.0);

        // Live BLE Diagnostic Log with full-width container, zero-alloc ASCII search, and MAC-redacted export
        let mut copy_logs = false;
        let mut clear_logs = false;
        let mut export_logs = false;
        let mut refresh_state = false;
        let mut probe_eq = false;

        draw_card(ui, None, None, |ui| {
            let is_compact = ui.available_width() < 660.0;
            let fw_raw = self.state.version.as_deref();
            let fw_badge = fw_raw
                .map(Self::format_fw_short)
                .unwrap_or_else(|| "FW —".to_string());
            let codec = self.state.codec.as_deref().unwrap_or("—");
            draw_card_header_with_right(
                ui,
                tr!("Nhật ký chẩn đoán Bluetooth LE", "Bluetooth LE diagnostic log"),
                Some(tr!(
                    "Lưu cục bộ trong phiên • Tự động ẩn địa chỉ MAC khi sao chép hoặc xuất tệp.",
                    "Kept locally for this session • MAC addresses hidden when copying or exporting."
                )),
                |ui| {
                    let pill = readout_tag(
                        ui,
                        &format!("{} · {}", fw_badge, codec),
                        pal.card_bg,
                        pal.card_border,
                        pal.text_subtitle,
                    );
                    if let Some(full_fw) = fw_raw {
                        pill.on_hover_text(format!("Firmware: {} · Codec: {}", full_fw, codec));
                    }
                },
            );

            setting_row(
                ui,
                32.0,
                |ui| {
                    if secondary_button(ui, tr!("Đọc lại trạng thái", "Refresh status"), enabled)
                        .clicked()
                    {
                        refresh_state = true;
                    }
                },
                |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = if is_compact { 5.0 } else { 6.0 };
                        let (filter_hint, filter_w) = if is_compact {
                            (tr!("Lọc nhật ký…", "Filter log…"), 118.0)
                        } else {
                            (
                                tr!(
                                    "Lọc nhật ký (VD: >>, <<, 0e01)…",
                                    "Filter log (e.g. >>, <<, 0e01)…"
                                ),
                                195.0,
                            )
                        };
                        styled_text_input(ui, &mut self.log_filter, filter_hint, filter_w);
                        let has_logs = !self.logs.is_empty();
                        if secondary_button(ui, tr!("Sao chép", "Copy"), has_logs).clicked() {
                            copy_logs = true;
                        }
                        if secondary_button(ui, tr!("Xóa màn hình", "Clear view"), has_logs)
                            .clicked()
                        {
                            clear_logs = true;
                        }
                        if secondary_button(ui, tr!("Xuất tệp…", "Export file…"), has_logs)
                            .clicked()
                        {
                            export_logs = true;
                        }
                    });
                },
            );

            ui.add_space(8.0);

            let filter_q = self.log_filter.trim().to_lowercase();
            let filtered: Vec<&str> = if filter_q.is_empty() {
                self.logs.iter().map(String::as_str).collect()
            } else {
                self.logs
                    .iter()
                    .map(String::as_str)
                    .filter(|line| contains_case_insensitive(line, &filter_q))
                    .collect()
            };

            egui::Frame::none()
                .fill(pal.input_bg)
                .stroke(Stroke::new(1.0_f32, pal.ctrl_border))
                .rounding(Rounding::same(RADIUS_CTRL))
                .inner_margin(egui::Margin::same(10.0))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let row_height = 16.5;
                    if self.logs.is_empty() {
                        ui.set_min_height(125.0);
                        ui.label(
                            RichText::new(tr!(
                                "Chưa có gói tin Bluetooth LE nào trong phiên này.",
                                "No Bluetooth LE packets in this session yet."
                            ))
                            .monospace()
                            .size(11.2)
                            .color(pal.text_muted),
                        );
                    } else if filtered.is_empty() {
                        ui.set_min_height(125.0);
                        ui.label(
                            RichText::new(tr!(
                                "Không có dòng nhật ký nào khớp bộ lọc.",
                                "No log lines match the filter."
                            ))
                            .size(11.2)
                            .color(pal.text_muted),
                        );
                    } else {
                        egui::ScrollArea::both()
                            .id_salt("ble_log_scroll")
                            .min_scrolled_height(130.0)
                            .max_height(165.0)
                            .stick_to_bottom(true)
                            .show_rows(ui, row_height, filtered.len(), |ui, row_range| {
                                ui.set_min_width(ui.available_width());
                                for idx in row_range {
                                    let line = filtered[idx];
                                    let col = if line.contains(" ! ") || line.contains(" ? ") {
                                        pal.danger_text
                                    } else if line.contains(" >> ") {
                                        pal.accent_strong
                                    } else {
                                        pal.text_subtitle
                                    };
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(line).monospace().size(11.0).color(col),
                                        )
                                        .wrap_mode(egui::TextWrapMode::Extend)
                                        .selectable(true),
                                    );
                                }
                            });
                    }
                });

            // Experimental, opt-in EQ readback probe (results land in the log above).
            ui.add_space(10.0);
            setting_row(
                ui,
                36.0,
                |ui| {
                    if action_button(ui, tr!("Thử đọc EQ", "Probe EQ"), enabled).clicked() {
                        probe_eq = true;
                    }
                },
                |ui| {
                    let rem = ui.available_width().max(80.0);
                    ui.vertical(|ui| {
                        ui.set_max_width(rem);
                        ui.spacing_mut().item_spacing.y = 1.5;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            ui.label(
                                RichText::new(tr!(
                                    "Đọc EQ từ tai nghe",
                                    "Read EQ from earbuds"
                                ))
                                .font(font_semibold(13.0))
                                .color(pal.text_primary),
                            );
                            status_pill(
                                ui,
                                tr!("Thử nghiệm", "Experimental"),
                                pal.warn_bg,
                                pal.warn_border,
                                pal.warn_text,
                            );
                        });
                        ui.add(
                            egui::Label::new(
                                RichText::new(tr!(
                                    "Gửi các lệnh đọc GAIA v3 Music Processing của Qualcomm; kết quả hex ghi vào nhật ký, EQ trong ứng dụng không đổi.",
                                    "Sends Qualcomm GAIA v3 Music Processing read commands; raw hex results go to the log, the app EQ is unchanged."
                                ))
                                .size(11.2)
                                .color(pal.text_subtitle),
                            )
                            .wrap(),
                        );
                    });
                },
            );
        });

        if probe_eq {
            self.ask_confirm(
                tr!(
                    "Thử đọc EQ (thử nghiệm): gửi tối đa 5 lệnh đọc GAIA v3 Music Processing (vendor 001D, feature 5) tới tai nghe. Ứng dụng EarFun không dùng các lệnh này cho TW600 nên firmware có thể không trả lời; mỗi lệnh chờ tối đa 2 giây, dừng ở lệnh đầu tiên không trả lời và không ngắt kết nối. Không ghi thiết lập nào. Tiếp tục?",
                    "Probe EQ (experimental): sends up to 5 Qualcomm GAIA v3 Music Processing read commands (vendor 001D, feature 5) to the earbuds. The EarFun app does not use these for TW600, so the firmware may not answer; each waits up to 2 seconds, the probe stops at the first unanswered one and does not disconnect. No settings are written. Continue?"
                ),
                |app| {
                    let core = app.backend.core.clone();
                    app.backend.spawn_task(async move {
                        core.probe_eq_readback().await.map(|_| ())
                    });
                },
            );
        }

        if copy_logs {
            let redacted = self
                .logs
                .iter()
                .map(|l| p::redact_sensitive_identifiers(l))
                .collect::<Vec<_>>()
                .join("\n");
            ctx.copy_text(redacted);
            self.set_notice(
                tr!(
                    "Đã sao chép nhật ký vào bộ nhớ tạm (đã ẩn địa chỉ MAC).",
                    "Log copied to clipboard (MAC addresses hidden)."
                ),
                NoticeTone::Success,
            );
        }
        if clear_logs {
            self.logs.clear();
            self.set_notice(
                tr!("Đã làm sạch khung hiển thị nhật ký.", "Log view cleared."),
                NoticeTone::Info,
            );
        }
        if export_logs {
            if let Some(path) = rfd::FileDialog::new()
                .set_title(tr!("Lưu nhật ký Bluetooth", "Save Bluetooth log"))
                .set_file_name("earfun-bluetooth.log")
                .save_file()
            {
                let mut redacted = self
                    .logs
                    .iter()
                    .map(|l| p::redact_sensitive_identifiers(l))
                    .collect::<Vec<_>>()
                    .join("\n");
                redacted.push('\n');
                match settings::write_atomic(&path, redacted.as_bytes()) {
                    Ok(()) => self.set_notice(
                        tr!(
                            "Đã xuất tệp nhật ký (đã ẩn địa chỉ MAC).",
                            "Log file exported (MAC addresses hidden)."
                        ),
                        NoticeTone::Success,
                    ),
                    Err(e) => self.show_notice(
                        tr!("Không ghi được nhật ký: {}", "Could not write log: {}", e),
                        true,
                    ),
                }
            }
        }
        if refresh_state {
            self.trigger_manual_query();
        }

        ui.add_space(10.0);

        let about_title = tr!(
            "Giới thiệu EarFun Studio {} (Rust)",
            "About EarFun Studio {} (Rust)",
            env!("CARGO_PKG_VERSION")
        );
        draw_card(
            ui,
            Some(&about_title),
            Some(tr!(
                "Ứng dụng điều khiển độc lập cho Windows & Ubuntu Linux (eframe/egui + btleplug).",
                "Standalone control app for Windows & Ubuntu Linux (eframe/egui + btleplug)."
            )),
            |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(tr!(
                            "Các tính năng đám mây, cập nhật firmware OTA, cài gói giọng nói mới và bài đo thính lực cá nhân hóa (Adaptive EQ / Auracast) không được giả lập trên máy tính để đảm bảo an toàn phần cứng; vui lòng dùng EarFun Audio chính hãng khi cần.",
                            "Cloud features, OTA firmware updates, new voice pack installs and personalized hearing tests (Adaptive EQ / Auracast) are not emulated on desktop to keep the hardware safe; use the official EarFun Audio app when needed."
                        ))
                        .size(11.6)
                        .color(pal.text_subtitle),
                    )
                    .wrap(),
                );
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if secondary_button(ui, tr!("Mã nguồn trên GitHub", "Source on GitHub"), true)
                        .clicked()
                    {
                        if let Err(e) =
                            audio::open_url_or_path("https://github.com/lnb2x/earfun-studio")
                        {
                            self.show_notice(e, true);
                        }
                    }
                    if secondary_button(ui, tr!("Thoát ứng dụng", "Quit app"), true).clicked()
                    {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            },
        );
    }
}
