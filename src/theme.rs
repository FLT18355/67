// 调色盘喵~ 每一格都是从 Catppuccin 里偷来的糖
use ratatui::style::Color;

#[derive(Clone, Copy)]
pub struct Theme {
    pub name: &'static str,
    pub base: Color,
    pub mantle: Color,
    pub crust: Color,
    pub surface0: Color,
    pub surface1: Color,
    pub surface2: Color,
    pub text: Color,
    pub subtext: Color,
    pub overlay: Color,
    pub accent: Color,
    pub accent2: Color,
    pub green: Color,
    pub yellow: Color,
    pub red: Color,
    pub blue: Color,
    pub teal: Color,
    pub peach: Color,
}

const fn rgb(hex: u32) -> Color {
    Color::Rgb(((hex >> 16) & 0xff) as u8, ((hex >> 8) & 0xff) as u8, (hex & 0xff) as u8)
}

pub const THEMES: [Theme; 5] = [
    Theme {
        name: "摩卡",
        base: rgb(0x1e1e2e), mantle: rgb(0x181825), crust: rgb(0x11111b),
        surface0: rgb(0x313244), surface1: rgb(0x45475a), surface2: rgb(0x585b70),
        text: rgb(0xcdd6f4), subtext: rgb(0xa6adc8), overlay: rgb(0x6c7086),
        accent: rgb(0xcba6f7), accent2: rgb(0xf5c2e7), green: rgb(0xa6e3a1),
        yellow: rgb(0xf9e2af), red: rgb(0xf38ba8), blue: rgb(0x89b4fa),
        teal: rgb(0x94e2d5), peach: rgb(0xfab387),
    },
    Theme {
        name: "玛奇朵",
        base: rgb(0x24273a), mantle: rgb(0x1e2030), crust: rgb(0x181926),
        surface0: rgb(0x363a4f), surface1: rgb(0x494d64), surface2: rgb(0x5b6078),
        text: rgb(0xcad3f5), subtext: rgb(0xa5adcb), overlay: rgb(0x6e738d),
        accent: rgb(0xc6a0f6), accent2: rgb(0xf5bde6), green: rgb(0xa6da95),
        yellow: rgb(0xeed49f), red: rgb(0xed8796), blue: rgb(0x8aadf4),
        teal: rgb(0x8bd5ca), peach: rgb(0xf5a97f),
    },
    Theme {
        name: "法式烘焙",
        base: rgb(0x303446), mantle: rgb(0x292c3c), crust: rgb(0x232634),
        surface0: rgb(0x414559), surface1: rgb(0x51576d), surface2: rgb(0x626880),
        text: rgb(0xc6d0f5), subtext: rgb(0xb5bfe2), overlay: rgb(0x838ba7),
        accent: rgb(0xca9ee6), accent2: rgb(0xf4b8e4), green: rgb(0xa6d189),
        yellow: rgb(0xe5c890), red: rgb(0xe78284), blue: rgb(0x8caaee),
        teal: rgb(0x81c8be), peach: rgb(0xef9f76),
    },
    Theme {
        name: "拿铁",
        base: rgb(0xeff1f5), mantle: rgb(0xe6e9ef), crust: rgb(0xdce0e8),
        surface0: rgb(0xccd0da), surface1: rgb(0xbcc0cc), surface2: rgb(0xacb0be),
        text: rgb(0x4c4f69), subtext: rgb(0x5c5f77), overlay: rgb(0x6c6f85),
        accent: rgb(0x8839ef), accent2: rgb(0xea76cb), green: rgb(0x40a02b),
        yellow: rgb(0xdf8e1d), red: rgb(0xd20f39), blue: rgb(0x1e66f5),
        teal: rgb(0x179299), peach: rgb(0xfe640b),
    },
    Theme {
        name: "紫糖",
        base: rgb(0x1b1426), mantle: rgb(0x150f1f), crust: rgb(0x100b18),
        surface0: rgb(0x2c2140), surface1: rgb(0x3b2d55), surface2: rgb(0x52406f),
        text: rgb(0xe9ddff), subtext: rgb(0xb9a8d8), overlay: rgb(0x7f6a9f),
        accent: rgb(0xd4a5ff), accent2: rgb(0xffadd2), green: rgb(0x9ee6a2),
        yellow: rgb(0xf2d78f), red: rgb(0xff8fa3), blue: rgb(0x8fb8ff),
        teal: rgb(0x8fe6dc), peach: rgb(0xffb59a),
    },
];

pub fn theme(index: usize) -> Theme {
    THEMES[index % THEMES.len()]
}
