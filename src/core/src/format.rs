#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContainerFormat {
    Disk,
    SysEx,
}

pub fn detect_format(bytes: &[u8]) -> Option<ContainerFormat> {
    if bytes.len() == 737_280
        && bytes.starts_with(&[
            0x00, 0x00, 0x00, 0x42, 0x2B, 0x2B, 0x00, 0x4B, 0x4F, 0x52, 0x47,
        ])
    {
        return Some(ContainerFormat::Disk);
    }

    if bytes.len() >= 8
        && bytes[0] == 0xF0
        && bytes[1] == 0x42
        && (0x30..=0x3F).contains(&bytes[2])
        && bytes[3] == 0x2B
        && matches!(bytes[4], 0x48 | 0x50)
        && bytes.last() == Some(&0xF7)
    {
        return Some(ContainerFormat::SysEx);
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_disk_header() {
        let mut bytes = vec![0; 737_280];
        bytes[..11].copy_from_slice(&[
            0x00, 0x00, 0x00, 0x42, 0x2B, 0x2B, 0x00, 0x4B, 0x4F, 0x52, 0x47,
        ]);

        assert_eq!(detect_format(&bytes), Some(ContainerFormat::Disk));
    }

    #[test]
    fn detects_all_sequence_sysex() {
        let mut bytes = vec![0; 8];
        bytes[0] = 0xF0;
        bytes[1] = 0x42;
        bytes[2] = 0x30;
        bytes[3] = 0x2B;
        bytes[4] = 0x48;
        bytes[7] = 0xF7;

        assert_eq!(detect_format(&bytes), Some(ContainerFormat::SysEx));
    }

    #[test]
    fn rejects_unknown_data() {
        assert_eq!(detect_format(&[0; 16]), None);
    }
}
