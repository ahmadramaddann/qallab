//! Writes the compiled resource file (`.res`) the linker takes: the program's
//! icon and its version details. Done here so that no resource compiler is
//! needed. Used by `build.rs`, and by the tests of the program.

/// The number of the icon group; the window loads the icon by it.
pub const ICON_ID: u16 = 1;

const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
const RT_VERSION: u16 = 16;
/// US English.
const LANGUAGE: u16 = 0x0409;

/// `ico` is an icon file, `version` is `major.minor.patch`. `None` if either
/// cannot be read.
pub fn resource_file(ico: &[u8], version: &str) -> Option<Vec<u8>> {
    let mut res = Vec::new();
    // A `.res` file opens with an empty entry of type and name zero.
    for value in [0u32, 32, 0xFFFF, 0xFFFF, 0, 0, 0, 0] {
        res.extend(value.to_le_bytes());
    }

    // The group is the icon file's directory with each image's place in the
    // file replaced by the number of its own resource.
    let header = ico.get(..6)?;
    if header[..4] != [0, 0, 1, 0] {
        return None;
    }
    let count = u16::from_le_bytes([header[4], header[5]]);
    let mut group = header.to_vec();
    for index in 0..count {
        let at = 6 + 16 * usize::from(index);
        let entry = ico.get(at..at + 16)?;
        let size = u32::from_le_bytes(entry[8..12].try_into().ok()?) as usize;
        let offset = u32::from_le_bytes(entry[12..16].try_into().ok()?) as usize;
        let image = ico.get(offset..offset.checked_add(size)?)?;
        push(&mut res, RT_ICON, index + 1, image);
        group.extend(&entry[..12]);
        group.extend((index + 1).to_le_bytes());
    }
    push(&mut res, RT_GROUP_ICON, ICON_ID, &group);
    push(&mut res, RT_VERSION, 1, &version_info(version)?);
    Some(res)
}

/// One entry: its header, then the data padded to four bytes.
fn push(res: &mut Vec<u8>, kind: u16, name: u16, data: &[u8]) {
    res.extend((data.len() as u32).to_le_bytes());
    res.extend(32u32.to_le_bytes());
    // 0xFFFF says a number follows rather than a name.
    for value in [0xFFFF, kind, 0xFFFF, name] {
        res.extend(value.to_le_bytes());
    }
    res.extend(0u32.to_le_bytes()); // data version
    res.extend(0x1030u16.to_le_bytes()); // movable, pure, discardable
    res.extend(LANGUAGE.to_le_bytes());
    res.extend([0; 8]); // version and characteristics
    res.extend(data);
    pad(res);
}

fn pad(bytes: &mut Vec<u8>) {
    bytes.resize(bytes.len().next_multiple_of(4), 0);
}

fn wide(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect()
}

/// One block of the version details: length, value length, whether the value is
/// text, its key, the value and the blocks inside it.
fn block(key: &str, text: bool, value: &[u8], children: &[Vec<u8>]) -> Vec<u8> {
    let value_length = if text { value.len() / 2 } else { value.len() };
    let mut block = vec![0; 2];
    block.extend((value_length as u16).to_le_bytes());
    block.extend(u16::from(text).to_le_bytes());
    block.extend(wide(key));
    pad(&mut block);
    block.extend(value);
    for child in children {
        pad(&mut block);
        block.extend(child);
    }
    let length = (block.len() as u16).to_le_bytes();
    block[..2].copy_from_slice(&length);
    block
}

