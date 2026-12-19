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

#[test]
fn mixer_channels_validate_and_report_saturation() {
    let mut mixer = Mixer::new();
    mixer.play_in("music", "theme", 0.6).unwrap();
    mixer.play_in("voice", "hello", 0.9).unwrap();
    assert_eq!(mixer.played()[0].channel(), "music");
    assert_eq!(mixer.played()[1].channel(), "voice");
    assert_eq!(mixer.play_in("bogus", "x", 1.0).unwrap_err().code, "E146");
    assert_eq!(mixer.play_in("sfx", "", 1.0).unwrap_err().code, "E146");
    assert_eq!(
        mixer.play_in("sfx", &"x".repeat(65), 1.0).unwrap_err().code,
        "E146"
    );
    for _ in 0..(audio::MAX_CHANNEL_VOICES + 3) {
        mixer.play_in("sfx", "hit", 0.5).unwrap();
    }
    assert!(mixer.channel_overruns("sfx") >= 1);
    let diagnostics = mixer.saturation_errors();
    assert!(
        diagnostics
            .iter()
            .any(|e| e.code == "E146" && e.msg.contains("sfx")),
        "{diagnostics:?}"
    );
    mixer.stop_all();
    assert!(mixer.channel_overruns("sfx") >= 1);
}

#[test]
fn mixer_reuses_slot_pool_without_capacity_growth() {
    let mut mixer = Mixer::new();
    let before = mixer.pool_capacity();
    for _ in 0..200 {
        mixer.play("hit", 0.5).unwrap();
    }
    assert_eq!(mixer.pool_capacity(), before, "preallocated slot pool");
    assert!(mixer.played().len() <= audio::MAX_EVENTS);
    // Names are capped to avoid reallocation; buffers stay sized.
    for played in mixer.played() {
        assert!(played.name.capacity() <= audio::MAX_EVENTS * 64);
    }
}
