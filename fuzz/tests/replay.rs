//! Replays every input in `seeds`, which holds the inputs that once broke
//! squishy along with the examples that a fuzzer starts from.

use std::{fs, path::Path};

#[test]
fn every_seed_passes() {
    let seeds = Path::new(env!("CARGO_MANIFEST_DIR")).join("seeds");
    for (name, check) in squishy_fuzz::TARGETS {
        let dir = seeds.join(name);
        let entries = fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
        for entry in entries {
            let path = entry.unwrap().path();
            println!("{}", path.display());
            check(&fs::read(&path).unwrap());
        }
    }
}
