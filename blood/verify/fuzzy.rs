use bevy_fuzzy::{FuzzyPattern, segments};
use std::io::{self, Write};

fn word(out: &mut Vec<u8>, n: usize) {
    out.extend(u16::try_from(n).unwrap().to_le_bytes());
}

fn text(out: &mut Vec<u8>, s: &str) {
    word(out, s.len());
    out.extend(s.as_bytes());
}

fn main() {
    let mut out = Vec::new();
    let mut seed = 0x530c37a1_u32;
    let mut next = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed as usize >> 8) % n
    };
    let alphabet: Vec<char> = "aAbBBcCa.a_b:a-/a一ßẞ１２ΣςσéÉİii2x.A".chars().collect();
    let names = [
        "PointLight",
        "Sampler",
        "Spline",
        "point_light",
        "global_transform",
        "XMLParser",
        "ClusterFarZMode",
        "ClusterFarZeeMode",
        "Camera3d",
        "Transform",
        "Transform2",
        "",
        "Größe",
        "日本語bc",
        "Straße",
        "ος",
        "ÖÖÖ",
        "aab_aAabB",
        "AaAaB",
        "a-a-b",
    ];
    let patterns = [
        "",
        "  ",
        "pl",
        "point light",
        "3d",
        "cm",
        "本b",
        "öe",
        "p",
        "a b",
        "gt",
        "tr",
        "ß",
        "ΟΣ",
        "A A",
        "aab",
        "a/b",
        "İ",
        "i",
        "caa",
        "ς",
        "１",
        "a　b",
        "bβ",
    ];
    for round in 0..256 {
        let mut keys: Vec<_> = names.iter().map(|s| s.to_string()).collect();
        while keys.len() < 96 {
            let n = next(43);
            keys.push((0..n).map(|_| alphabet[next(alphabet.len())]).collect());
        }
        let query = if round < patterns.len() {
            patterns[round].to_string()
        } else {
            let len = 1 + next(5);
            (0..len).map(|_| alphabet[next(alphabet.len())]).collect()
        };
        text(&mut out, &query);
        for key in &keys {
            text(&mut out, key);
        }
        let pattern = FuzzyPattern::new(&query);
        let ranked = pattern.rank(&keys, |s| s);
        word(&mut out, ranked.len());
        for row in ranked {
            word(&mut out, row.index);
            out.extend(row.matched.score.to_le_bytes());
            word(&mut out, row.matched.indices.len());
            for &at in &row.matched.indices {
                word(&mut out, at);
            }
            for (part, hit) in segments(&keys[row.index], &row.matched.indices) {
                word(&mut out, 2 * part.len() + usize::from(hit));
            }
            word(&mut out, 0);
        }
    }
    for c in char::MIN..=char::MAX {
        let lower = c.to_lowercase().next().unwrap() as u32;
        let flags = (c.is_lowercase() as u32)
            | (c.is_uppercase() as u32) << 1
            | (c.is_alphabetic() as u32) << 2
            | (c.is_numeric() as u32) << 3
            | (c.is_whitespace() as u32) << 4;
        out.extend((lower * 32 + flags).to_le_bytes());
    }
    io::stdout().write_all(&out).unwrap();
}
