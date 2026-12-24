//! Init segments as other packagers write them: with boxes that moq-mux drops, in another order, or with sizes of 64 bits.

use rand::RngExt;
use rand_pcg::Pcg64Mcg;

use crate::inputs::bytes;

/// The files in `inits`, each up to its first fragment, which `make.sh` made.
pub fn files() -> Vec<(String, Vec<u8>)> {
    let entries = std::fs::read_dir("parity/mux/inits").expect("the repository's root");
    let mut all: Vec<_> = entries
        .map(|it| it.expect("an entry").path())
        .filter(|it| it.extension().is_some_and(|it| it == "mp4"))
        .map(|it| {
            let name = it.file_stem().expect("a name").to_string_lossy().into();
            (name, std::fs::read(it).expect("a file"))
        })
        .collect();
    all.sort();
    assert!(all.len() > 20, "{}", all.len());
    all
}

/// How a box says its size.
#[derive(Clone, Copy)]
enum Size {
    Short,
    Long,
    /// Up to the end of what it's in.
    Rest,
}

#[derive(Clone)]
struct Atom {
    kind: [u8; 4],
    size: Size,
    /// The fields ahead of the boxes in it, or all that it has.
    fields: Vec<u8>,
    inner: Vec<Atom>,
}

/// How many bytes are ahead of the boxes in a box, if it has some.
fn lead(parent: &[u8; 4], kind: &[u8; 4]) -> Option<usize> {
    match kind {
        b"moov" | b"trak" | b"mdia" | b"minf" | b"stbl" | b"mvex" | b"dinf" | b"edts" | b"udta" => {
            Some(0)
        }
        b"meta" => Some(4),
        b"stsd" | b"dref" => Some(8),
        b"avc1" | b"avc3" | b"hvc1" | b"hev1" | b"av01" | b"vp08" | b"vp09"
            if parent == b"stsd" =>
        {
            Some(78)
        }
        b"Opus" | b"mp4a" | b"fLaC" | b"ac-3" | b"ec-3" if parent == b"stsd" => Some(28),
        _ => None,
    }
}

/// Of a whole segment, whose boxes say their size in 32 bits.
fn read(parent: &[u8; 4], mut data: &[u8]) -> Vec<Atom> {
    let mut all = Vec::new();
    while let Some((header, rest)) = data.split_first_chunk::<8>() {
        let size = u32::from_be_bytes(header[..4].try_into().expect("4 bytes")) as usize;
        let kind: [u8; 4] = header[4..].try_into().expect("4 bytes");
        let (body, after) = rest.split_at(size - 8);
        data = after;
        let (fields, inner) = match lead(parent, &kind) {
            Some(lead) if lead <= body.len() => (body[..lead].to_vec(), read(&kind, &body[lead..])),
            _ => (body.to_vec(), Vec::new()),
        };
        all.push(Atom {
            kind,
            size: Size::Short,
            fields,
            inner,
        });
    }
    all
}

fn write(all: &[Atom], out: &mut Vec<u8>) {
    for it in all {
        let mut body = it.fields.clone();
        write(&it.inner, &mut body);
        let length = body.len();
        match it.size {
            Size::Short => out.extend((length as u32 + 8).to_be_bytes()),
            Size::Long => out.extend(1_u32.to_be_bytes()),
            Size::Rest => out.extend(0_u32.to_be_bytes()),
        }
        out.extend(it.kind);
        if let Size::Long = it.size {
            out.extend((length as u64 + 16).to_be_bytes());
        }
        out.append(&mut body);
    }
}

fn atom(kind: &[u8; 4], fields: Vec<u8>) -> Atom {
    Atom {
        kind: *kind,
        size: Size::Short,
        fields,
        inner: Vec::new(),
    }
}

/// How many boxes there are, those in boxes too.
fn count(all: &[Atom]) -> usize {
    all.iter().map(|it| 1 + count(&it.inner)).sum()
}

