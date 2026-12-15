use api::AudioSink;
use audio::Mixer;

#[test]
fn mixer_records_play_and_respects_volume_and_mute() {
    let mut mixer = Mixer::new();
    mixer.play("hit", 0.8).unwrap();
    mixer.play("coin", 0.0).unwrap();
    assert_eq!(mixer.played().len(), 1);
    assert_eq!(mixer.played()[0].name, "hit");
    assert!(mixer.play("", 0.5).is_err());
    assert!(mixer.play("hit", 2.0).is_err());
    mixer.set_muted(true);
    mixer.play("coin", 0.5).unwrap();
    assert_eq!(mixer.played().len(), 1);
    mixer.set_muted(false);
    mixer.stop_all();
    assert_eq!(mixer.stopped(), 1);
    assert!(mixer.played().is_empty());
    contract_suite::audio_contract(&mut mixer);
}
