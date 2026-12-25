use super::super::Registry;
use super::CharEntry;

fn reaped(entry: &CharEntry) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while entry.streaming() && std::time::Instant::now() < deadline {
        entry.reap();
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert!(!entry.streaming());
}

#[test]
fn native_previews_stream_and_never_keep_art_of_a_replaced_pack() {
    let id = "stream_probe";
    let mut reg = Registry::new();
    reg.add_native_json(&format!(r##"{{"format":"umf/2","id":"{id}","name":"Probe","series":"T","author":"T","color":"#112233","art":{{"type":"pixel"}},"anims":{{"idle":{{"frames":[{{"pose":"idle0","ticks":5}}]}}}},"moves":[]}}"##)).unwrap();
    let e = reg.chars.iter().find(|c| c.id.ends_with(id)).unwrap();
    e.stream_preview(1);
    assert!(
        e.streaming() && e.peek(1).is_none(),
        "the select screen must not wait for the compile"
    );
    let pack = ume_native::encode_sprite_pack(id, &[("meta.json".into(), b"{}".to_vec())]).unwrap();
    ume_native::insert_sprite_pack(id, &pack).unwrap();
    reaped(e);
    assert!(
        e.peek(1).is_none(),
        "compiled from the art that was just replaced"
    );
    e.stream_preview(1);
    reaped(e);
    assert!(e.peek(1).is_some());
}
