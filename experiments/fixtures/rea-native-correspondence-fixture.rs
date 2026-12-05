#[path = "../../packages/rustify/crates/rustify-engine/src/native_correspondence.rs"]
pub mod native_correspondence;
#[path = "../../packages/rustify/crates/rustify-engine/src/native_elf.rs"]
pub mod native_elf;

use native_correspondence::{Body, State, match_bodies};
use std::io::{self, Read};

fn unhex(text: &str) -> Vec<u8> {
    assert_eq!(text.len() % 2, 0);
    text.as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

fn ids(names: &[String]) -> String {
    names
        .iter()
        .map(|name| {
            name.as_bytes()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<Vec<_>>()
                .join("")
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let inventories = if args.len() == 3 && args[0] == "--elf" {
        Some([
            native_elf::inspect(&std::fs::read(&args[1]).unwrap()).unwrap(),
            native_elf::inspect(&std::fs::read(&args[2]).unwrap()).unwrap(),
        ])
    } else {
        assert!(args.is_empty());
        None
    };
    let mut text = String::new();
    io::stdin().read_to_string(&mut text).unwrap();
    let mut sides: [Vec<Body>; 2] = Default::default();
    for line in text.lines() {
        let cols: Vec<_> = line.split('\t').collect();
        let side: usize = cols[0].parse().unwrap();
        let identity = String::from_utf8(unhex(cols[1])).unwrap();
        let body = if let Some(inventories) = &inventories {
            assert_eq!(cols.len(), 2);
            let inventory = &inventories[side];
            assert!(inventory.symbol_table_present);
            let mut matching = inventory.functions.iter().filter(|f| f.name == identity.as_bytes());
            let function = matching.next().expect("selected symbol missing");
            assert!(matching.next().is_none(), "ambiguous selected symbol");
            let bytes = function.bytes.clone();
            Body {
                identity,
                architecture: Some("x86_64".into()),
                range_lengths: bytes.as_ref().map(|b| vec![b.len()]),
                observed: bytes.map(|b| vec![b]),
            }
        } else {
            assert_eq!(cols.len(), 5);
            Body {
                identity,
                architecture: (cols[2] != "-").then(|| cols[2].to_owned()),
                range_lengths: (cols[3] != "-")
                    .then(|| cols[3].split(',').map(|v| v.parse().unwrap()).collect()),
                observed: (cols[4] != "-").then(|| cols[4].split(',').map(unhex).collect()),
            }
        };
        sides[side].push(body);
    }
    for row in match_bodies(&sides[0], &sides[1]).unwrap() {
        let state = match row.state {
            State::Matched => "matched",
            State::OnlyLeft => "only_left",
            State::OnlyRight => "only_right",
            State::Unresolved => "unresolved",
        };
        println!("{state}\t{}\t{}", ids(&row.left), ids(&row.right));
    }
}
