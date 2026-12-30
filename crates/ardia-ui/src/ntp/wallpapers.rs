use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use gpui::{
    AnyElement, Hsla, InteractiveElement, IntoElement, ParentElement, Styled, div,
    linear_color_stop, linear_gradient, rgb, rgba,
};
use serde::{Deserialize, Serialize};

use crate::scale::px;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WallpaperCategory {
    AbstractGlass,
    Landscapes,
    SpaceCosmos,
    Architecture,
    EditorialCalm,
}

impl WallpaperCategory {
    pub const ALL: [Self; 5] = [
        Self::AbstractGlass,
        Self::Landscapes,
        Self::SpaceCosmos,
        Self::Architecture,
        Self::EditorialCalm,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::AbstractGlass => "abstract",
            Self::Landscapes => "landscapes",
            Self::SpaceCosmos => "space",
            Self::Architecture => "architecture",
            Self::EditorialCalm => "editorial",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::AbstractGlass => "Abstract",
            Self::Landscapes => "Landscapes",
            Self::SpaceCosmos => "Space",
            Self::Architecture => "Architecture",
            Self::EditorialCalm => "Editorial",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motif {
    Planes,
    Horizon,
    Rings,
    Arch,
    Aurora,
    Grid,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wallpaper {
    pub id: &'static str,
    pub name: &'static str,
    pub category: WallpaperCategory,
    pub dark_ink: bool,
    pub angle: f32,
    pub top: u32,
    pub bottom: u32,
    pub orb_a: u32,
    pub orb_b: u32,
    pub accent: u32,
    pub motif: Motif,
}

pub const WALLPAPERS: [Wallpaper; 50] = [
    Wallpaper {
        id: "ag-obsidian-prism",
        name: "Obsidian Prism",
        category: WallpaperCategory::AbstractGlass,
        dark_ink: false,
        angle: 145.0,
        top: 0x0B1019,
        bottom: 0x162238,
        orb_a: 0x4F8CFF,
        orb_b: 0x9B8CFF,
        accent: 0x6AA8FF,
        motif: Motif::Planes,
    },
    Wallpaper {
        id: "ag-cobalt-veil",
        name: "Cobalt Veil",
        category: WallpaperCategory::AbstractGlass,
        dark_ink: false,
        angle: 160.0,
        top: 0x081326,
        bottom: 0x12325C,
        orb_a: 0x2563EB,
        orb_b: 0x38BDF8,
        accent: 0x60A5FA,
        motif: Motif::Aurora,
    },
    Wallpaper {
        id: "ag-violet-refraction",
        name: "Violet Refraction",
        category: WallpaperCategory::AbstractGlass,
        dark_ink: false,
        angle: 135.0,
        top: 0x140E24,
        bottom: 0x2B1D4A,
        orb_a: 0x8B5CF6,
        orb_b: 0xEC4899,
        accent: 0xA78BFA,
        motif: Motif::Rings,
    },
    Wallpaper {
        id: "ag-glacial-lens",
        name: "Glacial Lens",
        category: WallpaperCategory::AbstractGlass,
        dark_ink: true,
        angle: 150.0,
        top: 0xEEF4FB,
        bottom: 0xCFDFF2,
        orb_a: 0x60A5FA,
        orb_b: 0xA5B4FC,
        accent: 0x3B82F6,
        motif: Motif::Planes,
    },
    Wallpaper {
        id: "ag-emerald-frost",
        name: "Emerald Frost",
        category: WallpaperCategory::AbstractGlass,
        dark_ink: false,
        angle: 140.0,
        top: 0x061918,
        bottom: 0x0F3B36,
        orb_a: 0x10B981,
        orb_b: 0x2DD4BF,
        accent: 0x34D399,
        motif: Motif::Aurora,
    },
    Wallpaper {
        id: "ag-rose-quartz",
        name: "Rose Quartz",
        category: WallpaperCategory::AbstractGlass,
        dark_ink: true,
        angle: 155.0,
        top: 0xFDF2F5,
        bottom: 0xF3D7E2,
        orb_a: 0xF472B6,
        orb_b: 0xC084FC,
        accent: 0xEC4899,
        motif: Motif::Rings,
    },
    Wallpaper {
        id: "ag-amber-glass",
        name: "Amber Glass",
        category: WallpaperCategory::AbstractGlass,
        dark_ink: false,
        angle: 130.0,
        top: 0x1E1208,
        bottom: 0x3E2311,
        orb_a: 0xF59E0B,
        orb_b: 0xF97316,
        accent: 0xFBBF24,
        motif: Motif::Planes,
    },
    Wallpaper {
        id: "ag-cyan-caustic",
        name: "Cyan Caustic",
        category: WallpaperCategory::AbstractGlass,
        dark_ink: false,
        angle: 170.0,
        top: 0x061821,
        bottom: 0x0D3647,
        orb_a: 0x06B6D4,
        orb_b: 0x6366F1,
        accent: 0x22D3EE,
        motif: Motif::Aurora,
    },
    Wallpaper {
        id: "ag-pearl-mist",
        name: "Pearl Mist",
        category: WallpaperCategory::AbstractGlass,
        dark_ink: true,
        angle: 165.0,
        top: 0xF5F6FA,
        bottom: 0xE2E6F0,
        orb_a: 0x94A3B8,
        orb_b: 0x818CF8,
        accent: 0x6366F1,
        motif: Motif::Rings,
    },
    Wallpaper {
        id: "ag-crimson-silk",
        name: "Crimson Silk",
        category: WallpaperCategory::AbstractGlass,
        dark_ink: false,
        angle: 148.0,
        top: 0x1F0B14,
        bottom: 0x421426,
        orb_a: 0xE11D48,
        orb_b: 0xFB7185,
        accent: 0xF43F5E,
        motif: Motif::Planes,
    },
    Wallpaper {
        id: "ls-alpine-dusk",
        name: "Alpine Dusk",
        category: WallpaperCategory::Landscapes,
        dark_ink: false,
        angle: 180.0,
        top: 0x14223B,
        bottom: 0x465B75,
        orb_a: 0xFB923C,
        orb_b: 0x60A5FA,
        accent: 0x93C5FD,
        motif: Motif::Horizon,
    },
    Wallpaper {
        id: "ls-nordic-fjord",
        name: "Nordic Fjord",
        category: WallpaperCategory::Landscapes,
        dark_ink: false,
        angle: 180.0,
        top: 0x0F2630,
        bottom: 0x285360,
        orb_a: 0x5EEAD4,
        orb_b: 0x94A3B8,
        accent: 0x2DD4BF,
        motif: Motif::Horizon,
    },
    Wallpaper {
        id: "ls-desert-dune",
        name: "Desert Dune",
        category: WallpaperCategory::Landscapes,
        dark_ink: true,
        angle: 175.0,
        top: 0xF6E6D4,
        bottom: 0xD9A97E,
        orb_a: 0xF59E0B,
        orb_b: 0xE07A5F,
        accent: 0xC26A3D,
        motif: Motif::Horizon,
    },
    Wallpaper {
        id: "ls-misty-pine",
        name: "Misty Pine",
        category: WallpaperCategory::Landscapes,
        dark_ink: false,
        angle: 180.0,
        top: 0x10221C,
        bottom: 0x2D4F41,
        orb_a: 0x6EE7B7,
        orb_b: 0xA7F3D0,
        accent: 0x34D399,
        motif: Motif::Horizon,
    },
    Wallpaper {
        id: "ls-pacific-fog",
        name: "Pacific Fog",
        category: WallpaperCategory::Landscapes,
        dark_ink: true,
        angle: 180.0,
        top: 0xE6EEF4,
        bottom: 0xB3C7D6,
        orb_a: 0x7DD3FC,
        orb_b: 0x94A3B8,
        accent: 0x3B82F6,
        motif: Motif::Horizon,
    },
    Wallpaper {
        id: "ls-sahara-amber",
        name: "Sahara Amber",
        category: WallpaperCategory::Landscapes,
        dark_ink: false,
        angle: 165.0,
        top: 0x2D160B,
        bottom: 0x7C3F1E,
        orb_a: 0xFBBF24,
        orb_b: 0xEA580C,
        accent: 0xF59E0B,
        motif: Motif::Horizon,
    },
    Wallpaper {
        id: "ls-kyoto-bamboo",
        name: "Kyoto Bamboo",
        category: WallpaperCategory::Landscapes,
        dark_ink: false,
        angle: 180.0,
        top: 0x122618,
        bottom: 0x345A3B,
        orb_a: 0x86EFAC,
        orb_b: 0x4ADE80,
        accent: 0x22C55E,
        motif: Motif::Aurora,
    },
    Wallpaper {
        id: "ls-arctic-morning",
        name: "Arctic Morning",
        category: WallpaperCategory::Landscapes,
        dark_ink: true,
        angle: 180.0,
        top: 0xF0F6FC,
        bottom: 0xC6D8EB,
        orb_a: 0x93C5FD,
        orb_b: 0xE2E8F0,
        accent: 0x3B82F6,
        motif: Motif::Horizon,
    },
    Wallpaper {
        id: "ls-canyon-glow",
        name: "Canyon Glow",
        category: WallpaperCategory::Landscapes,
        dark_ink: false,
        angle: 170.0,
        top: 0x26121A,
        bottom: 0x6E2E35,
        orb_a: 0xFB7185,
        orb_b: 0xFDBA74,
        accent: 0xF97316,
        motif: Motif::Horizon,
    },
    Wallpaper {
        id: "ls-emerald-coast",
        name: "Emerald Coast",
        category: WallpaperCategory::Landscapes,
        dark_ink: false,
        angle: 175.0,
        top: 0x0A252C,
        bottom: 0x1B5E63,
        orb_a: 0x2DD4BF,
        orb_b: 0x38BDF8,
        accent: 0x14B8A6,
        motif: Motif::Horizon,
    },
    Wallpaper {
        id: "sp-deep-nebula",
        name: "Deep Nebula",
        category: WallpaperCategory::SpaceCosmos,
        dark_ink: false,
        angle: 145.0,
        top: 0x050711,
        bottom: 0x14132E,
        orb_a: 0x7C3AED,
        orb_b: 0x2563EB,
        accent: 0x818CF8,
        motif: Motif::Aurora,
    },
    Wallpaper {
        id: "sp-lunar-eclipse",
        name: "Lunar Eclipse",
        category: WallpaperCategory::SpaceCosmos,
        dark_ink: false,
        angle: 180.0,
        top: 0x07090D,
        bottom: 0x161B24,
        orb_a: 0xCBD5E1,
        orb_b: 0x475569,
        accent: 0xE2E8F0,
        motif: Motif::Rings,
    },
    Wallpaper {
        id: "sp-europa-ice",
        name: "Europa Ice",
        category: WallpaperCategory::SpaceCosmos,
        dark_ink: false,
        angle: 155.0,
        top: 0x07131E,
        bottom: 0x162F48,
        orb_a: 0x38BDF8,
        orb_b: 0xA5F3FC,
        accent: 0x7DD3FC,
        motif: Motif::Rings,
    },
    Wallpaper {
        id: "sp-solar-flare",
        name: "Solar Flare",
        category: WallpaperCategory::SpaceCosmos,
        dark_ink: false,
        angle: 135.0,
        top: 0x120804,
        bottom: 0x33140A,
        orb_a: 0xF97316,
        orb_b: 0xEF4444,
        accent: 0xFB923C,
        motif: Motif::Rings,
    },
    Wallpaper {
        id: "sp-andromeda-mist",
        name: "Andromeda Mist",
        category: WallpaperCategory::SpaceCosmos,
        dark_ink: false,
        angle: 150.0,
        top: 0x090A17,
        bottom: 0x211A3F,
        orb_a: 0xC084FC,
        orb_b: 0x60A5FA,
        accent: 0xA78BFA,
        motif: Motif::Aurora,
    },
    Wallpaper {
        id: "sp-event-horizon",
        name: "Event Horizon",
        category: WallpaperCategory::SpaceCosmos,
        dark_ink: false,
        angle: 180.0,
        top: 0x040507,
        bottom: 0x12151C,
        orb_a: 0xF59E0B,
        orb_b: 0x3B82F6,
        accent: 0xFBBF24,
        motif: Motif::Rings,
    },
    Wallpaper {
        id: "sp-aurora-borealis",
        name: "Aurora Borealis",
        category: WallpaperCategory::SpaceCosmos,
        dark_ink: false,
        angle: 165.0,
        top: 0x041016,
        bottom: 0x0E2A2D,
        orb_a: 0x22C55E,
        orb_b: 0x06B6D4,
        accent: 0x4ADE80,
        motif: Motif::Aurora,
    },
    Wallpaper {
        id: "sp-titan-haze",
        name: "Titan Haze",
        category: WallpaperCategory::SpaceCosmos,
        dark_ink: false,
        angle: 160.0,
        top: 0x1A1308,
        bottom: 0x3D2D12,
        orb_a: 0xEAB308,
        orb_b: 0xCA8A04,
        accent: 0xFACC15,
        motif: Motif::Horizon,
    },
    Wallpaper {
        id: "sp-pulsar-violet",
        name: "Pulsar Violet",
        category: WallpaperCategory::SpaceCosmos,
        dark_ink: false,
        angle: 140.0,
        top: 0x0B0617,
        bottom: 0x241247,
        orb_a: 0xD946EF,
        orb_b: 0x6366F1,
        accent: 0xE879F9,
        motif: Motif::Rings,
    },
    Wallpaper {
        id: "sp-starlight-void",
        name: "Starlight Void",
        category: WallpaperCategory::SpaceCosmos,
        dark_ink: false,
        angle: 175.0,
        top: 0x060A12,
        bottom: 0x111C2D,
        orb_a: 0x60A5FA,
        orb_b: 0x94A3B8,
        accent: 0x93C5FD,
        motif: Motif::Grid,
    },
    Wallpaper {
        id: "ar-bauhaus-steel",
        name: "Bauhaus Steel",
        category: WallpaperCategory::Architecture,
        dark_ink: true,
        angle: 180.0,
        top: 0xEAECEF,
        bottom: 0xC9CFD8,
        orb_a: 0x4F8CFF,
        orb_b: 0x64748B,
        accent: 0x334155,
        motif: Motif::Grid,
    },
    Wallpaper {
        id: "ar-travertine-arch",
        name: "Travertine Arch",
        category: WallpaperCategory::Architecture,
        dark_ink: true,
        angle: 170.0,
        top: 0xF4EDE4,
        bottom: 0xD8CBB8,
        orb_a: 0xB89B78,
        orb_b: 0xE7D8C5,
        accent: 0x8B6F4E,
        motif: Motif::Arch,
    },
    Wallpaper {
        id: "ar-brutalist-slate",
        name: "Brutalist Slate",
        category: WallpaperCategory::Architecture,
        dark_ink: false,
        angle: 180.0,
        top: 0x14171D,
        bottom: 0x252A34,
        orb_a: 0x64748B,
        orb_b: 0x334155,
        accent: 0x94A3B8,
        motif: Motif::Grid,
    },
    Wallpaper {
        id: "ar-glass-atrium",
        name: "Glass Atrium",
        category: WallpaperCategory::Architecture,
        dark_ink: true,
        angle: 160.0,
        top: 0xEAF2F8,
        bottom: 0xC4D8E8,
        orb_a: 0x38BDF8,
        orb_b: 0x93C5FD,
        accent: 0x0284C7,
        motif: Motif::Arch,
    },
    Wallpaper {
        id: "ar-concrete-shadow",
        name: "Concrete Shadow",
        category: WallpaperCategory::Architecture,
        dark_ink: false,
        angle: 145.0,
        top: 0x1B1D21,
        bottom: 0x30343C,
        orb_a: 0x9CA3AF,
        orb_b: 0x4B5563,
        accent: 0xD1D5DB,
        motif: Motif::Planes,
    },
    Wallpaper {
        id: "ar-milan-marble",
        name: "Milan Marble",
        category: WallpaperCategory::Architecture,
        dark_ink: true,
        angle: 155.0,
        top: 0xF7F6F4,
        bottom: 0xDEDBD6,
        orb_a: 0xA8A29E,
        orb_b: 0xD6D3D1,
        accent: 0x57534E,
        motif: Motif::Arch,
    },
    Wallpaper {
        id: "ar-nordic-timber",
        name: "Nordic Timber",
        category: WallpaperCategory::Architecture,
        dark_ink: true,
        angle: 165.0,
        top: 0xF0E5D8,
        bottom: 0xC8B093,
        orb_a: 0xB45309,
        orb_b: 0xD6A77A,
        accent: 0x92400E,
        motif: Motif::Grid,
    },
    Wallpaper {
        id: "ar-obsidian-colonnade",
        name: "Obsidian Colonnade",
        category: WallpaperCategory::Architecture,
        dark_ink: false,
        angle: 180.0,
        top: 0x0C0F14,
        bottom: 0x1A202B,
        orb_a: 0x4F8CFF,
        orb_b: 0x1E293B,
        accent: 0x60A5FA,
        motif: Motif::Arch,
    },
    Wallpaper {
        id: "ar-tokyo-concrete",
        name: "Tokyo Concrete",
        category: WallpaperCategory::Architecture,
        dark_ink: false,
        angle: 150.0,
        top: 0x131922,
        bottom: 0x263244,
        orb_a: 0x38BDF8,
        orb_b: 0x94A3B8,
        accent: 0x7DD3FC,
        motif: Motif::Planes,
    },
    Wallpaper {
        id: "ar-limestone-court",
        name: "Limestone Court",
        category: WallpaperCategory::Architecture,
        dark_ink: true,
        angle: 175.0,
        top: 0xF2EFE9,
        bottom: 0xD7D0C4,
        orb_a: 0xC4B5A0,
        orb_b: 0xE7E2D8,
        accent: 0x78716C,
        motif: Motif::Arch,
    },
    Wallpaper {
        id: "ed-warm-paper",
        name: "Warm Paper",
        category: WallpaperCategory::EditorialCalm,
        dark_ink: true,
        angle: 180.0,
        top: 0xF7F3EC,
        bottom: 0xE9E0D3,
        orb_a: 0xC77D4E,
        orb_b: 0xE2C4A8,
        accent: 0xB4693A,
        motif: Motif::Planes,
    },
    Wallpaper {
        id: "ed-alabaster-linen",
        name: "Alabaster Linen",
        category: WallpaperCategory::EditorialCalm,
        dark_ink: true,
        angle: 180.0,
        top: 0xF8F9FA,
        bottom: 0xE9ECEF,
        orb_a: 0x4F8CFF,
        orb_b: 0xCBD5E1,
        accent: 0x3B82F6,
        motif: Motif::Arch,
    },
    Wallpaper {
        id: "ed-sage-wash",
        name: "Sage Wash",
        category: WallpaperCategory::EditorialCalm,
        dark_ink: true,
        angle: 165.0,
        top: 0xEEF3EE,
        bottom: 0xD0DFD1,
        orb_a: 0x6B8F71,
        orb_b: 0xA8C3AA,
        accent: 0x4E7355,
        motif: Motif::Horizon,
    },
    Wallpaper {
        id: "ed-graphite-folio",
        name: "Graphite Folio",
        category: WallpaperCategory::EditorialCalm,
        dark_ink: false,
        angle: 180.0,
        top: 0x16181C,
        bottom: 0x22262C,
        orb_a: 0x6B7280,
        orb_b: 0x374151,
        accent: 0x9CA3AF,
        motif: Motif::Grid,
    },
    Wallpaper {
        id: "ed-midnight-ink",
        name: "Midnight Ink",
        category: WallpaperCategory::EditorialCalm,
        dark_ink: false,
        angle: 160.0,
        top: 0x0C111B,
        bottom: 0x1A2538,
        orb_a: 0x4F8CFF,
        orb_b: 0x64748B,
        accent: 0x60A5FA,
        motif: Motif::Planes,
    },
    Wallpaper {
        id: "ed-matcha-calm",
        name: "Matcha Calm",
        category: WallpaperCategory::EditorialCalm,
        dark_ink: true,
        angle: 170.0,
        top: 0xF1F4E8,
        bottom: 0xD5DEC0,
        orb_a: 0x84A955,
        orb_b: 0xB8CC92,
        accent: 0x658A3A,
        motif: Motif::Aurora,
    },
    Wallpaper {
        id: "ed-lavender-haze",
        name: "Lavender Haze",
        category: WallpaperCategory::EditorialCalm,
        dark_ink: true,
        angle: 155.0,
        top: 0xF3F0F9,
        bottom: 0xDCD3EE,
        orb_a: 0x9B8CFF,
        orb_b: 0xC4B5FD,
        accent: 0x7C3AED,
        motif: Motif::Rings,
    },
    Wallpaper {
        id: "ed-clay-neutral",
        name: "Clay Neutral",
        category: WallpaperCategory::EditorialCalm,
        dark_ink: true,
        angle: 175.0,
        top: 0xF2E9E4,
        bottom: 0xDAC4B8,
        orb_a: 0xC99682,
        orb_b: 0xB5836E,
        accent: 0x9A6552,
        motif: Motif::Horizon,
    },
    Wallpaper {
        id: "ed-espresso-matte",
        name: "Espresso Matte",
        category: WallpaperCategory::EditorialCalm,
        dark_ink: false,
        angle: 165.0,
        top: 0x1A1412,
        bottom: 0x2F231E,
        orb_a: 0xA47551,
        orb_b: 0x78553B,
        accent: 0xC49A6C,
        motif: Motif::Planes,
    },
    Wallpaper {
        id: "ed-nordic-slate",
        name: "Nordic Slate",
        category: WallpaperCategory::EditorialCalm,
        dark_ink: false,
        angle: 180.0,
        top: 0x18222C,
        bottom: 0x2C3C4C,
        orb_a: 0x7FA8C9,
        orb_b: 0x4F6D8A,
        accent: 0x93C5FD,
        motif: Motif::Arch,
    },
];

pub fn find_wallpaper(id: &str) -> Option<&'static Wallpaper> {
    WALLPAPERS.iter().find(|w| w.id == id)
}

pub fn wallpapers_in(category: Option<WallpaperCategory>) -> Vec<&'static Wallpaper> {
    match category {
        None => WALLPAPERS.iter().collect(),
        Some(cat) => WALLPAPERS.iter().filter(|w| w.category == cat).collect(),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum GlassIntensity {
    Subtle,
    #[default]
    Frosted,
    Clear,
}

impl GlassIntensity {
    pub const ALL: [Self; 3] = [Self::Subtle, Self::Frosted, Self::Clear];

    pub fn label(self) -> &'static str {
        match self {
            Self::Subtle => "Subtle",
            Self::Frosted => "Frosted",
            Self::Clear => "Clear",
        }
    }

    pub fn card_bg(self, dark: bool) -> Hsla {
        match (self, dark) {
            (Self::Subtle, true) => rgba(0x0E131CB8).into(),
            (Self::Frosted, true) => rgba(0xFFFFFF18).into(),
            (Self::Clear, true) => rgba(0xFFFFFF0D).into(),
            (Self::Subtle, false) => rgba(0xFFFFFFE6).into(),
            (Self::Frosted, false) => rgba(0xFFFFFFB8).into(),
            (Self::Clear, false) => rgba(0xFFFFFF78).into(),
        }
    }

    pub fn card_hover(self, dark: bool) -> Hsla {
        match (self, dark) {
            (Self::Subtle, true) => rgba(0x161E2CD9).into(),
            (Self::Frosted, true) => rgba(0xFFFFFF29).into(),
            (Self::Clear, true) => rgba(0xFFFFFF1A).into(),
            (Self::Subtle, false) => rgba(0xFFFFFFFA).into(),
            (Self::Frosted, false) => rgba(0xFFFFFFDC).into(),
            (Self::Clear, false) => rgba(0xFFFFFFA8).into(),
        }
    }

    pub fn card_border(self, dark: bool) -> Hsla {
        match (self, dark) {
            (Self::Subtle, true) => rgba(0xFFFFFF24).into(),
            (Self::Frosted, true) => rgba(0xFFFFFF30).into(),
            (Self::Clear, true) => rgba(0xFFFFFF22).into(),
            (Self::Subtle, false) => rgba(0x0E11161C).into(),
            (Self::Frosted, false) => rgba(0xFFFFFFCC).into(),
            (Self::Clear, false) => rgba(0xFFFFFF88).into(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FluidityMode {
    Eco,
    #[default]
    Balanced,
    Fluid120Hz,
}

impl FluidityMode {
    pub const ALL: [Self; 3] = [Self::Eco, Self::Balanced, Self::Fluid120Hz];

    pub fn label(self) -> &'static str {
        match self {
            Self::Eco => "Eco",
            Self::Balanced => "Balanced",
            Self::Fluid120Hz => "Fluid 120Hz",
        }
    }

    pub fn entrance_seconds(self) -> f64 {
        match self {
            Self::Eco => 0.0,
            Self::Balanced => 0.62,
            Self::Fluid120Hz => 0.85,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WallpaperChoice {
    pub wallpaper_id: Option<String>,
    pub glass: GlassIntensity,
    #[serde(default)]
    pub fluidity: FluidityMode,
}

fn choice_path() -> Option<PathBuf> {
    if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(|root| {
            PathBuf::from(root)
                .join("Oriel")
                .join("oriel-ntp-wallpaper.json")
        })
    } else if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
        Some(
            PathBuf::from(xdg)
                .join("oriel")
                .join("oriel-ntp-wallpaper.json"),
        )
    } else {
        std::env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join(".config")
                .join("oriel")
                .join("oriel-ntp-wallpaper.json")
        })
    }
}

fn cache() -> &'static Mutex<WallpaperChoice> {
    static CACHE: OnceLock<Mutex<WallpaperChoice>> = OnceLock::new();
    CACHE.get_or_init(|| {
        let loaded = choice_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|raw| serde_json::from_str::<WallpaperChoice>(&raw).ok())
            .unwrap_or_default();
        Mutex::new(loaded)
    })
}

pub fn current_choice() -> WallpaperChoice {
    cache().lock().map(|g| g.clone()).unwrap_or_default()
}

pub fn selected_wallpaper() -> Option<&'static Wallpaper> {
    let choice = current_choice();
    choice.wallpaper_id.as_deref().and_then(find_wallpaper)
}

pub fn set_wallpaper(id: Option<String>) {
    let next = {
        let Ok(mut guard) = cache().lock() else {
            return;
        };
        guard.wallpaper_id = id;
        guard.clone()
    };
    persist(&next);
}

pub fn set_glass_intensity(glass: GlassIntensity) {
    let next = {
        let Ok(mut guard) = cache().lock() else {
            return;
        };
        guard.glass = glass;
        guard.clone()
    };
    persist(&next);
}

pub fn set_fluidity_mode(fluidity: FluidityMode) {
    let next = {
        let Ok(mut guard) = cache().lock() else {
            return;
        };
        guard.fluidity = fluidity;
        guard.clone()
    };
    persist(&next);
}

fn persist(choice: &WallpaperChoice) {
    let Some(path) = choice_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string(choice) {
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, json.as_bytes()).is_ok() {
            let _ = std::fs::rename(tmp, path);
        }
    }
}

