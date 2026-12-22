//! The published dumps of the Apple II firmware, by chip, size and SHA-1.
//!
//! The names and checksums are those of MAME's ROM sets `apple2` and
//! `diskiing`. `emu198x-shell` finds a chip by them whatever its file is
//! called, on its own or in a set's zip.

use emu198x_shell::{DumpPart, KnownFirmware};

use crate::profiles::{FIRMWARE, Model};

/// Integer BASIC and the Monitor, and the 16-sector Disk II PROMs. The original
/// character ROM has no good published dump, so it is found by name only.
const REV_0: &[KnownFirmware] = &[
    KnownFirmware::new(
        FIRMWARE[0],
        &[
            DumpPart::whole(
                "341-0001-00.e0",
                0x800,
                "bf32195efcb34b694c893c2d342321ec3a24b98f",
            ),
            DumpPart::whole(
                "341-0002-00.e8",
                0x800,
                "9767d92d04fc65c626223f25564cca31f5248980",
            ),
            DumpPart::whole(
                "341-0003-00.f0",
                0x800,
                "f268022da555e4c809ca1ae9e5d2f00b388ff61c",
            ),
            DumpPart::whole(
                "341-0004-00.f8",
                0x800,
                "52a18bd578a4694420009cad7a7a5779a8c00226",
            ),
        ],
    ),
    KnownFirmware::new(
        FIRMWARE[2],
        &[DumpPart::whole(
            "341-0027-a.p5",
            0x100,
            "d4181c9f046aafc3fb326b381baac809d9e38d16",
        )],
    ),
    KnownFirmware::new(
        FIRMWARE[3],
        &[DumpPart::whole(
            "341-0028-a.rom",
            0x100,
            "bc39fbd5b9a8d2287ac5d0a42e639fc4d3c2f9d4",
        )],
    ),
];

pub(crate) const fn known_firmware(model: Model) -> &'static [KnownFirmware] {
    match model {
        Model::Rev0Ntsc => REV_0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dump_is_for_an_image_its_model_takes() {
        {
            let model = Model::Rev0Ntsc;
            let sources = crate::profiles::firmware_sources();
            for entry in known_firmware(model) {
                assert!(
                    sources.iter().any(|source| source.id == entry.id),
                    "{model:?}: {}",
                    entry.id
                );
                assert_eq!(
                    entry.image_size(),
                    if entry.id == FIRMWARE[0] {
                        0x2000
                    } else {
                        0x100
                    },
                    "{model:?}: {}",
                    entry.id
                );
                for part in entry.parts {
                    assert!(part.offset + part.length <= part.size, "{}", part.chip);
                    assert_eq!(part.sha1.len(), 40, "{}", part.chip);
                }
            }
        }
    }
}
