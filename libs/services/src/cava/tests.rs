use super::config::CavaConfig;
use super::error::CavaError;
use super::frame::SpectrumFrame;
use super::service::{is_program_available, CavaService};
use common::constants::shell::cava::{
    CAVA_DEFAULT_ASCII_MAX_RANGE, CAVA_DEFAULT_BARS, CAVA_DEFAULT_BAR_DELIMITER,
    CAVA_DEFAULT_FRAME_DELIMITER, CAVA_MAX_BARS,
};
use common::enums::CavaInputMethod;
#[cfg(unix)]
use std::io::Write;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

#[test]
fn parses_ascii_frame_with_semicolon_delimiter() {
    let frame = SpectrumFrame::parse_ascii("0;250;500;1000;", b';', 1000).expect("parse frame");
    assert_eq!(frame.bars(), &[0.0, 0.25, 0.5, 1.0]);
}

#[test]
fn parses_ascii_frame_with_space_delimiter_and_whitespace() {
    let frame = SpectrumFrame::parse_ascii(" 100 500 1000 ", b' ', 1000).expect("parse frame");
    assert_eq!(frame.bars(), &[0.1, 0.5, 1.0]);
}

#[test]
fn parse_ascii_clamps_values_above_max_range() {
    let frame = SpectrumFrame::parse_ascii("2500;", b';', 1000).expect("parse frame");
    assert_eq!(frame.bars(), &[1.0]);
}

#[test]
fn parse_ascii_rejects_empty_garbage_and_zero_range() {
    assert_eq!(SpectrumFrame::parse_ascii("", b';', 1000), None);
    assert_eq!(SpectrumFrame::parse_ascii("no bars here", b';', 1000), None);
    assert_eq!(SpectrumFrame::parse_ascii("10;", b';', 0), None);
}

#[test]
fn frame_new_sanitizes_non_finite_and_out_of_range_levels() {
    let frame = SpectrumFrame::new(vec![-1.0, f32::NAN, f32::INFINITY, 0.5, 2.0]);
    assert_eq!(frame.bars(), &[0.0, 0.0, 0.0, 0.5, 1.0]);
}

#[test]
fn downsampled_averages_buckets() {
    let frame = SpectrumFrame::new(vec![0.0, 1.0, 0.5, 0.5, 1.0, 0.0, 0.25, 0.75]);
    assert_eq!(frame.downsampled(4), vec![0.5, 0.5, 0.5, 0.5]);
    assert_eq!(frame.downsampled(2), vec![0.5, 0.5]);
}

#[test]
fn downsampled_handles_zero_target_upsampling_and_empty_frames() {
    let frame = SpectrumFrame::new(vec![0.25, 0.75]);
    assert!(frame.downsampled(0).is_empty());
    assert_eq!(frame.downsampled(4), vec![0.25, 0.75]);
    assert!(SpectrumFrame::default().downsampled(4).is_empty());
}

#[test]
fn level_returns_zero_out_of_bounds() {
    let frame = SpectrumFrame::new(vec![0.5]);
    assert_eq!(frame.level(0), 0.5);
    assert_eq!(frame.level(3), 0.0);
    assert!(!frame.is_empty());
    assert_eq!(frame.len(), 1);
}

#[test]
fn default_config_matches_cava_raw_ascii_defaults() {
    let config = CavaConfig::default();
    assert_eq!(config.program(), "cava");
    assert_eq!(config.bars(), CAVA_DEFAULT_BARS);
    assert_eq!(config.ascii_max_range(), CAVA_DEFAULT_ASCII_MAX_RANGE);
    assert_eq!(config.bar_delimiter(), CAVA_DEFAULT_BAR_DELIMITER);
    assert_eq!(config.frame_delimiter(), CAVA_DEFAULT_FRAME_DELIMITER);
    assert_eq!(config.validate(), Ok(()));
}

#[test]
fn builder_applies_values_and_builds_valid_config() {
    let mut builder = CavaConfig::builder();
    builder
        .bars(16)
        .framerate(30)
        .input_method(Some(CavaInputMethod::Pulse))
        .input_source(Some("auto".to_string()));
    let config = builder.build().expect("build valid config");
    assert_eq!(config.bars(), 16);
    assert_eq!(config.framerate(), 30);
    assert_eq!(config.input_method(), Some(CavaInputMethod::Pulse));
    assert_eq!(config.input_source(), Some("auto"));
}

#[test]
fn render_emits_raw_ascii_mono_config() {
    let mut builder = CavaConfig::builder();
    builder
        .bars(16)
        .framerate(30)
        .input_method(Some(CavaInputMethod::Pulse))
        .input_source(Some("auto".to_string()));
    let config = builder.build().expect("build valid config");
    let rendered = config.render().expect("render config");
    assert!(rendered.contains("[general]"), "{rendered}");
    assert!(rendered.contains("framerate = 30"), "{rendered}");
    assert!(rendered.contains("bars = 16"), "{rendered}");
    assert!(rendered.contains("sleep_timer = 0"), "{rendered}");
    assert!(
        rendered.contains("[input]\nmethod = pulse\nsource = auto\n"),
        "{rendered}"
    );
    assert!(rendered.contains("method = raw"), "{rendered}");
    assert!(rendered.contains("data_format = ascii"), "{rendered}");
    assert!(rendered.contains("ascii_max_range = 1000"), "{rendered}");
    assert!(rendered.contains("bar_delimiter = 59"), "{rendered}");
    assert!(rendered.contains("frame_delimiter = 10"), "{rendered}");
    assert!(rendered.contains("raw_target = /dev/stdout"), "{rendered}");
    assert!(rendered.contains("channels = mono"), "{rendered}");
}