/// The list that has the box at a place, as `count` counts, and where it is in that.
fn at<'a>(all: &'a mut Vec<Atom>, place: &mut usize) -> Option<(&'a mut Vec<Atom>, usize)> {
    for index in 0..all.len() {
        if *place == 0 {
            return Some((all, index));
        }
        *place -= 1;
        let inside = count(&all[index].inner);
        if *place < inside {
            return at(&mut all[index].inner, place);
        }
        *place -= inside;
    }
    None
}

fn with(kind: &[u8; 4], inner: Vec<Atom>) -> Atom {
    Atom {
        inner,
        ..atom(kind, Vec::new())
    }
}

/// How a picture wraps around its viewer, or what each eye sees.
fn spatial(random: &mut Pcg64Mcg) -> Vec<Atom> {
    let mut long = |kind: &[u8; 4], more| atom(kind, [&[0; 4][..], &bytes(random, more)].concat());
    let must = atom(b"must", b"\0\0\0\0eyes".to_vec());
    let surface = match long(b"else", 1).fields[4] % 3 {
        0 => long(b"equi", 16),
        1 => long(b"cbmp", 8),
        _ => long(b"mshp", 20),
    };
    let sphere = with(
        b"sv3d",
        vec![
            atom(b"svhd", b"\0\0\0\0a camera\0".to_vec()),
            with(b"proj", vec![long(b"prhd", 12), surface]),
        ],
    );
    let eyes = vec![
        must.clone(),
        atom(b"stri", vec![0, 0, 0, 0, 3]),
        long(b"hero", 1),
        with(b"cams", vec![long(b"blin", 4)]),
        with(b"cmfy", vec![must.clone(), long(b"dadj", 4)]),
    ];
    let apple = with(
        b"vexu",
        vec![
            must.clone(),
            with(b"eyes", eyes),
            with(b"pack", vec![atom(b"pkin", b"\0\0\0\0side".to_vec())]),
            with(
                b"proj",
                vec![
                    atom(b"prji", b"\0\0\0\0hequ".to_vec()),
                    long(b"hequ", 0),
                    must,
                ],
            ),
        ],
    );
    let layer = b"\x01\xf0\0\xfc\xcb\x01\x21\0\x01\0\x02\x42\x09";
    let mut all = vec![
        atom(b"lhvC", layer.to_vec()),
        long(b"st3d", 1),
        sphere,
        apple,
        atom(b"hfov", vec![0, 0, 0xf7, 0x30]),
        atom(b"taic", [&[0; 20][..], &[0x80]].concat()),
    ];
    all.retain(|_| random.random_bool(0.6));
    all
}

/// A box that some packager adds somewhere, or that belongs elsewhere.
fn other(random: &mut Pcg64Mcg) -> Atom {
    let long = random.random_range(0..40);
    match random.random_range(0..22) {
        20 => atom(b"name", bytes(random, long)),
        21 => atom(b"cprt", b"\0\0\0\0\x55\xc4ours\0".to_vec()),
        0..3 => atom(b"free", bytes(random, long)),
        3 => atom(b"skip", bytes(random, long)),
        4 | 5 => atom(b"pssh", bytes(random, long)),
        6 => atom(b"udta", Vec::new()),
        7 => atom(b"iods", bytes(random, 13)),
        8 => atom(
            b"elng",
            b"\0\0\0\0de-CH\0"[..random.random_range(4..=10)].to_vec(),
        ),
        9 => atom(
            b"pasp",
            vec![0, 0, 0, 4, 0, 0, 0, random.random_range(1..4)],
        ),
        10 => atom(b"btrt", bytes(random, 12)),
        11 => atom(b"fiel", bytes(random, 2)),
        12 => atom(
            b"colr",
            [
                &b"nclx\0\x01\0\x0d\0\x05"[..],
                &[random.random_range(0..3) * 64],
            ]
            .concat(),
        ),
        13 => atom(
            b"sgpd",
            [
                &[random.random_range(0..3), 0, 0, 0][..],
                b"roll\0\0\0\x02\0\0\0\x01\xff\xff",
            ]
            .concat(),
        ),
        14 => atom(b"ccst", vec![0, 0, 0, 0, random.random(), 0, 0, 0]),
        15 => atom(b"stss", vec![0; 8]),
        16 => atom(b"co64", vec![0; 8]),
        17 => atom(b"mdcv", bytes(random, 24)),
        18 => atom(b"clli", bytes(random, 4)),
        _ => atom(b"trex", [&[0; 4][..], &bytes(random, 20)].concat()),
    }
}

