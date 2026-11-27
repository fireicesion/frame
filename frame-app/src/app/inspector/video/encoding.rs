use crate::app::components::frame_checkbox_row;
use crate::app::components::{
    FrameOption, frame_field, frame_option_field, frame_select_field, frame_text_button,
};
use crate::app::input::{FrameTextInputKind, FrameTextInputSpec, frame_text_input};
use crate::app::inspector::panel::settings_field;
use crate::app::inspector::shared::settings_field_label;
use crate::app::inspector::video::quality::{SettingsVideoRangeTarget, settings_video_range_field};
use crate::app::primitives::ButtonVariant;
use crate::app::root::FrameRoot;
use crate::capabilities::{HardwareCapabilities, HardwareEncoder};
use crate::settings::{
    ConversionConfig, apply_hw_decode, apply_nvenc_spatial_aq, apply_nvenc_temporal_aq,
    apply_pixel_format, apply_video_bitrate_mode, apply_video_encoder_choice, apply_video_preset,
    apply_videotoolbox_allow_sw, is_hardware_video_codec, video_codec_options,
    video_pixel_format_options, video_preset_options,
};
use crate::theme;
use frame_core::capabilities::AvailableEncoders;
use gpui::prelude::*;
use gpui::{ClickEvent, Context, FocusHandle, Window, div};

#[expect(
    clippy::too_many_arguments,
    reason = "The encoder section renders configuration, compiled/runtime availability and the shared GPUI context together."
)]
pub(super) fn settings_video_encoder_section(
    config: &ConversionConfig,
    settings_disabled: bool,
    available_encoders: &AvailableEncoders,
    hardware_capabilities: &HardwareCapabilities,
    capabilities_loading: bool,
    palette: &'static theme::ThemePalette,
    window: &mut Window,
    cx: &mut Context<FrameRoot>,
) -> gpui::Div {
    let mut list = Vec::new();
    for option in video_codec_options(
        config,
        available_encoders,
        hardware_capabilities,
        settings_disabled,
    ) {
        let codec = option.codec;
        let fallback = option.allow_software_fallback;
        let videotoolbox =
            HardwareEncoder::from_name(codec).is_some_and(HardwareEncoder::videotoolbox);
        let enabled = !option.is_disabled;
        let reason = if capabilities_loading && HardwareEncoder::from_name(codec).is_some() {
            Some("正在检查…")
        } else {
            option.disabled_reason.map(compact_encoder_reason)
        };
        let caption = if videotoolbox {
            reason.unwrap_or("").to_string()
        } else {
            reason.unwrap_or(option.label).to_string()
        };
        list.push(FrameOption::with_caption(
            format!(
                "video-codec-{codec}{}",
                if fallback { "-software-fallback" } else { "" }
            ),
            if fallback {
                format!("{codec} (software fallback)")
            } else if videotoolbox {
                format!("{codec} (hardware only)")
            } else {
                codec.to_string()
            },
            caption,
            option.is_selected,
            enabled,
            move |root, _window, cx| {
                cx.stop_propagation();
                if !enabled {
                    return;
                }
                if root.update_selected_config(|config| {
                    apply_video_encoder_choice(config, codec, fallback)
                }) {
                    cx.notify();
                }
            },
        ));
    }
    let list = frame_select_field(
        "video-encoder-select",
        "视频编码器",
        list,
        palette,
        window,
        cx,
    );

    let rescan_enabled = !settings_disabled && !capabilities_loading;
    let rescan = frame_text_button(
        "video-encoder-rescan",
        if capabilities_loading {
            "正在检查…"
        } else {
            "重新检查"
        },
        ButtonVariant::Ghost,
        false,
        rescan_enabled,
        palette,
        window,
        cx,
    )
    .w(theme::ui_rem(104.0))
    .flex_shrink_0()
    .on_click(cx.listener(move |root, _: &ClickEvent, _window, cx| {
        if rescan_enabled {
            root.rescan_runtime_capabilities(cx);
        }
    }));
    frame_field()
        .min_w_0()
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .child(settings_field_label("视频编码器", palette))
                .child(rescan),
        )
        .child(list)
}

