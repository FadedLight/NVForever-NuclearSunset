//! Nuclear Sunset fork: a water type overridden with all-black colours keeps the colours of
//! its earlier definition (`fnv_world::sky::water`; NS Weather.esp's Potomac, Lake Mead's
//! water, stores shallow, deep and reflection as 0, 0, 0). Synthetic plugins, no game data.

use fnv_esm::raw::{write_subrecords, Subrecord};
use fnv_esm::{LoadOrder, Plugin, Schema};

const WATER: u32 = 0x12;

fn sub(sig: &[u8; 4], data: &[u8]) -> Subrecord {
    Subrecord { sig: *sig, data: data.to_vec(), extended: false }
}

fn record(sig: &[u8; 4], fid: u32, subs: &[Subrecord]) -> Vec<u8> {
    let payload = write_subrecords(subs);
    [sig.as_slice(), &(payload.len() as u32).to_le_bytes(), &0u32.to_le_bytes(), &fid.to_le_bytes(), &[0; 4], &15u16.to_le_bytes(), &[0; 2], &payload].concat()
}

fn group(label: [u8; 4], gtype: i32, body: &[u8]) -> Vec<u8> {
    [b"GRUP".as_slice(), &((24 + body.len()) as u32).to_le_bytes(), &label, &gtype.to_le_bytes(), &[0; 8], body].concat()
}

/// A WATR DNAM (196 bytes) with the shallow, deep and reflection colours at bytes 40, 44, 48.
fn dnam(colours: [[u8; 3]; 3]) -> Subrecord {
    let mut d = vec![0u8; 196];
    for (i, c) in colours.iter().enumerate() {
        d[40 + i * 4..43 + i * 4].copy_from_slice(c);
    }
    sub(b"DNAM", &d)
}

fn plugin(name: &str, masters: &[&str], colours: [[u8; 3]; 3]) -> Plugin {
    let hedr = [1.34f32.to_le_bytes(), 0i32.to_le_bytes(), 0x800u32.to_le_bytes()].concat();
    let mut head = vec![sub(b"HEDR", &hedr)];
    for m in masters {
        head.push(sub(b"MAST", format!("{m}\0").as_bytes()));
        head.push(sub(b"DATA", &[0; 8]));
    }
    let tes4 = record(b"TES4", 0, &head);
    let watr = record(b"WATR", WATER, &[sub(b"EDID", b"Potomac\0"), dnam(colours)]);
    Plugin::parse(&[tes4, group(*b"WATR", 0, &watr)].concat(), name.into()).unwrap()
}

#[test]
fn an_all_black_override_keeps_the_earlier_colours() {
    let schema = Schema::load_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../schemas/fnv")).unwrap();
    let master = [[52, 75, 52], [27, 39, 24], [19, 37, 16]];
    let plugins = [plugin("Master.esm", &[], master), plugin("Weather.esp", &["Master.esm"], [[0; 3]; 3])];
    let lo = LoadOrder::new(&plugins).unwrap();
    let w = fnv_world::sky::water(&lo, &schema, WATER).unwrap();
    assert_eq!((w.shallow, w.deep, w.reflection), (master[0], master[1], master[2]));

    // An override with colours of its own keeps them.
    let own = [[10, 20, 30], [1, 2, 3], [4, 5, 6]];
    let plugins = [plugin("Master.esm", &[], master), plugin("Weather.esp", &["Master.esm"], own)];
    let lo = LoadOrder::new(&plugins).unwrap();
    let w = fnv_world::sky::water(&lo, &schema, WATER).unwrap();
    assert_eq!((w.shallow, w.deep, w.reflection), (own[0], own[1], own[2]));

    // Black everywhere: black.
    let plugins = [plugin("Master.esm", &[], [[0; 3]; 3])];
    let lo = LoadOrder::new(&plugins).unwrap();
    assert_eq!(fnv_world::sky::water(&lo, &schema, WATER).unwrap().shallow, [0; 3]);
}