/// Writes the size of each descriptor of an `esds` in as many bytes as most packagers do, or in some.
fn spread(random: &mut Pcg64Mcg, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut rest = data;
    while let [tag, size, after @ ..] = rest {
        let size = usize::from(*size);
        if size > 127 || size > after.len() || !(3..=6).contains(tag) {
            break;
        }
        let (body, next) = after.split_at(size);
        let lead = match tag {
            3 => 3,
            4 => 13,
            _ => body.len(),
        };
        let lead = lead.min(body.len());
        let inner = [&body[..lead], &spread(random, &body[lead..])].concat();
        out.push(*tag);
        let groups = if random.random_bool(0.8) {
            4
        } else {
            random.random_range(1..5)
        };
        for at in (1..groups).rev() {
            out.push(0x80 | (inner.len() >> (7 * at)) as u8);
        }
        out.push(inner.len() as u8 & 0x7f);
        out.extend(inner);
        rest = next;
    }
    out.extend(rest);
    out
}

fn change(random: &mut Pcg64Mcg, all: &mut Vec<Atom>) {
    let mut place = random.random_range(0..count(all).max(1));
    let Some((list, index)) = at(all, &mut place) else {
        return;
    };
    match random.random_range(0..12) {
        0..3 => list.insert(index, other(random)),
        3 | 4 => {
            let to = random.random_range(0..list.len());
            list.swap(index, to);
        }
        5 => drop(list.remove(index)),
        6 => list[index].size = Size::Long,
        7 => list[index].size = Size::Rest,
        8 => {
            let it = &mut list[index].fields;
            if !it.is_empty() {
                let at = random.random_range(0..it.len());
                it[at] = if random.random_bool(0.5) {
                    random.random_range(0..3)
                } else {
                    random.random()
                };
            }
        }
        9 => {
            let it = &mut list[index].fields;
            it.truncate(random.random_range(0..=it.len()));
        }
        10 => {
            let more = random.random_range(1..10);
            let mut more = bytes(random, more);
            list[index].fields.append(&mut more);
        }
        _ => {
            let twin = list[index].clone();
            list.push(twin);
        }
    }
}

fn each(all: &mut Vec<Atom>, with: &mut impl FnMut(&mut Vec<Atom>)) {
    with(all);
    for it in all {
        each(&mut it.inner, with);
    }
}

/// Changes some of a segment. Mostly it stays one that moq-mux takes.
pub fn loosen(random: &mut Pcg64Mcg, data: &[u8]) -> Vec<u8> {
    let mut all = read(b"file", data);
    let is_mixed = random.random_bool(0.3);
    each(&mut all, &mut |list| {
        for it in list.iter_mut() {
            if &it.kind == b"esds" && random.random_bool(0.7) {
                it.fields = [&it.fields[..4], &spread(random, &it.fields[4..])].concat();
            }
        }
        if is_mixed && list.len() > 1 && random.random_bool(0.5) {
            let from = random.random_range(1..list.len());
            list.rotate_left(from);
        }
        // An entry of a video has the codec's record first.
        if list.len() > 1
            && matches!(&list[0].kind, b"avcC" | b"hvcC" | b"av1C" | b"vpcC")
            && random.random_bool(0.2)
        {
            let more = spatial(random);
            list.splice(1..1, more);
        }
        // What moq-mux drops, wherever it is.
        if is_mixed && !list.is_empty() && random.random_bool(0.2) {
            let to = random.random_range(0..list.len());
            let long = random.random_range(0..9);
            list.insert(to, atom(b"free", bytes(random, long)));
        }
    });
    if random.random_bool(0.1) {
        for it in &mut all {
            it.inner.retain(|it| &it.kind != b"mvex");
        }
    }
    for _ in 0..[0, 0, 0, 1, 1, 2, 4][random.random_range(0..7)] {
        change(random, &mut all);
    }
    let mut out = Vec::new();
    write(&all, &mut out);
    out
}
