use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ProcessingMode {
    #[default]
    Reencode,
    Copy,
}

impl ProcessingMode {
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Reencode => "reencode",
            Self::Copy => "copy",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Reencode => "重新编码",
            Self::Copy => "剪切 / 流复制",
        }
    }

    #[must_use]
    pub const fn hint(self) -> &'static str {
        match self {
            Self::Reencode => {
                "解码并编码媒体，以便使用全部滤镜和编解码器设置。"
            }
            Self::Copy => {
                "快速剪切/封装，无需重新编码。剪切精度取决于关键帧。"
            }
        }
    }
}
