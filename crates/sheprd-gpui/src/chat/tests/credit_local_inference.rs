use super::{
    overlay::{attach_with, open, poll},
    *,
};
use gpui::TestAppContext;
use sheprd_chat_protocol::{Choice, ConfigOption, OptionCategory, OptionKind};
use sheprd_client::ConnectTarget;
use sheprd_traces::credit::estimate::estimate;

const HOUR: i64 = 60 * 60 * 1000;

fn credit_row_is_visible(model: &str, cx: &mut TestAppContext) -> bool {
    let (view, _peer, cx) = open(cx, ConnectTarget::Local);
    let program = Program::new();
    let mut transcript = Transcript::new("Pi");
    transcript.status = Status::Idle;
    transcript.entries = vec![agent(1, "Hi.")];
    transcript.options = vec![ConfigOption {
        id: "model".into(),
        category: OptionCategory::Model,
        name: "model".into(),
        description: None,
        kind: OptionKind::Select {
            choices: vec![Choice {
                id: model.into(),
                name: "foobar / default".into(),
                description: None,
                group: None,
            }],
            current: model.into(),
        },
    }];
    let snapshot = ServerMessage::Snapshot {
        cursor: cursor(1, 0),
        transcript: Box::new(transcript),
    };
    let _stream = attach_with(&view, &program, snapshot, cx);
    poll(&view, &program, cx);
    cx.update(|_, cx| crate::usage::credit::set(estimate(&[], &[], &[], 500 * HOUR), cx));
    view.update(cx, |_, cx| cx.notify());
    cx.run_until_parked();

    cx.debug_bounds("chat-credit").is_some()
}

#[gpui::test]
fn empty_local_inference_credit_row_is_hidden(cx: &mut TestAppContext) {
    assert!(!credit_row_is_visible("llama-one/foobar / default", cx));
}

#[gpui::test]
fn empty_non_local_credit_row_is_visible(cx: &mut TestAppContext) {
    assert!(credit_row_is_visible("other/foobar / default", cx));
}
