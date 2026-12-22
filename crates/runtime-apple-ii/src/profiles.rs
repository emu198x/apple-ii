//! One concrete board; later boards get separate machine owners.
use emu198x_machine_apple_ii_rev0_ntsc::MASTER_HZ;
use emu198x_shell::{
    CapabilitySet, ClockDesc, ClockRate, Family, FirmwareRequirement, FirmwareSource, MachineId,
    MachineProfile, MediaKind, MediaSlot, ProfileId, Region, RomConvention, WritebackPolicy,
    known_capability,
};
/// Full native field budget, used only as a pacing hint.
pub const FRAME_TICKS: u64 = 912 * 262;
/// Firmware identifiers accepted by this runtime.
pub const FIRMWARE: [&str; 4] = [
    "apple-ii-rom",
    "apple-ii-characters",
    "disk-ii-p5",
    "disk-ii-p6",
];
/// The board this runtime builds. One today; later boards add variants.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Model {
    /// Original NTSC revision-0 board, 48 KB fitted.
    #[default]
    Rev0Ntsc,
}
impl Model {
    /// Every id a script or flag can name.
    pub const VARIANT_IDS: &'static [&'static str] = &["apple-ii-rev0-ntsc"];
    /// The id for this board.
    #[must_use]
    pub const fn variant_id(self) -> &'static str {
        match self {
            Self::Rev0Ntsc => "apple-ii-rev0-ntsc",
        }
    }
    /// The board `id` names, by machine id or full profile id.
    #[must_use]
    pub fn from_variant_id(id: &str) -> Option<Self> {
        matches!(id, "apple-ii-rev0-ntsc" | "apple-ii-rev0-ntsc-48k").then_some(Self::Rev0Ntsc)
    }
}
/// `~/.emu198x/roms/apple-ii`, or the directory `EMU198X_APPLE_II_ROM_DIR` names.
#[must_use]
pub const fn rom_convention() -> RomConvention {
    RomConvention {
        env_var: Some("EMU198X_APPLE_II_ROM_DIR"),
        dirs: &["apple-ii"],
    }
}
/// The images the board boots and their file names in the ROM directory. The
/// Disk II PROMs are optional, but one without the other is refused.
#[must_use]
pub fn firmware_sources() -> Vec<FirmwareSource> {
    vec![
        FirmwareSource::required(FIRMWARE[0], &["original-e000.rom"]),
        FirmwareSource::required(FIRMWARE[1], &["characters-64.bin"]),
        FirmwareSource::optional(FIRMWARE[2], &["disk-ii-p5.bin", "disk-ii-p5-original.bin"]),
        FirmwareSource::optional(FIRMWARE[3], &["disk-ii-p6.bin"]),
    ]
}
/// Profile for the original NTSC revision-0 board, 48 KB fitted.
pub fn profile() -> MachineProfile {
    MachineProfile {
        machine_id: MachineId::from("apple-ii-rev0-ntsc"),
        profile_id: ProfileId::from("apple-ii-rev0-ntsc-48k"),
        display_name: "Apple II (original NTSC revision 0, 48 KB)".into(),
        family: Family::Other,
        region: Region::Ntsc,
        release_year: 1977,
        summary: "Original board with Monitor/Integer BASIC and optional slot-6 Disk II".into(),
        clock: ClockDesc::new("master-crystal", ClockRate::from_hz(MASTER_HZ)),
        firmware: FIRMWARE
            .iter()
            .enumerate()
            .map(|(i, id)| FirmwareRequirement::new(*id, *id, i >= 2))
            .collect(),
        media_slots: ["floppy-0", "floppy-1"]
            .into_iter()
            .map(|id| MediaSlot::new(id, id, MediaKind::Disk, false, WritebackPolicy::SidecarOnly))
            .collect(),
        capabilities: CapabilitySet::with_all(
            ["keyboard-input", "media-export", "audio-output"]
                .into_iter()
                .map(known_capability),
        ),
    }
}