/// The details Explorer shows, and code signing asks for.
fn version_info(version: &str) -> Option<Vec<u8>> {
    let mut parts = version.split('.').map(|part| part.parse::<u16>().ok());
    let major = u32::from(parts.next()??);
    let minor = u32::from(parts.next()??);
    let patch = u32::from(parts.next()??);
    let numbers = [(major << 16) | minor, patch << 16];
    // Signature, structure version, file and product version, flag mask,
    // flags, Windows NT, an application, and no subtype or date.
    let fixed: Vec<u8> = [
        0xFEEF_04BD,
        0x0001_0000,
        numbers[0],
        numbers[1],
        numbers[0],
        numbers[1],
        0x3F,
        0,
        0x0004_0004,
        1,
        0,
        0,
        0,
    ]
    .into_iter()
    .flat_map(u32::to_le_bytes)
    .collect();
    let strings: Vec<_> = [
        ("CompanyName", "Qallap contributors"),
        ("FileDescription", "Qallap"),
        ("FileVersion", version),
        ("InternalName", "qallap"),
        ("LegalCopyright", "Qallap contributors, MIT License"),
        ("OriginalFilename", "qallap.exe"),
        ("ProductName", "Qallap"),
        ("ProductVersion", version),
    ]
    .into_iter()
    .map(|(key, value)| block(key, true, &wide(value), &[]))
    .collect();
    // 04B0 is Unicode.
    let table = block("040904B0", true, &[], &strings);
    let translation = [LANGUAGE.to_le_bytes(), 1200u16.to_le_bytes()].concat();
    Some(block(
        "VS_VERSION_INFO",
        false,
        &fixed,
        &[
            block("StringFileInfo", true, &[], &[table]),
            block(
                "VarFileInfo",
                true,
                &[],
                &[block("Translation", false, &translation, &[])],
            ),
        ],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ICO: &[u8] = include_bytes!("assets/qallap.ico");

    fn word(bytes: &[u8], at: usize) -> u16 {
        u16::from_le_bytes([bytes[at], bytes[at + 1]])
    }

    fn long(bytes: &[u8], at: usize) -> usize {
        u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize
    }

    /// (type, name, data) of every entry after the empty first one.
    fn entries(res: &[u8]) -> Vec<(u16, u16, &[u8])> {
        let mut at = 32;
        let mut found = Vec::new();
        while at < res.len() {
            let (size, header) = (long(res, at), long(res, at + 4));
            let data = &res[at + header..at + header + size];
            found.push((word(res, at + 10), word(res, at + 14), data));
            at += header + size.next_multiple_of(4);
        }
        assert_eq!(at, res.len());
        found
    }

    fn utf16(text: &str) -> Vec<u8> {
        text.encode_utf16().flat_map(u16::to_le_bytes).collect()
    }

    fn has(data: &[u8], text: &str) -> bool {
        let wanted = utf16(text);
        data.windows(wanted.len()).any(|part| part == wanted)
    }

    #[test]
    fn starts_with_the_empty_entry() {
        let res = resource_file(ICO, "1.2.3").unwrap();
        assert_eq!(res[..8], [0, 0, 0, 0, 32, 0, 0, 0]);
    }

    #[test]
    fn the_icon_group_names_every_image() {
        let res = resource_file(ICO, "1.2.3").unwrap();
        let entries = entries(&res);
        let count = usize::from(word(ICO, 4));
        assert_eq!(count, 8);
        let images: Vec<_> = entries.iter().filter(|e| e.0 == 3).collect();
        let group = entries.iter().find(|e| e.0 == 14).unwrap();
        assert_eq!(group.1, ICON_ID);
        assert_eq!(images.len(), count);
        assert_eq!(group.2.len(), 6 + 14 * count);
        for (index, image) in images.iter().enumerate() {
            let entry = 6 + 14 * index;
            assert_eq!(word(group.2, entry + 12), image.1);
            assert_eq!(long(group.2, entry + 8), image.2.len());
            let offset = long(ICO, 6 + 16 * index + 12);
            assert_eq!(image.2, &ICO[offset..offset + image.2.len()]);
        }
    }

    #[test]
    fn the_version_details_name_the_product() {
        let res = resource_file(ICO, "1.2.3").unwrap();
        let entries = entries(&res);
        let version = entries.iter().find(|e| e.0 == 16).unwrap().2;
        assert_eq!(usize::from(word(version, 0)), version.len());
        // The fixed block follows the 40 bytes of the root's header and key.
        assert_eq!(long(version, 40), 0xFEEF_04BD);
        assert_eq!(long(version, 48), 0x0001_0002); // 1.2
        assert_eq!(long(version, 52), 0x0003_0000); // 3.0
        for text in ["ProductName", "Qallap", "ProductVersion", "1.2.3"] {
            assert!(has(version, text), "{text}");
        }
    }

    #[test]
    fn refuses_what_is_not_an_icon() {
        assert!(resource_file(b"not an icon", "1.2.3").is_none());
        assert!(resource_file(&ICO[..100], "1.2.3").is_none());
        assert!(resource_file(ICO, "one").is_none());
    }
}
