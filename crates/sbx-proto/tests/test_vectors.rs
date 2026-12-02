// SPDX-License-Identifier: MPL-2.0

use sbx_proto::{Color, Frame, LedPattern, LightingCommand, REPORT_LEN};

#[derive(Debug)]
struct TestVector {
    name: String,
    frames: Vec<Vec<u8>>,
}

fn parse_hex_frame(s: &str) -> Vec<u8> {
    s.split_whitespace()
        .map(|tok| u8::from_str_radix(tok, 16).expect("valid hex byte"))
        .collect()
}

fn parse_vectors(json: &str) -> Vec<TestVector> {
    let mut vectors = Vec::new();
    let mut current_name: Option<String> = None;
    let mut current_frames: Vec<Vec<u8>> = Vec::new();
    let mut in_frames = false;

    for raw_line in json.lines() {
        let line = raw_line.trim();
        if let Some(rest) = line.strip_prefix("\"name\":") {
            let trimmed = rest.trim().trim_end_matches(',').trim();
            let unquoted = trimmed
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .expect("quoted vector name");
            current_name = Some(unquoted.to_string());
        } else if line.starts_with("\"frames\":") {
            in_frames = true;
            current_frames.clear();
        } else if in_frames {
            if line.starts_with(']') {
                in_frames = false;
                let name = current_name.take().expect("vector name before frames");
                vectors.push(TestVector {
                    name,
                    frames: std::mem::take(&mut current_frames),
                });
            } else {
                let trimmed = line.trim_end_matches(',').trim();
                let unquoted = trimmed
                    .strip_prefix('"')
                    .and_then(|v| v.strip_suffix('"'))
                    .expect("quoted hex frame string");
                current_frames.push(parse_hex_frame(unquoted));
            }
        }
    }

    assert!(!vectors.is_empty(), "expected at least one vector");
    vectors
}

fn verify_roundtrip(vectors: &[TestVector]) {
    for vec in vectors {
        assert!(
            !vec.frames.is_empty(),
            "vector {} has empty frames",
            vec.name
        );
        for raw in &vec.frames {
            let frame = Frame::decode_report(raw)
                .unwrap_or_else(|e| panic!("failed to decode {}: {e}", vec.name));
            let encoded = frame
                .encode_report()
                .unwrap_or_else(|e| panic!("failed to encode {}: {e}", vec.name));
            assert_eq!(encoded.len(), REPORT_LEN);
            assert_eq!(
                &encoded[..raw.len()],
                raw.as_slice(),
                "round-trip prefix mismatch for {}",
                vec.name
            );
            assert!(
                encoded[raw.len()..].iter().all(|&b| b == 0),
                "non-zero trailing padding for {}",
                vec.name
            );
        }
    }
}

#[test]
fn validates_framing_json_vectors() {
    let json = include_str!("../../../test-vectors/framing.json");
    let vectors = parse_vectors(json);
    assert_eq!(vectors.len(), 4);
    verify_roundtrip(&vectors);
}

#[test]
fn validates_kratos_s5_lighting_json_vectors() {
    let json = include_str!("../../../test-vectors/kratos-s5-lighting.json");
    let vectors = parse_vectors(json);
    assert_eq!(vectors.len(), 9);
    verify_roundtrip(&vectors);

    let find = |name: &str| -> &[u8] {
        let v = vectors
            .iter()
            .find(|v| v.name == name)
            .unwrap_or_else(|| panic!("missing vector {name}"));
        assert_eq!(v.frames.len(), 1);
        &v.frames[0]
    };

    let check_cmd = |name: &str, frame: Frame| {
        let expected = find(name);
        let report = frame.encode_report().unwrap();
        assert_eq!(&report[..expected.len()], expected, "mismatch for {name}");
        assert!(report[expected.len()..].iter().all(|&b| b == 0));
    };

    check_cmd("master_led_on", LightingCommand::set_master_led(true));
    check_cmd("master_led_off", LightingCommand::set_master_led(false));
    check_cmd("activate_host_slot_5", LightingCommand::set_active_slot(5));
    check_cmd(
        "set_slot_5_pattern_static",
        LightingCommand::set_slot_pattern(5, LedPattern::Static),
    );
    check_cmd(
        "assign_8_leds_to_groups_2_to_9_static",
        LightingCommand::set_led_grouping(LedPattern::Static, 8, &[2, 3, 4, 5, 6, 7, 8, 9])
            .unwrap(),
    );
    check_cmd(
        "assign_8_leds_to_single_group_static",
        LightingCommand::set_led_grouping(LedPattern::Static, 1, &[1; 8]).unwrap(),
    );
    check_cmd(
        "write_8_colors_rgb_112233_alpha_ff_abgr_order",
        LightingCommand::set_group_colors(
            LedPattern::Static,
            2,
            &[Color::rgb(0x11, 0x22, 0x33); 8],
        )
        .unwrap(),
    );
}