#[test]
fn render_omits_input_method_and_source_by_default() {
    let rendered = CavaConfig::default().render().expect("render config");
    assert!(rendered.contains("[input]\n\n[output]"), "{rendered}");
}

#[test]
fn builder_rejects_invalid_bars_framerate_and_range() {
    let mut builder = CavaConfig::builder();
    builder.bars(0);
    assert_eq!(builder.build(), Err(CavaError::InvalidBars(0)));

    let mut builder = CavaConfig::builder();
    builder.bars(CAVA_MAX_BARS + 1);
    assert_eq!(
        builder.build(),
        Err(CavaError::InvalidBars(CAVA_MAX_BARS + 1))
    );

    let mut builder = CavaConfig::builder();
    builder.framerate(0);
    assert_eq!(builder.build(), Err(CavaError::InvalidFramerate(0)));

    let mut builder = CavaConfig::builder();
    builder.ascii_max_range(0);
    assert_eq!(builder.build(), Err(CavaError::InvalidAsciiMaxRange(0)));
}

#[test]
fn builder_rejects_equal_or_numeric_delimiters() {
    let mut builder = CavaConfig::builder();
    builder.bar_delimiter(b'\n').frame_delimiter(b'\n');
    assert_eq!(
        builder.build(),
        Err(CavaError::InvalidDelimiters {
            bar: b'\n',
            frame: b'\n',
        })
    );

    let mut builder = CavaConfig::builder();
    builder.bar_delimiter(b'5');
    assert!(matches!(
        builder.build(),
        Err(CavaError::InvalidDelimiters { .. })
    ));
}

#[test]
fn builder_rejects_multiline_input_source_and_empty_program() {
    let mut builder = CavaConfig::builder();
    builder.input_source(Some("auto\n[output]\nmethod = ncurses".to_string()));
    assert!(matches!(
        builder.build(),
        Err(CavaError::InvalidInputSource(_))
    ));

    let mut builder = CavaConfig::builder();
    builder.program("  ");
    assert_eq!(builder.build(), Err(CavaError::Unavailable));
}

#[test]
fn input_method_as_str_matches_cava_config_values() {
    assert_eq!(CavaInputMethod::Pulse.as_str(), "pulse");
    assert_eq!(CavaInputMethod::Pipewire.as_str(), "pipewire");
    assert_eq!(CavaInputMethod::Alsa.as_str(), "alsa");
    assert_eq!(CavaInputMethod::Fifo.as_str(), "fifo");
    assert_eq!(CavaInputMethod::PortAudio.as_str(), "portaudio");
}

#[test]
fn missing_program_is_not_available() {
    assert!(!is_program_available("/nonexistent/babydra-cava-missing"));
    assert!(!is_program_available(""));
}

#[test]
fn spawn_with_missing_program_returns_unavailable() {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut builder = CavaConfig::builder();
    builder
        .program("/nonexistent/babydra-cava-missing")
        .config_path(Some(dir.path().join("cava.conf")));
    let config = builder.build().expect("build config");
    assert!(matches!(
        CavaService::spawn(config),
        Err(CavaError::Unavailable)
    ));
}

#[cfg(unix)]
#[test]
fn service_streams_frames_from_fake_cava_process() {
    let dir = tempfile::tempdir().expect("tempdir");
    let script_path = dir.path().join("fake-cava");
    let mut script = std::fs::File::create(&script_path).expect("create fake cava");
    writeln!(script, "#!/bin/sh").expect("write fake cava");
    writeln!(script, "printf '0;250;500;1000;\\n'").expect("write fake cava");
    writeln!(script, "printf '1000;0;500;250;\\n'").expect("write fake cava");
    drop(script);
    let mut permissions = std::fs::metadata(&script_path)
        .expect("fake cava metadata")
        .permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(&script_path, permissions).expect("chmod fake cava");

    let mut builder = CavaConfig::builder();
    builder
        .program(script_path.to_string_lossy().into_owned())
        .bars(4)
        .config_path(Some(dir.path().join("cava.conf")));
    let config = builder.build().expect("build config");
    let service = CavaService::spawn(config).expect("spawn fake cava service");

    let deadline = Instant::now() + Duration::from_secs(5);
    let mut latest = None;
    while Instant::now() < deadline {
        if let Some(frame) = service.latest() {
            latest = Some(frame);
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let frame = latest.expect("service should stream a frame from fake cava");
    assert_eq!(frame.bars(), &[1.0, 0.0, 0.5, 0.25]);
    service.stop();
}
