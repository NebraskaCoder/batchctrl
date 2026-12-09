use super::*;
use std::collections::BTreeMap;

fn command() -> StepCommand {
    let mut command = StepCommand::new("python3", vec!["count.py".to_owned(), "3".to_owned()]);
    command.working_dir = Some(PathBuf::from("/srv/steps"));
    command.env = BTreeMap::from([("GREETING".to_owned(), "hello".to_owned())]);
    command
}

#[test]
fn dispatch_round_trips() {
    let message = v1::DispatchStep::new("attempt-1".to_owned(), &command()).unwrap();
    assert_eq!(
        message.into_parts().unwrap(),
        ("attempt-1".to_owned(), command())
    );
}

#[test]
fn dispatch_without_working_dir_round_trips() {
    let mut command = command();
    command.working_dir = None;
    let message = v1::DispatchStep::new("a".to_owned(), &command).unwrap();
    assert_eq!(message.into_parts().unwrap().1, command);
}

#[test]
fn dispatch_without_command_is_rejected() {
    let message = v1::DispatchStep {
        attempt_id: "a".to_owned(),
        command: None,
    };
    assert_eq!(
        message.into_parts(),
        Err(ProtocolError::MissingField("command"))
    );
}

#[test]
fn empty_program_is_rejected() {
    let message = v1::DispatchStep {
        attempt_id: "a".to_owned(),
        command: Some(v1::StepCommand::default()),
    };
    assert_eq!(
        message.into_parts(),
        Err(ProtocolError::EmptyField("program"))
    );
}

#[cfg(unix)]
#[test]
fn non_utf8_working_dir_cannot_be_sent() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let mut command = command();
    let dir = PathBuf::from(OsStr::from_bytes(b"/srv/\xff"));
    command.working_dir = Some(dir.clone());
    assert_eq!(
        v1::DispatchStep::new("a".to_owned(), &command),
        Err(ProtocolError::NonUtf8WorkingDir(dir))
    );
}

#[test]
fn output_lines_round_trip_on_both_streams() {
    for stream in [OutputStream::Stdout, OutputStream::Stderr] {
        let line = OutputLine {
            stream,
            text: "hi".to_owned(),
        };
        let message = v1::OutputLine::new("a".to_owned(), line.clone());
        assert_eq!(message.into_parts().unwrap(), ("a".to_owned(), line));
    }
}

#[test]
fn unspecified_or_unknown_stream_is_rejected() {
    for value in [0, 99] {
        let message = v1::OutputLine {
            attempt_id: "a".to_owned(),
            stream: value,
            text: String::new(),
        };
        assert_eq!(
            message.into_parts(),
            Err(ProtocolError::UnknownStream(value))
        );
    }
}

#[test]
fn step_finished_round_trips_every_outcome() {
    let results = [
        Ok(StepOutcome::Exited { code: 3 }),
        Ok(StepOutcome::Signaled { signal: 9 }),
        Err("could not start `x`".to_owned()),
    ];
    for result in results {
        let message = v1::StepFinished::new("a".to_owned(), result.clone());
        assert_eq!(message.into_parts().unwrap(), ("a".to_owned(), result));
    }
}

#[test]
fn step_finished_without_outcome_is_rejected() {
    let message = v1::StepFinished {
        attempt_id: "a".to_owned(),
        outcome: None,
    };
    assert_eq!(
        message.into_parts(),
        Err(ProtocolError::MissingField("outcome"))
    );
}

#[test]
fn errors_explain_themselves() {
    assert_eq!(
        ProtocolError::MissingField("command").to_string(),
        "required field `command` is missing"
    );
    assert_eq!(
        ProtocolError::EmptyField("program").to_string(),
        "field `program` is empty"
    );
    assert_eq!(
        ProtocolError::UnknownStream(7).to_string(),
        "unknown output stream value 7"
    );
    assert_eq!(
        ProtocolError::NonUtf8WorkingDir(PathBuf::from("/x")).to_string(),
        "working directory /x is not valid UTF-8"
    );
    assert_eq!(
        ProtocolError::InvalidLabel {
            field: "runner_name",
            max: 255
        }
        .to_string(),
        "field `runner_name` must be 1 to 255 characters with no control characters"
    );
}
