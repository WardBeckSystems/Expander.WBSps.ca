// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
// A tone 10 dB under THRESHOLD leaves 20 dB under it.
use wbs_expander::M467E;
use serde_json::json;

fn main() {
    let mut m = M467E::new();
    m.set(json!({"thld_db": -40.0, "ratio": 2.0}).as_object().unwrap()).expect("a setting in its range");
    let mut left: Vec<f32> = (0..48000).map(|i| 0.00316228 * (i as f32 * 0.1309).sin()).collect();
    let mut right = left.clone();
    for (l, r) in left.chunks_mut(256).zip(right.chunks_mut(256)) {
        m.process(48000, &mut [l, r]); // planar blocks, changed in place
    }
    println!("{}", m.meters());
}