fn compact_encoder_reason(reason: &'static str) -> &'static str {
    match reason {
        "尚未检查编码器可用性" => "未检查",
        "编码器无法启动" => "无法启动",
        "编码器检查超时" => "检查超时",
        "编码器检查已取消" => "检查已取消",
        "编码器检查无法启动" => "检查无法启动",
        "编码器检查未完成" => "检查未完成",
        "Previous encoder check is still stopping" => "上一个检查正在停止",
        "无法读取编码器列表" => "编码器列表不可用",
        "Encoder is not included in this FFmpeg" => "Not included in FFmpeg",
        _ => reason,
    }
}

pub(super) fn settings_video_pixel_format_section(
    config: &ConversionConfig,
    settings_disabled: bool,
    palette: &'static theme::ThemePalette,
    window: &mut Window,
    cx: &mut Context<FrameRoot>,
) -> gpui::Div {
    let mut list = Vec::new();
    for option in video_pixel_format_options(config) {
        let pixel_format = option.id;
        let enabled = !settings_disabled && !option.is_disabled;
        list.push(FrameOption::with_caption(
            format!("video-pixel-format-{pixel_format}"),
            option.label,
            option.caption,
            option.is_selected,
            enabled,
            move |root, _window, cx| {
                cx.stop_propagation();
                if !enabled {
                    return;
                }
                if root.update_selected_config(|config| apply_pixel_format(config, pixel_format)) {
                    cx.notify();
                }
            },
        ));
    }
    let list = frame_option_field(
        "video-pixel-format-select",
        "像素格式",
        list,
        palette,
        window,
        cx,
    );

    settings_field("像素格式", palette).child(list)
}

pub(super) fn settings_video_preset_section(
    config: &ConversionConfig,
    settings_disabled: bool,
    palette: &'static theme::ThemePalette,
    window: &mut Window,
    cx: &mut Context<FrameRoot>,
) -> gpui::Div {
    let mut list = Vec::new();
    for option in video_preset_options(config, settings_disabled) {
        let preset = option.preset;
        let enabled = !option.is_disabled;
        list.push(FrameOption::with_caption(
            format!("video-preset-{preset}"),
            option.label,
            option.caption,
            option.is_selected,
            enabled,
            move |root, _window, cx| {
                cx.stop_propagation();
                if !enabled {
                    return;
                }
                if root.update_selected_config(|config| apply_video_preset(config, preset)) {
                    cx.notify();
                }
            },
        ));
    }
    let list = frame_option_field(
        "video-preset-select",
        "编码速度",
        list,
        palette,
        window,
        cx,
    );

    settings_field(
        if config.video_codec == "libsvtav1" {
            "AV1 预设"
        } else {
            "编码速度"
        },
        palette,
    )
    .child(list)
}

pub(super) fn settings_video_quality_section(
    config: &ConversionConfig,
    settings_disabled: bool,
    video_bitrate_focus: Option<&FocusHandle>,
    palette: &'static theme::ThemePalette,
    window: &mut Window,
    cx: &mut Context<FrameRoot>,
) -> gpui::Div {
    let mut section = settings_field("质量控制", palette);
    if config.video_codec != "mpeg2video" {
        section = section.child(settings_video_bitrate_mode_grid(
            config,
            settings_disabled,
            palette,
            window,
            cx,
        ));
    }

    if config.video_bitrate_mode == "crf" && config.video_codec != "mpeg2video" {
        let is_hardware = is_hardware_video_codec(&config.video_codec);
        section = section.child(settings_video_range_field(
            if is_hardware {
                "编码质量"
            } else {
                "质量因子"
            },
            if is_hardware {
                format!("Q {}", config.quality)
            } else {
                format!("CRF {}", config.crf)
            },
            if is_hardware {
                config.quality
            } else {
                u32::from(config.crf)
            },
            u32::from(is_hardware),
            if is_hardware { 100 } else { 51 },
            if is_hardware {
                "低质量"
            } else {
                "最佳质量"
            },
            if is_hardware {
                "最佳质量"
            } else {
                "最小"
            },
            if is_hardware {
                SettingsVideoRangeTarget::Quality
            } else {
                SettingsVideoRangeTarget::Crf
            },
            settings_disabled,
            palette,
            window,
            cx,
        ));
    } else {
        section = section.child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .pt(theme::ui_rem(4.0))
                .child(settings_field_label("目标比特率 (kbps)", palette))
                .child(frame_text_input(
                    FrameTextInputSpec {
                        id: "settings-video-bitrate-field",
                        value: &config.video_bitrate,
                        placeholder: "5000",
                        disabled: settings_disabled,
                        focus: video_bitrate_focus,
                        kind: FrameTextInputKind::VideoBitrate,
                    },
                    palette,
                    window,
                    cx,
                )),
        );
    }

    section
}

pub(super) fn settings_video_bitrate_mode_grid(
    config: &ConversionConfig,
    disabled: bool,
    palette: &'static theme::ThemePalette,
    window: &mut Window,
    cx: &mut Context<FrameRoot>,
) -> gpui::Div {
    let mut grid = Vec::new();
    for (mode, label) in [("crf", "恒定质量"), ("bitrate", "目标比特率")] {
        grid.push(FrameOption::new(
            format!("video-bitrate-mode-{mode}"),
            label,
            config.video_bitrate_mode == mode,
            !disabled,
            move |root, _window, cx| {
                cx.stop_propagation();
                if disabled {
                    return;
                }
                if root.update_selected_config(|config| apply_video_bitrate_mode(config, mode)) {
                    cx.notify();
                }
            },
        ));
    }
    frame_option_field(
        "video-bitrate-mode-select",
        "质量控制",
        grid,
        palette,
        window,
        cx,
    )
}

