#![allow(clippy::unwrap_used)]

use super::{credit, line, select};
use sheprd_chat_protocol::{OptionCategory, SessionInfo, Status, Transcript};
use sheprd_traces::{
    credit::estimate::{Reply, estimate},
    usage::{Speed, Tokens},
};

const HOUR: i64 = 60 * 60 * 1000;

fn transcript(model: &str) -> Transcript {
    let mut transcript = Transcript::new("Pi");
    transcript.status = Status::Idle;
    transcript.session = Some(SessionInfo {
        restored_entries: Default::default(),
        can_steer: false,
        continued: None,
        cwd: None,
        id: "q1".into(),
        title: None,
    });
    transcript.options = vec![select(
        "model",
        OptionCategory::Model,
        &[(model, "foobar / default")],
        model,
    )];
    transcript
}

#[test]
fn local_inference_suppresses_only_the_unsupported_message() {
    let now = 500 * HOUR;
    let replies = [Reply {
        at: now - 5 * 60_000,
        session: "q1".into(),
        model: "qwen3-coder".into(),
        speed: Speed::Standard,
        tokens: Tokens {
            input: 200_000,
            output: 50_000,
            ..Tokens::default()
        },
    }];
    let est = estimate(&[], &[], &replies, now);

    for (model, expect_local) in [
        ("localai/foobar / default", false),
        ("llama-one/foobar / default", true),
        ("llama-two/foobar / default", true),
    ] {
        let local_credit = credit(&transcript(model), &est, "").unwrap();
        let local_line = line(&local_credit);
        assert_eq!(
            local_line
                .parts
                .iter()
                .any(|part| part.contains("provider not supported")),
            !expect_local,
            "{:?}",
            local_line.parts
        );
        assert!(
            local_line
                .parts
                .iter()
                .any(|part| part.contains("250K tok")),
            "{:?}",
            local_line.parts
        );
        assert_eq!(
            local_line
                .hint
                .iter()
                .any(|hint| hint.contains("does not report plan usage")),
            !expect_local,
            "{:?}",
            local_line.hint
        );
    }

    let empty = credit(
        &transcript("llama-two/foobar / default"),
        &estimate(&[], &[], &[], now),
        "",
    )
    .unwrap();
    let empty_line = line(&empty);
    assert!(empty_line.parts.is_empty(), "{:?}", empty_line.parts);
    assert!(empty_line.hint.is_empty(), "{:?}", empty_line.hint);
}