fn with_alpha(hex: u32, alpha: u8) -> gpui::Rgba {
    rgba((hex << 8) | u32::from(alpha))
}

pub fn render_wallpaper(w: &Wallpaper) -> AnyElement {
    let base = div()
        .id("oriel-ntp-wallpaper")
        .absolute()
        .inset_0()
        .overflow_hidden()
        .bg(linear_gradient(
            w.angle,
            linear_color_stop(rgb(w.top), 0.0),
            linear_color_stop(rgb(w.bottom), 1.0),
        ));

    match w.motif {
        Motif::Planes => base
            .child(
                div()
                    .absolute()
                    .top(px(-140.0))
                    .left(px(-120.0))
                    .w(px(760.0))
                    .h(px(460.0))
                    .rounded(px(999.0))
                    .bg(with_alpha(w.orb_a, 0x3A)),
            )
            .child(
                div()
                    .absolute()
                    .bottom(px(-180.0))
                    .right(px(-140.0))
                    .w(px(820.0))
                    .h(px(500.0))
                    .rounded(px(999.0))
                    .bg(with_alpha(w.orb_b, 0x34)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(80.0))
                    .left(px(160.0))
                    .right(px(160.0))
                    .bottom(px(80.0))
                    .rounded(px(48.0))
                    .border_1()
                    .border_color(with_alpha(w.accent, 0x22))
                    .bg(with_alpha(w.accent, 0x0A)),
            )
            .into_any_element(),
        Motif::Horizon => base
            .child(
                div()
                    .absolute()
                    .top(px(-90.0))
                    .right(px(120.0))
                    .w(px(420.0))
                    .h(px(420.0))
                    .rounded(px(999.0))
                    .bg(with_alpha(w.orb_a, 0x36)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(-220.0))
                    .right(px(-220.0))
                    .bottom(px(-240.0))
                    .h(px(460.0))
                    .rounded(px(999.0))
                    .bg(with_alpha(w.orb_b, 0x2E)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(-120.0))
                    .right(px(-120.0))
                    .bottom(px(-150.0))
                    .h(px(280.0))
                    .rounded(px(999.0))
                    .bg(with_alpha(w.top, 0x38)),
            )
            .into_any_element(),
        Motif::Rings => base
            .child(
                div()
                    .absolute()
                    .top(px(-160.0))
                    .left(px(-100.0))
                    .w(px(620.0))
                    .h(px(620.0))
                    .rounded(px(999.0))
                    .border_1()
                    .border_color(with_alpha(w.orb_a, 0x38))
                    .bg(with_alpha(w.orb_a, 0x16)),
            )
            .child(
                div()
                    .absolute()
                    .bottom(px(-210.0))
                    .right(px(-130.0))
                    .w(px(680.0))
                    .h(px(680.0))
                    .rounded(px(999.0))
                    .border_1()
                    .border_color(with_alpha(w.orb_b, 0x34))
                    .bg(with_alpha(w.orb_b, 0x14)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(120.0))
                    .right(px(220.0))
                    .w(px(220.0))
                    .h(px(220.0))
                    .rounded(px(999.0))
                    .border_1()
                    .border_color(with_alpha(w.accent, 0x2C)),
            )
            .into_any_element(),
        Motif::Arch => base
            .child(
                div()
                    .absolute()
                    .top(px(48.0))
                    .left(px(180.0))
                    .right(px(180.0))
                    .bottom(px(-220.0))
                    .rounded_t(px(420.0))
                    .border_1()
                    .border_color(with_alpha(w.accent, 0x28))
                    .bg(with_alpha(w.orb_a, 0x14)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(120.0))
                    .left(px(280.0))
                    .right(px(280.0))
                    .bottom(px(-160.0))
                    .rounded_t(px(340.0))
                    .bg(with_alpha(w.orb_b, 0x12)),
            )
            .into_any_element(),
        Motif::Aurora => base
            .child(
                div()
                    .absolute()
                    .top(px(-180.0))
                    .left(px(-60.0))
                    .w(px(920.0))
                    .h(px(380.0))
                    .rounded(px(999.0))
                    .bg(with_alpha(w.orb_a, 0x42)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(-80.0))
                    .right(px(-100.0))
                    .w(px(740.0))
                    .h(px(320.0))
                    .rounded(px(999.0))
                    .bg(with_alpha(w.orb_b, 0x3A)),
            )
            .child(
                div()
                    .absolute()
                    .bottom(px(-120.0))
                    .left(px(180.0))
                    .w(px(560.0))
                    .h(px(240.0))
                    .rounded(px(999.0))
                    .bg(with_alpha(w.accent, 0x20)),
            )
            .into_any_element(),
        Motif::Grid => base
            .child(
                div()
                    .absolute()
                    .top(px(-120.0))
                    .right(px(-90.0))
                    .w(px(540.0))
                    .h(px(540.0))
                    .rounded(px(999.0))
                    .bg(with_alpha(w.orb_a, 0x26)),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .border_1()
                    .border_color(with_alpha(w.accent, 0x18)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(0.0))
                    .bottom(px(0.0))
                    .left(px(320.0))
                    .w(px(1.0))
                    .bg(with_alpha(w.orb_b, 0x20)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(0.0))
                    .bottom(px(0.0))
                    .right(px(320.0))
                    .w(px(1.0))
                    .bg(with_alpha(w.orb_b, 0x20)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .right(px(0.0))
                    .top(px(220.0))
                    .h(px(1.0))
                    .bg(with_alpha(w.orb_b, 0x18)),
            )
            .into_any_element(),
    }
}

pub fn render_thumbnail(w: &Wallpaper) -> AnyElement {
    div()
        .relative()
        .w_full()
        .h(px(56.0))
        .rounded(px(10.0))
        .overflow_hidden()
        .bg(linear_gradient(
            w.angle,
            linear_color_stop(rgb(w.top), 0.0),
            linear_color_stop(rgb(w.bottom), 1.0),
        ))
        .child(
            div()
                .absolute()
                .top(px(-14.0))
                .left(px(-10.0))
                .w(px(62.0))
                .h(px(42.0))
                .rounded(px(999.0))
                .bg(with_alpha(w.orb_a, 0x62)),
        )
        .child(
            div()
                .absolute()
                .bottom(px(-18.0))
                .right(px(-12.0))
                .w(px(58.0))
                .h(px(40.0))
                .rounded(px(999.0))
                .bg(with_alpha(w.orb_b, 0x52)),
        )
        .child(
            div()
                .absolute()
                .bottom(px(6.0))
                .right(px(6.0))
                .size(px(8.0))
                .rounded(px(999.0))
                .bg(with_alpha(w.accent, 0xCC)),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn fifty_unique_wallpapers_with_ten_per_category() {
        assert_eq!(WALLPAPERS.len(), 50);
        let mut ids = HashSet::new();
        for w in &WALLPAPERS {
            assert!(ids.insert(w.id), "duplicate wallpaper id: {}", w.id);
        }
        for cat in WallpaperCategory::ALL {
            assert_eq!(
                wallpapers_in(Some(cat)).len(),
                10,
                "category {:?} must have 10 wallpapers",
                cat
            );
        }
        assert_eq!(wallpapers_in(None).len(), 50);
    }

    #[test]
    fn choice_json_round_trips() {
        let choice = WallpaperChoice {
            wallpaper_id: Some("ag-obsidian-prism".to_owned()),
            glass: GlassIntensity::Clear,
            fluidity: FluidityMode::Fluid120Hz,
        };
        let raw = serde_json::to_string(&choice).expect("serialize");
        let parsed: WallpaperChoice = serde_json::from_str(&raw).expect("deserialize");
        assert_eq!(parsed, choice);
        assert!(find_wallpaper("ag-obsidian-prism").is_some());
        assert!(find_wallpaper("does-not-exist").is_none());
    }
}