pub(super) fn settings_video_nvenc_section(
    config: &ConversionConfig,
    disabled: bool,
    palette: &'static theme::ThemePalette,
    window: &mut Window,
    cx: &mut Context<FrameRoot>,
) -> gpui::Div {
    settings_field("NVENC 选项", palette)
        .child(settings_video_checkbox_row(
            "video-nvenc-spatial-aq",
            "空间 AQ",
            "提升复杂场景的细节",
            config.nvenc_spatial_aq,
            disabled,
            palette,
            window,
            cx,
            move |root, _event, _window, cx| {
                if disabled {
                    return;
                }
                if root.update_selected_config(|config| {
                    apply_nvenc_spatial_aq(config, !config.nvenc_spatial_aq)
                }) {
                    cx.notify();
                }
            },
        ))
        .child(settings_video_checkbox_row(
            "video-nvenc-temporal-aq",
            "时间 AQ",
            "稳定帧间质量",
            config.nvenc_temporal_aq,
            disabled,
            palette,
            window,
            cx,
            move |root, _event, _window, cx| {
                if disabled {
                    return;
                }
                if root.update_selected_config(|config| {
                    apply_nvenc_temporal_aq(config, !config.nvenc_temporal_aq)
                }) {
                    cx.notify();
                }
            },
        ))
}

pub(super) fn settings_video_videotoolbox_section(
    config: &ConversionConfig,
    disabled: bool,
    palette: &'static theme::ThemePalette,
    window: &mut Window,
    cx: &mut Context<FrameRoot>,
) -> gpui::Div {
    settings_field("VideoToolbox 选项", palette).child(settings_video_checkbox_row(
        "video-videotoolbox-allow-sw",
        "允许软件回退",
        "硬件失败时回退到 CPU 编码",
        config.videotoolbox_allow_sw,
        disabled,
        palette,
        window,
        cx,
        move |root, _event, _window, cx| {
            if disabled {
                return;
            }
            if root.update_selected_config(|config| {
                apply_videotoolbox_allow_sw(config, !config.videotoolbox_allow_sw)
            }) {
                cx.notify();
            }
        },
    ))
}

pub(super) fn settings_video_hw_section(
    config: &ConversionConfig,
    disabled: bool,
    palette: &'static theme::ThemePalette,
    window: &mut Window,
    cx: &mut Context<FrameRoot>,
) -> gpui::Div {
    settings_field("硬件加速", palette).child(settings_video_checkbox_row(
        "video-hw-decode",
        "硬件解码",
        "使用 GPU 解码输入视频（更快）",
        config.hw_decode,
        disabled,
        palette,
        window,
        cx,
        move |root, _event, _window, cx| {
            if disabled {
                return;
            }
            if root.update_selected_config(|config| apply_hw_decode(config, !config.hw_decode)) {
                cx.notify();
            }
        },
    ))
}

#[expect(
    clippy::too_many_arguments,
    reason = "Video checkbox rows keep semantics, state, palette, root context, and action explicit."
)]
pub(super) fn settings_video_checkbox_row(
    id: &'static str,
    label: &'static str,
    hint: &'static str,
    checked: bool,
    disabled: bool,
    palette: &'static theme::ThemePalette,
    window: &mut Window,
    cx: &mut Context<FrameRoot>,
    action: impl Fn(&mut FrameRoot, &ClickEvent, &mut Window, &mut Context<FrameRoot>) + 'static,
) -> gpui::Stateful<gpui::Div> {
    frame_checkbox_row(
        id, label, hint, checked, disabled, palette, window, cx, action,
    )
}

pub(super) fn resolution_label(resolution: &str) -> &'static str {
    match resolution {
        "custom" => "自定义",
        "1080p" => "1080p",
        "720p" => "720p",
        "480p" => "480p",
        _ => "原始",
    }
}

pub(super) fn scaling_algorithm_label(algorithm: &str) -> &'static str {
    match algorithm {
        "lanczos" => "Lanczos",
        "bilinear" => "Bilinear",
        "nearest" => "Nearest",
        _ => "Bicubic",
    }
}

pub(super) fn fps_label(fps: &str) -> String {
    if fps == "original" {
        "与源相同".to_string()
    } else {
        format!("{fps} fps")
    }
}

pub(super) fn gif_dither_label(dither: &str) -> &'static str {
    match dither {
        "floyd_steinberg" => "Floyd-Steinberg",
        "bayer" => "Bayer",
        "none" => "无",
        _ => "Sierra2_4a",
    }
}
