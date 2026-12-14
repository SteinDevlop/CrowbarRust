use cr_domain::model::{Event, Sequence};
use cr_export::smod::qc::sequence::write_qc_sequence;

fn test_sequence() -> Sequence {
    Sequence {
        name: "idle".to_string(),
        activity: "ACT_IDLE".to_string(),
        animations: vec![0],
        events: vec![Event {
            cycle: 0.5,
            id: 1,
            options: "footstep".to_string(),
        }],
        fps: 30.0,
        looping: false,
    }
}

#[test]
fn writes_qc_sequence_commands() {
    let sequence = test_sequence();
    let qc = write_qc_sequence(&sequence).unwrap();
    let text = String::from_utf8(qc).unwrap();
    assert!(text.contains("$sequence"));
    assert!(text.contains("idle"));
    assert!(text.contains("$animation"));
}

#[test]
fn sequence_writes_ikchain_and_weightlist() {
    let sequence = test_sequence();
    let qc = write_qc_sequence(&sequence).unwrap();
    let text = String::from_utf8(qc).unwrap();
    assert!(text.contains("$ikchain"));
    assert!(text.contains("$weightlist"));
}

#[test]
fn sequence_writes_event() {
    let sequence = test_sequence();
    let qc = write_qc_sequence(&sequence).unwrap();
    let text = String::from_utf8(qc).unwrap();
    assert!(text.contains("footstep"));
}

#[test]
fn sequence_writes_fps_and_loop() {
    let mut sequence = test_sequence();
    sequence.fps = 30.0;
    sequence.looping = true;
    let qc = write_qc_sequence(&sequence).unwrap();
    let text = String::from_utf8(qc).unwrap();
    assert!(text.contains("30.000000"));
    assert!(text.contains("loop"));
}
