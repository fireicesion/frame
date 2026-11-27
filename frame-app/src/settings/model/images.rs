#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::settings) struct ImageEncodingOptionDefinition {
    pub(in crate::settings) id: &'static str,
    pub(in crate::settings) label: &'static str,
    pub(in crate::settings) caption: &'static str,
}

pub(in crate::settings) const IMAGE_JPEG_HUFFMAN_OPTIONS: [ImageEncodingOptionDefinition; 2] = [
    ImageEncodingOptionDefinition {
        id: "optimal",
        label: "已优化",
        caption: "文件更小，编码更慢",
    },
    ImageEncodingOptionDefinition {
        id: "default",
        label: "默认",
        caption: "快速标准表",
    },
];

pub(in crate::settings) const IMAGE_WEBP_PRESET_OPTIONS: [ImageEncodingOptionDefinition; 6] = [
    ImageEncodingOptionDefinition {
        id: "default",
        label: "默认",
        caption: "均衡编码器默认",
    },
    ImageEncodingOptionDefinition {
        id: "picture",
        label: "Picture",
        caption: "人像和室内拍摄",
    },
    ImageEncodingOptionDefinition {
        id: "photo",
        label: "Photo",
        caption: "自然户外图像",
    },
    ImageEncodingOptionDefinition {
        id: "drawing",
        label: "绘制中",
        caption: "线条和高对比度",
    },
    ImageEncodingOptionDefinition {
        id: "icon",
        label: "Icon",
        caption: "小型彩色图形",
    },
    ImageEncodingOptionDefinition {
        id: "text",
        label: "文本",
        caption: "类文字图像",
    },
];

pub(in crate::settings) const IMAGE_PNG_PREDICTION_OPTIONS: [ImageEncodingOptionDefinition; 6] = [
    ImageEncodingOptionDefinition {
        id: "paeth",
        label: "Paeth",
        caption: "PNG 默认",
    },
    ImageEncodingOptionDefinition {
        id: "mixed",
        label: "Mixed",
        caption: "自适应预测",
    },
    ImageEncodingOptionDefinition {
        id: "sub",
        label: "Sub",
        caption: "水平预测器",
    },
    ImageEncodingOptionDefinition {
        id: "up",
        label: "Up",
        caption: "垂直预测器",
    },
    ImageEncodingOptionDefinition {
        id: "avg",
        label: "Average",
        caption: "平均值预测器",
    },
    ImageEncodingOptionDefinition {
        id: "none",
        label: "无",
        caption: "无预测",
    },
];

pub(in crate::settings) const IMAGE_TIFF_COMPRESSION_OPTIONS: [ImageEncodingOptionDefinition; 4] = [
    ImageEncodingOptionDefinition {
        id: "packbits",
        label: "PackBits",
        caption: "快速无损默认",
    },
    ImageEncodingOptionDefinition {
        id: "lzw",
        label: "LZW",
        caption: "广泛的无损支持",
    },
    ImageEncodingOptionDefinition {
        id: "deflate",
        label: "Deflate",
        caption: "更小的无损输出",
    },
    ImageEncodingOptionDefinition {
        id: "raw",
        label: "Raw",
        caption: "未压缩像素",
    },
];
